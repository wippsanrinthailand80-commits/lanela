//! Parser for lanela dialogue scripts (`.dlg`): the line-based format
//! visual-novel / Live2D-style 2D games script conversations in.
//!
//! ```text
//! # comment
//! color Mika 0xF28C3C
//! label start
//! show Mika
//! Narration lines have no speaker prefix.
//! Mika: Dialogue is `Speaker: text`.
//! choice "Help her" -> help | "Walk away" -> leave
//! label help
//! set kindness = 1
//! if kindness >= 1 goto warm
//! goto end_path
//! label warm
//! Mika: Thank you!
//! label end_path
//! hide Mika
//! end
//! ```

use lanela_math::Color;
use std::collections::HashMap;

/// Errors produced while parsing a dialogue script.
#[derive(Clone, Debug, PartialEq)]
pub enum ParseError {
    InvalidLine(usize, String),
    UnknownLabel(usize, String),
    DuplicateLabel(usize, String),
    InvalidColor(usize, String),
}

impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ParseError::InvalidLine(line, text) => write!(f, "line {line}: invalid script line '{text}'"),
            ParseError::UnknownLabel(line, label) => write!(f, "line {line}: unknown label '{label}'"),
            ParseError::DuplicateLabel(line, label) => write!(f, "line {line}: duplicate label '{label}'"),
            ParseError::InvalidColor(line, text) => write!(f, "line {line}: invalid color '{text}' (expected 0xRRGGBB)"),
        }
    }
}

impl std::error::Error for ParseError {}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cmp {
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
}

