//! lanela dialogue: runtime for 2D visual-novel / Live2D-style games.
//!
//! A [`Dialog`] plays a parsed [`Script`] (see the `script` module for the
//! `.dlg` format): dialogue lines with a typewriter reveal, choices that
//! branch by label, integer variables with `set`/`add`/`if`, stage
//! characters (`show`/`hide`), and a backlog of everything said so far.
//! [`draw_dialog_ui`](crate::ui::draw_dialog_ui) renders the current
//! state into a `UiCanvas` — name plate, wrapped text, choice buttons and
//! an advance area — and reports clicks back as actions.
//!
//! ```text
//! Mika: Welcome in!
//! choice "Stay" -> stay | "Leave" -> leave
//! ```

pub mod script;
pub mod ui;

pub use script::{parse_script, Instr, ParseError, Script};
pub use ui::{draw_dialog_ui, wrap_text, DialogAction};

use lanela_math::Color;
use std::collections::HashMap;

/// What the dialogue is currently waiting for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DialogState {
    /// A line is on screen (typewriter may still be revealing it).
    Line,
    /// A choice is presented; call [`Dialog::choose`].
    Choice,
    /// The script ran past `end` (or off the last instruction).
    Finished,
}

/// A live dialogue playback.
pub struct Dialog {
    script: Script,
    pc: usize,
    state: DialogState,
    speaker: String,
    text: String,
    revealed: f32,
    chars_per_sec: f32,
    pending_choices: Vec<(String, usize)>,
    backlog: Vec<(String, String)>,
    stage: Vec<String>,
    vars: HashMap<String, i32>,
}

impl Dialog {
    /// Parses `text` and positions playback at the first line/choice.
    pub fn new(text: &str) -> Result<Self, ParseError> {
        let script = parse_script(text)?;
        let mut d = Self {
            script,
            pc: 0,
            state: DialogState::Finished,
            speaker: String::new(),
            text: String::new(),
            revealed: 0.0,
            chars_per_sec: 45.0,
            pending_choices: Vec::new(),
            backlog: Vec::new(),
            stage: Vec::new(),
            vars: HashMap::new(),
        };
        d.run_until_pause();
        Ok(d)
    }

    /// Parses a script file from disk.
    pub fn load_file(path: &std::path::Path) -> Result<Self, DialogLoadError> {
        let text = std::fs::read_to_string(path)?;
        Ok(Self::new(&text)?)
    }

    pub fn state(&self) -> DialogState {
        self.state
    }

    pub fn is_finished(&self) -> bool {
        self.state == DialogState::Finished
    }

    /// Current speaker (empty for narration), while a line is showing.
    pub fn speaker(&self) -> &str {
        &self.speaker
    }

    /// Declared color for `name` (white when undeclared).
    pub fn speaker_color(&self, name: &str) -> Color {
        self.script.speaker_colors.get(name).copied().unwrap_or(Color::WHITE)
    }

    /// Color of the current speaker.
    pub fn current_color(&self) -> Color {
        self.speaker_color(&self.speaker)
    }

    /// Full text of the current line.
    pub fn text(&self) -> &str {
        &self.text
    }

    /// Text revealed so far by the typewriter.
    pub fn visible_text(&self) -> String {
        self.text.chars().take(self.revealed as usize).collect()
    }

    /// True once the typewriter has revealed the whole line.
    pub fn line_complete(&self) -> bool {
        self.revealed as usize >= self.text.chars().count()
    }

    /// Advances the typewriter by `dt` seconds.
    pub fn update(&mut self, dt: f32) {
        if self.state == DialogState::Line {
            let total = self.text.chars().count() as f32;
            self.revealed = (self.revealed + dt.max(0.0) * self.chars_per_sec).min(total);
        }
    }

    pub fn set_chars_per_sec(&mut self, chars_per_sec: f32) {
        self.chars_per_sec = chars_per_sec.max(1.0);
    }

