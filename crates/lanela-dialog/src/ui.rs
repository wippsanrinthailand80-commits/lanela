//! Rendering a [`Dialog`](crate::Dialog) into a `UiCanvas`: dialog box
//! with name plate and typewriter text, choice buttons stacked above the
//! box, and a click-to-advance area covering the box.

use crate::{Dialog, DialogState};
use lanela_math::Rect;
use lanela_ui::canvas::UiCanvas;

/// What the player did in the dialogue UI this frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DialogAction {
    None,
    /// Clicked the dialog box: caller should `advance()` (the typewriter
    /// completes first, then the line turns — see [`Dialog::advance`]).
    Advance,
    /// Clicked choice `index`: caller should `choose(index)`.
    Choice(usize),
}

/// Word-wraps `text` to lines of at most `max_chars` characters (no
/// trailing spaces). Words longer than the limit are hard-split.
pub fn wrap_text(text: &str, max_chars: usize) -> Vec<String> {
    let max_chars = max_chars.max(1);
    let mut lines = Vec::new();
    let mut current = String::new();
    for word in text.split_whitespace() {
        // Hard-split words longer than a whole line into full-line chunks.
        // Never split right before a Thai combining mark — it would be
        // orphaned from its base character on the next line.
        let mut chunks: Vec<String> = Vec::new();
        let mut rest: &str = word;
        while rest.chars().count() > max_chars {
            let mut head: String = rest.chars().take(max_chars).collect();
            let mut tail = &rest[head.len()..];
            while let Some(c) = tail.chars().next() {
                if !lanela_ui::widgets::is_thai_combining(c) {
                    break;
                }
                head.push(c);
                tail = &tail[c.len_utf8()..];
            }
            chunks.push(head);
            rest = tail;
        }
        chunks.push(rest.to_string());
        for chunk in chunks {
            if current.is_empty() {
                current.push_str(&chunk);
            } else if current.chars().count() + 1 + chunk.chars().count() <= max_chars {
                current.push(' ');
                current.push_str(&chunk);
            } else {
                lines.push(std::mem::take(&mut current));
                current.push_str(&chunk);
            }
        }
    }
    if !current.is_empty() || lines.is_empty() {
        lines.push(current);
    }
    lines
}

/// Draws the dialogue box for `dialog` inside `rect` and reports the
/// player's click. Text is upper-cased for the widget font (the embedded
/// 5x7 bitmap font covers A-Z). Choice buttons are stacked just above the
/// box; click anywhere else in the box to advance.
pub fn draw_dialog_ui(dialog: &mut Dialog, ui: &mut UiCanvas, rect: Rect, id_base: u64) -> DialogAction {
    if dialog.is_finished() {
        ui.panel(id_base, rect);
        ui.label(id_base + 1, rect.grow(-10.0), "THE END");
        return DialogAction::None;
    }

    let mut action = DialogAction::None;

    // Advance area first (under the panel/labels, which are non-interactive
    // so hover falls through to choice buttons registered later).
    if dialog.state() == DialogState::Line {
        if ui.button(id_base, rect, "") {
            action = DialogAction::Advance;
        }
    }
    ui.panel(id_base + 1, rect);

    // Name plate.
    let pad = lanela_math::Vec2::splat(10.0);
    let inner = Rect::from_pos_size(rect.min + pad, rect.size() - pad * 2.0);
    let speaker = dialog.speaker().to_uppercase();
    if !speaker.is_empty() {
        let plate = Rect::from_pos_size(inner.min, lanela_math::Vec2::new(inner.width(), 12.0));
        ui.label(id_base + 2, plate, &speaker);
    }

    // Typewriter text, wrapped to the box width. Thai lines need the
    // taller 18px cell pitch (tone/above/body/below layers) and the
    // wider 10px advance when wrapping.
    let text_top = inner.min.y + if speaker.is_empty() { 2.0 } else { 16.0 };
    let visible = dialog.visible_text().to_uppercase();
    let has_thai = visible.chars().any(|c| ('\u{0E00}'..='\u{0E7F}').contains(&c));
    let line_step = if has_thai { 18.0 } else { 12.0 };
    let chars_per_line = (((inner.width() / if has_thai { 10.0 } else { 8.0 })) as usize).max(1);
    for (i, line) in wrap_text(&visible, chars_per_line).iter().enumerate() {
        let y = text_top + i as f32 * line_step;
        if y + line_step > inner.max.y + 4.0 {
            break;
        }
        let line_rect = Rect::from_pos_size(
            lanela_math::Vec2::new(inner.min.x, y),
            lanela_math::Vec2::new(inner.width(), line_step),
        );
        ui.label(id_base + 3 + i as u64, line_rect, line);
    }

    // "NEXT" hint once the line is fully revealed.
    if dialog.state() == DialogState::Line && dialog.line_complete() {
        let hint = Rect::from_pos_size(
            lanela_math::Vec2::new(inner.max.x - 40.0, inner.max.y - 12.0),
            lanela_math::Vec2::new(40.0, 12.0),
        );
        ui.label(id_base + 90, hint, "NEXT");
    }

    // Choices stacked above the box, widest content wins the click.
    if dialog.state() == DialogState::Choice {
        let choices = dialog.choices();
        let n = choices.len();
        let width = (inner.width() * 0.75).min(360.0).max(140.0);
        let x = rect.min.x + (rect.width() - width) * 0.5;
        for (i, choice) in choices.iter().enumerate() {
            let y = rect.min.y - ((n - i) as f32) * 28.0 - 8.0;
            let r = Rect::from_x_y_w_h(x, y, width, 22.0);
            if ui.button(id_base + 10 + i as u64, r, &choice.to_uppercase()) {
                action = DialogAction::Choice(i);
            }
        }
    }

    action
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wrap_breaks_on_words() {
        let lines = wrap_text("the quick brown fox jumps", 10);
        assert_eq!(lines, vec!["the quick", "brown fox", "jumps"]);
    }

    #[test]
    fn wrap_hard_splits_long_words() {
        let lines = wrap_text("abcdefghijklmnop", 5);
        assert_eq!(lines, vec!["abcde", "fghij", "klmno", "p"]);
    }

    #[test]
    fn wrap_empty_is_one_empty_line() {
        assert_eq!(wrap_text("", 10), vec![String::new()]);
    }
}