impl Cmp {
    pub(crate) fn eval(self, lhs: i32, rhs: i32) -> bool {
        match self {
            Cmp::Eq => lhs == rhs,
            Cmp::Ne => lhs != rhs,
            Cmp::Lt => lhs < rhs,
            Cmp::Le => lhs <= rhs,
            Cmp::Gt => lhs > rhs,
            Cmp::Ge => lhs >= rhs,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Instr {
    Line { speaker: String, text: String },
    Choice { options: Vec<(String, String)> }, // (text, target label)
    Goto(String),
    If { var: String, op: Cmp, value: i32, label: String },
    Set(String, i32),
    Add(String, i32),
    Show(String),
    Hide(String),
    End,
}

/// A parsed dialogue script: instructions, labels and speaker colors.
#[derive(Clone, Debug, PartialEq)]
pub struct Script {
    pub instrs: Vec<Instr>,
    pub labels: HashMap<String, usize>,
    pub speaker_colors: HashMap<String, Color>,
}

fn parse_color_token(tok: &str, line: usize) -> Result<Color, ParseError> {
    let hex = tok
        .strip_prefix("0x")
        .ok_or_else(|| ParseError::InvalidColor(line, tok.to_string()))?;
    if hex.len() != 6 {
        return Err(ParseError::InvalidColor(line, tok.to_string()));
    }
    let v = u32::from_str_radix(hex, 16)
        .map_err(|_| ParseError::InvalidColor(line, tok.to_string()))?;
    Ok(Color::from_hex(v))
}

fn parse_choice_options(rest: &str, line: usize) -> Result<Vec<(String, String)>, ParseError> {
    let bad = || ParseError::InvalidLine(line, format!("choice {rest}"));
    let mut options = Vec::new();
    for part in rest.split('|') {
        let part = part.trim();
        if !part.starts_with('"') {
            return Err(bad());
        }
        let end = part[1..].find('"').ok_or_else(bad)? + 1;
        let text = part[1..end].to_string();
        let after = part[end + 1..].trim();
        let label = after
            .strip_prefix("->")
            .ok_or_else(bad)?
            .trim()
            .split_whitespace()
            .next()
            .ok_or_else(bad)?;
        options.push((text, label.to_string()));
    }
    if options.is_empty() {
        return Err(bad());
    }
    Ok(options)
}

/// Parses dialogue script text into a [`Script`].
pub fn parse_script(text: &str) -> Result<Script, ParseError> {
    let mut instrs: Vec<Instr> = Vec::new();
    let mut instr_lines: Vec<usize> = Vec::new();
    let mut labels: HashMap<String, usize> = HashMap::new();
    let mut speaker_colors: HashMap<String, Color> = HashMap::new();

    let push = |instrs: &mut Vec<Instr>, lines: &mut Vec<usize>, instr: Instr, line: usize| {
        instrs.push(instr);
        lines.push(line);
    };

    for (idx, raw) in text.lines().enumerate() {
        let line_no = idx + 1;
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let first_word = line.split_whitespace().next().unwrap_or("");
        match first_word {
            "label" => {
                let name = line["label".len()..].trim().split_whitespace().next().unwrap_or("").to_string();
                if name.is_empty() {
                    return Err(ParseError::InvalidLine(line_no, line.to_string()));
                }
                if labels.insert(name.clone(), instrs.len()).is_some() {
                    return Err(ParseError::DuplicateLabel(line_no, name));
                }
            }
            "color" => {
                let rest = line["color".len()..].trim();
                let (name, tok) = rest.rsplit_once(char::is_whitespace).ok_or_else(|| {
                    ParseError::InvalidLine(line_no, line.to_string())
                })?;
                speaker_colors.insert(name.trim().to_string(), parse_color_token(tok.trim(), line_no)?);
            }
            "set" => {
                let rest = line["set".len()..].trim();
                let (var, val) = rest.split_once('=').ok_or_else(|| ParseError::InvalidLine(line_no, line.to_string()))?;
                let value: i32 = val.trim().parse().map_err(|_| ParseError::InvalidLine(line_no, line.to_string()))?;
                push(&mut instrs, &mut instr_lines, Instr::Set(var.trim().to_string(), value), line_no);
            }
            "add" => {
                let rest = line["add".len()..].trim();
                let mut parts = rest.split_whitespace();
                let var = parts.next().ok_or_else(|| ParseError::InvalidLine(line_no, line.to_string()))?.to_string();
                let delta: i32 = parts.next().ok_or_else(|| ParseError::InvalidLine(line_no, line.to_string()))?
                    .parse().map_err(|_| ParseError::InvalidLine(line_no, line.to_string()))?;
                push(&mut instrs, &mut instr_lines, Instr::Add(var, delta), line_no);
            }
            "goto" => {
                let name = line["goto".len()..].trim().split_whitespace().next().unwrap_or("").to_string();
                if name.is_empty() {
                    return Err(ParseError::InvalidLine(line_no, line.to_string()));
                }
                push(&mut instrs, &mut instr_lines, Instr::Goto(name), line_no);
            }
            "if" => {
                let toks: Vec<&str> = line.split_whitespace().collect();
                if toks.len() != 6 || toks[4] != "goto" {
                    return Err(ParseError::InvalidLine(line_no, line.to_string()));
                }
                let op = match toks[2] {
                    "==" => Cmp::Eq,
                    "!=" => Cmp::Ne,
                    "<" => Cmp::Lt,
                    "<=" => Cmp::Le,
                    ">" => Cmp::Gt,
                    ">=" => Cmp::Ge,
                    _ => return Err(ParseError::InvalidLine(line_no, line.to_string())),
                };
                let value: i32 = toks[3].parse().map_err(|_| ParseError::InvalidLine(line_no, line.to_string()))?;
                push(
                    &mut instrs,
                    &mut instr_lines,
                    Instr::If { var: toks[1].to_string(), op, value, label: toks[5].to_string() },
                    line_no,
                );
            }
            "choice" => {
                let rest = line["choice".len()..].trim();
                let options = parse_choice_options(rest, line_no)?;
                push(&mut instrs, &mut instr_lines, Instr::Choice { options }, line_no);
            }
            "show" => {
                let name = line["show".len()..].trim().to_string();
                if name.is_empty() {
                    return Err(ParseError::InvalidLine(line_no, line.to_string()));
                }
                push(&mut instrs, &mut instr_lines, Instr::Show(name), line_no);
            }
            "hide" => {
                let name = line["hide".len()..].trim().to_string();
                if name.is_empty() {
                    return Err(ParseError::InvalidLine(line_no, line.to_string()));
                }
                push(&mut instrs, &mut instr_lines, Instr::Hide(name), line_no);
            }
            "end" => {
                push(&mut instrs, &mut instr_lines, Instr::End, line_no);
            }
            _ => {
                match line.split_once(':') {
                    Some((speaker, text)) if !speaker.trim().is_empty() => {
                        push(
                            &mut instrs,
                            &mut instr_lines,
                            Instr::Line { speaker: speaker.trim().to_string(), text: text.trim().to_string() },
                            line_no,
                        );
                    }
                    _ => {
                        push(
                            &mut instrs,
                            &mut instr_lines,
                            Instr::Line { speaker: String::new(), text: line.to_string() },
                            line_no,
                        );
                    }
                }
            }
        }
    }

    // Validate jump targets now that every label is known.
    for (instr, line) in instrs.iter().zip(&instr_lines) {
        let target: Option<&str> = match instr {
            Instr::Goto(label) => Some(label),
            Instr::If { label, .. } => Some(label),
            Instr::Choice { options } => {
                for (_, label) in options {
                    if !labels.contains_key(label) {
                        return Err(ParseError::UnknownLabel(*line, label.clone()));
                    }
                }
                None
            }
            _ => None,
        };
        if let Some(label) = target {
            if !labels.contains_key(label) {
                return Err(ParseError::UnknownLabel(*line, label.to_string()));
            }
        }
    }

    Ok(Script { instrs, labels, speaker_colors })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_all_directives() {
        let src = r#"
color Mika 0xFF8000
label start
show Mika
Narration here.
Mika: Hello!
choice "Yes" -> yes | "No" -> no
label yes
set kindness = 1
if kindness >= 1 goto done
label no
Mika: Oh.
label done
hide Mika
end
"#;
        let s = parse_script(src).unwrap();
        assert_eq!(s.speaker_colors["Mika"], Color::from_hex(0xFF8000));
        assert!(s.labels.contains_key("start"));
        assert!(s.labels.contains_key("done"));
        assert!(s.instrs.iter().any(|i| matches!(i, Instr::Choice { options } if options.len() == 2)));
    }

    #[test]
    fn unknown_label_is_an_error_with_line() {
        let src = "Mika: hi\ngoto nowhere\n";
        assert_eq!(parse_script(src), Err(ParseError::UnknownLabel(2, "nowhere".into())));
    }

    #[test]
    fn duplicate_label_is_an_error() {
        let src = "label a\nlabel a\n";
        assert_eq!(parse_script(src), Err(ParseError::DuplicateLabel(2, "a".into())));
    }
}