    /// Finishes revealing the current line instantly.
    pub fn skip_typewriter(&mut self) {
        self.revealed = self.text.chars().count() as f32;
    }

    /// Player pressed advance: completes the typewriter first, then moves
    /// to the next line/choice. No-op unless a line is showing.
    pub fn advance(&mut self) {
        if self.state != DialogState::Line {
            return;
        }
        if !self.line_complete() {
            self.skip_typewriter();
            return;
        }
        self.run_until_pause();
    }

    /// Choice texts while a choice is showing (empty otherwise).
    pub fn choices(&self) -> Vec<&str> {
        if self.state == DialogState::Choice {
            self.pending_choices.iter().map(|(t, _)| t.as_str()).collect()
        } else {
            Vec::new()
        }
    }

    /// Picks choice `index` (0-based). Returns false if no choice is
    /// showing or the index is out of range.
    pub fn choose(&mut self, index: usize) -> bool {
        if self.state != DialogState::Choice {
            return false;
        }
        let Some(target) = self.pending_choices.get(index).map(|(_, target)| *target) else {
            return false;
        };
        self.pending_choices.clear();
        self.pc = target;
        self.run_until_pause();
        true
    }

    /// Everything said so far, as `(speaker, full text)` in order.
    pub fn backlog(&self) -> &[(String, String)] {
        &self.backlog
    }

    /// Characters currently on stage (`show`/`hide` state), in show order.
    pub fn stage(&self) -> &[String] {
        &self.stage
    }

    /// Integer variable value (0 when unset).
    pub fn var(&self, name: &str) -> i32 {
        self.vars.get(name).copied().unwrap_or(0)
    }

    fn run_until_pause(&mut self) {
        // Guard against scripts that goto-loop forever without pausing.
        for _ in 0..100_000 {
            let Some(instr) = self.script.instrs.get(self.pc) else {
                self.state = DialogState::Finished;
                return;
            };
            match instr.clone() {
                Instr::Line { speaker, text } => {
                    self.speaker = speaker;
                    self.text = text;
                    self.revealed = 0.0;
                    self.backlog.push((self.speaker.clone(), self.text.clone()));
                    self.state = DialogState::Line;
                    self.pc += 1;
                    return;
                }
                Instr::Choice { options } => {
                    self.pending_choices = options
                        .into_iter()
                        .map(|(text, label)| {
                            let target = self.script.labels.get(&label).copied().unwrap_or(self.script.instrs.len());
                            (text, target)
                        })
                        .collect();
                    self.state = DialogState::Choice;
                    self.pc += 1;
                    return;
                }
                Instr::Goto(label) => {
                    self.pc = self.script.labels.get(&label).copied().unwrap_or(self.script.instrs.len());
                }
                Instr::If { var, op, value, label } => {
                    if op.eval(self.var(&var), value) {
                        self.pc = self.script.labels.get(&label).copied().unwrap_or(self.script.instrs.len());
                    } else {
                        self.pc += 1;
                    }
                }
                Instr::Set(var, value) => {
                    self.vars.insert(var, value);
                    self.pc += 1;
                }
                Instr::Add(var, delta) => {
                    *self.vars.entry(var).or_insert(0) += delta;
                    self.pc += 1;
                }
                Instr::Show(name) => {
                    if !self.stage.contains(&name) {
                        self.stage.push(name);
                    }
                    self.pc += 1;
                }
                Instr::Hide(name) => {
                    self.stage.retain(|c| c != &name);
                    self.pc += 1;
                }
                Instr::End => {
                    self.state = DialogState::Finished;
                    self.pc += 1;
                    return;
                }
            }
        }
        self.state = DialogState::Finished;
    }
}

/// Errors from [`Dialog::load_file`].
#[derive(Debug)]
pub enum DialogLoadError {
    Io(std::io::Error),
    Parse(ParseError),
}

impl std::fmt::Display for DialogLoadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DialogLoadError::Io(e) => write!(f, "dialogue file error: {e}"),
            DialogLoadError::Parse(e) => write!(f, "dialogue parse error: {e}"),
        }
    }
}

impl std::error::Error for DialogLoadError {}

impl From<std::io::Error> for DialogLoadError {
    fn from(e: std::io::Error) -> Self {
        DialogLoadError::Io(e)
    }
}

impl From<ParseError> for DialogLoadError {
    fn from(e: ParseError) -> Self {
        DialogLoadError::Parse(e)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCRIPT: &str = r#"
color Mika 0xFF8000
label start
show Mika
Narration line.
Mika: Hello there!
choice "Help" -> help | "Leave" -> leave
label help
set kindness = 2
Mika: Thank you!
goto done
label leave
Mika: Oh. Bye.
label done
if kindness >= 2 goto warm
goto end
label warm
Mika: You are wonderful.
label end
hide Mika
end
"#;

    #[test]
    fn typewriter_and_advance_flow() {
        let mut d = Dialog::new(SCRIPT).unwrap();
        assert_eq!(d.state(), DialogState::Line);
        assert_eq!(d.speaker(), "");
        assert_eq!(d.stage(), ["Mika"]);
        assert!(!d.line_complete());
        d.update(10.0);
        assert!(d.line_complete());
        d.advance(); // -> Mika line
        assert_eq!(d.speaker(), "Mika");
        assert_eq!(d.current_color(), Color::from_hex(0xFF8000));
        d.skip_typewriter();
        d.advance(); // -> choice
        assert_eq!(d.state(), DialogState::Choice);
        assert_eq!(d.choices(), vec!["Help", "Leave"]);
        assert_eq!(d.backlog().len(), 2);
    }

    #[test]
    fn choice_branch_and_variables() {
        let mut d = Dialog::new(SCRIPT).unwrap();
        d.skip_typewriter();
        d.advance();
        d.skip_typewriter();
        d.advance();
        assert!(d.choose(0)); // Help
        d.skip_typewriter();
        assert_eq!(d.text(), "Thank you!");
        d.advance(); // -> warm (kindness >= 2)
        assert_eq!(d.text(), "You are wonderful.");
        assert_eq!(d.var("kindness"), 2);
        d.skip_typewriter();
        d.advance(); // -> end
        assert!(d.is_finished());
        assert!(d.stage().is_empty());
    }

    #[test]
    fn leave_branch_skips_warm_line() {
        let mut d = Dialog::new(SCRIPT).unwrap();
        d.skip_typewriter();
        d.advance();
        d.skip_typewriter();
        d.advance();
        assert!(d.choose(1)); // Leave
        assert_eq!(d.text(), "Oh. Bye.");
        d.skip_typewriter();
        d.advance();
        assert!(d.is_finished());
    }

    #[test]
    fn thai_lines_roundtrip_into_backlog() {
        // Thai speakers/text are first-class UTF-8 in dialogue scripts.
        let mut d = Dialog::new("มิกะ: สวัสดีครับ ยินดีต้อนรับ!\nร้านกาแฟเงียบสงบ\n").unwrap();
        assert_eq!(d.speaker(), "มิกะ");
        assert_eq!(d.text(), "สวัสดีครับ ยินดีต้อนรับ!");
        d.skip_typewriter();
        d.advance();
        assert_eq!(d.speaker(), "");
        assert_eq!(d.text(), "ร้านกาแฟเงียบสงบ");
        assert_eq!(d.backlog()[0].1, "สวัสดีครับ ยินดีต้อนรับ!");
    }

    #[test]
    fn advance_completes_typewriter_first() {
        let mut d = Dialog::new(SCRIPT).unwrap();
        d.advance(); // completes narration instead of skipping it
        assert!(d.line_complete());
        assert_eq!(d.speaker(), "");
    }
}
