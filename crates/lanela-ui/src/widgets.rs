//! Widget drawing helpers and primitive shapes used by `UiCanvas`.

use crate::canvas::WidgetNode;
use crate::style::{StateColors, Theme, WidgetState};
use lanela_math::{Color, Rect, Vec2};
use lanela_render::framebuffer::Framebuffer;
use lanela_render::raster;

/// Result of a widget hit-test.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WidgetInteraction {
    None,
    Hovered,
    Pressed,
}

/// Renders all registered widgets into the framebuffer.
pub fn draw_all(fb: &mut Framebuffer, canvas: &crate::canvas::UiCanvas) {
    for w in canvas.widgets() {
        draw_widget(fb, w, canvas.theme());
    }
}

fn draw_widget(fb: &mut Framebuffer, w: &WidgetNode, theme: &Theme) {
    let colors = theme.colors_for(w.state);
    match w.kind {
        crate::canvas::WidgetKind::Panel => {
            draw_panel(fb, w.rect, colors);
        }
        crate::canvas::WidgetKind::Label => {
            draw_label(fb, w.rect, &w.label, colors);
        }
        crate::canvas::WidgetKind::Button => {
            draw_button(fb, w.rect, &w.label, colors);
        }
        crate::canvas::WidgetKind::Checkbox => {
            draw_checkbox(fb, w.rect, &w.label, colors);
        }
        crate::canvas::WidgetKind::Slider => {
            draw_slider(fb, w.rect, &w.label, colors);
        }
        crate::canvas::WidgetKind::TextInput => {
            draw_text_input(fb, w.rect, &w.label, colors, w.state);
        }
        crate::canvas::WidgetKind::AnalogStick { value } => {
            draw_analog_stick(fb, w.rect, value, colors);
        }
    }
}

fn draw_analog_stick(fb: &mut Framebuffer, rect: Rect, value: Vec2, colors: StateColors) {
    let center = rect.center();
    let radius = (rect.width().min(rect.height()) * 0.5).max(1.0);
    let (cx, cy, r) = (center.x as i32, center.y as i32, radius as i32);
    // Base: border ring with a darkened face inside.
    raster::fill_circle(fb, cx, cy, r, colors.border);
    if r > 2 {
        raster::fill_circle(fb, cx, cy, r - 2, colors.background.scale_rgb(0.7));
    }
    // Direction ticks (right/left/up/down dots at the rim).
    let tick_r = (r - 5).max(1);
    for (dx, dy) in [(1.0f32, 0.0f32), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
        raster::fill_circle(fb, cx + (dx * tick_r as f32) as i32, cy + (dy * tick_r as f32) as i32, 1, colors.border);
    }
    // Knob: offset by the deflection, travel limited to radius - knob_r.
    let knob_r = (radius * 0.38).max(3.0) as i32;
    let travel = (radius - knob_r as f32).max(0.0);
    let kx = cx + (value.x.clamp(-1.0, 1.0) * travel) as i32;
    let ky = cy + (value.y.clamp(-1.0, 1.0) * travel) as i32;
    raster::fill_circle(fb, kx, ky, knob_r, colors.text);
    raster::fill_circle(fb, kx - knob_r / 3, ky - knob_r / 3, (knob_r / 3).max(1), Color::WHITE);
}

fn draw_panel(fb: &mut Framebuffer, rect: Rect, colors: StateColors) {
    fill_rect_rounded(fb, rect, colors.background);
    stroke_rect_rounded(fb, rect, colors.border, theme_border_width());
}

/// True for Thai combining marks (above/below vowels, tone marks,
/// thanthakhat, nikhahit, phinthu). They attach to the preceding base
/// character instead of occupying their own advance cell.
pub fn is_thai_combining(ch: char) -> bool {
    matches!(ch, '\u{0E31}' | '\u{0E34}'..='\u{0E3A}' | '\u{0E47}'..='\u{0E4E}')
}

fn draw_label(fb: &mut Framebuffer, rect: Rect, text: &str, colors: StateColors) {
    // Latin text uses the 5x7 bitmap font; Thai runs use the generated
    // 9x12 Thai glyphs (crate::thai). Thai combining marks overlay the
    // previous base cell instead of advancing the cursor.
    let y = (rect.min.y + (rect.height() - 7.0) * 0.5).round().max(0.0) as u32;
    let thai_y = y as i32 - 6; // 18px Thai cells (body rows 7-14 align near the Latin line)
    let mut cursor_x = rect.min.x as u32;
    let mut base: Option<(u32, bool)> = None; // (cell x, was_thai)
    for ch in text.chars() {
        if ch.is_whitespace() {
            cursor_x += 8;
            base = None;
            continue;
        }
        if is_thai_combining(ch) {
            match base {
                Some((bx, true)) => {
                    crate::thai::draw_thai_mark(fb, bx as i32, thai_y, ch, colors.text);
                }
                Some((bx, false)) => {
                    // Mark after a Latin base: overlay the mark pattern
                    // centered on the Latin cell if we have one.
                    if !crate::thai::draw_thai_mark(fb, bx as i32 - 2, thai_y, ch, colors.text) {
                        draw_ascii_char(fb, bx, y, ch, colors.text);
                    }
                }
                None => {
                    if crate::thai::draw_thai_mark(fb, cursor_x as i32, thai_y, ch, colors.text) {
                        cursor_x += crate::thai::THAI_ADVANCE;
                    } else {
                        draw_ascii_char(fb, cursor_x, y, ch, colors.text);
                        cursor_x += 8;
                    }
                }
            }
            continue;
        }
        if crate::thai::draw_thai_base(fb, cursor_x as i32, thai_y, ch, colors.text) {
            base = Some((cursor_x, true));
            cursor_x += crate::thai::THAI_ADVANCE;
        } else {
            draw_ascii_char(fb, cursor_x, y, ch, colors.text);
            base = Some((cursor_x, false));
            cursor_x += 8;
        }
    }
}

fn draw_button(fb: &mut Framebuffer, rect: Rect, label: &str, colors: StateColors) {
    fill_rect_rounded(fb, rect, colors.background);
    stroke_rect_rounded(fb, rect, colors.border, theme_border_width());
    draw_label(fb, rect, label, colors);
}

fn draw_checkbox(fb: &mut Framebuffer, rect: Rect, label: &str, colors: StateColors) {
    let box_size = rect.height().min(20.0);
    let box_rect = Rect::from_pos_size(rect.min, Vec2::splat(box_size));
    fill_rect_rounded(fb, box_rect, colors.background);
    stroke_rect_rounded(fb, box_rect, colors.border, theme_border_width());
    if label.contains('x') {
        let inner = box_rect.grow(-box_size * 0.25);
        raster::fill_rect(fb, inner.min.x as u32, inner.min.y as u32, inner.width() as u32, inner.height() as u32, colors.text);
    }
    let text_rect = Rect::from_pos_size(Vec2::new(rect.min.x + box_size + 8.0, rect.min.y), Vec2::new(rect.width() - box_size - 8.0, rect.height()));
    draw_label(fb, text_rect, label, colors);
}

fn draw_slider(fb: &mut Framebuffer, rect: Rect, label: &str, colors: StateColors) {
    let track_h = 6.0;
    let track_y = rect.min.y + rect.height() * 0.5 - track_h * 0.5;
    let track = Rect::from_pos_size(Vec2::new(rect.min.x, track_y), Vec2::new(rect.width(), track_h));
    raster::fill_rect(fb, track.min.x as u32, track.min.y as u32, track.width() as u32, track.height() as u32, colors.border.scale_rgb(0.6));
    // Parse value from label like "0.42"
    let value: f32 = label.parse().unwrap_or(0.0_f32).clamp(0.0_f32, 1.0_f32);
    let fill_w = rect.width() * value;
    let fill = Rect::from_pos_size(Vec2::new(rect.min.x, track_y), Vec2::new(fill_w, track_h));
    raster::fill_rect(fb, fill.min.x as u32, fill.min.y as u32, fill.width() as u32, fill.height() as u32, colors.text);
    draw_label(fb, rect, label, colors);
}

fn draw_text_input(fb: &mut Framebuffer, rect: Rect, text: &str, colors: StateColors, state: WidgetState) {
    fill_rect_rounded(fb, rect, colors.background);
    stroke_rect_rounded(fb, rect, if state == WidgetState::Focused { Color::YELLOW } else { colors.border }, theme_border_width());
    let text_rect = Rect::from_pos_size(rect.min + Vec2::splat(4.0), rect.size() - Vec2::splat(8.0));
    draw_label(fb, text_rect, text, colors);
    // Blinking cursor when focused (combining marks take no advance;
    // Thai bases advance 10px, Latin 8px)
    if state == WidgetState::Focused {
        let advance_px: u32 = text
            .chars()
            .map(|c| {
                if is_thai_combining(c) {
                    0
                } else if crate::thai::is_thai_base(c) {
                    crate::thai::THAI_ADVANCE
                } else {
                    8
                }
            })
            .sum();
        let cx = (text_rect.min.x + advance_px as f32) as u32;
        let cy = text_rect.min.y as u32;
        let ch = text_rect.height() as u32;
        for y in cy..cy.saturating_add(ch) {
            fb.set_pixel(cx, y, colors.text);
        }
    }
}

fn fill_rect_rounded(fb: &mut Framebuffer, rect: Rect, color: Color) {
    lanela_render::raster::fill_rect(fb, rect.min.x as u32, rect.min.y as u32, rect.width() as u32, rect.height() as u32, color);
}

fn stroke_rect_rounded(fb: &mut Framebuffer, rect: Rect, color: Color, _radius: f32) {
    lanela_render::raster::stroke_rect(fb, rect.min.x as u32, rect.min.y as u32, rect.width() as u32, rect.height() as u32, color);
}

fn theme_border_width() -> f32 { 1.0 }

fn draw_ascii_char(fb: &mut Framebuffer, x: u32, y: u32, ch: char, color: Color) {
    // 5x7 bitmap font for a small subset of printable ASCII.
    let bitmap: u64 = match ch {
        'A' => 0b01110_10001_10001_11111_10001_10001_10001,
        'B' => 0b11110_10001_11110_10001_10001_10001_11110,
        'C' => 0b01111_10000_10000_10000_10000_10000_01111,
        'D' => 0b11110_10001_10001_10001_10001_10001_11110,
        'E' => 0b11111_10000_11110_10000_10000_10000_11111,
        'F' => 0b11111_10000_11110_10000_10000_10000_10000,
        'G' => 0b01111_10000_10000_10111_10001_10001_01111,
        'H' => 0b10001_10001_11111_10001_10001_10001_10001,
        'I' => 0b11111_00100_00100_00100_00100_00100_11111,
        'J' => 0b00111_00010_00010_00010_10010_10010_01100,
        'K' => 0b10001_10010_10100_11000_10100_10010_10001,
        'L' => 0b10000_10000_10000_10000_10000_10000_11111,
        'M' => 0b10001_11011_10101_10001_10001_10001_10001,
        'N' => 0b10001_11001_10101_10011_10001_10001_10001,
        'O' => 0b01110_10001_10001_10001_10001_10001_01110,
        'P' => 0b11110_10001_11110_10000_10000_10000_10000,
        'Q' => 0b01110_10001_10001_10101_10011_10001_01110,
        'R' => 0b11110_10001_11110_10100_10010_10001_10001,
        'S' => 0b01111_10000_01110_00001_00001_10001_01110,
        'T' => 0b11111_00100_00100_00100_00100_00100_00100,
        'U' => 0b10001_10001_10001_10001_10001_10001_01110,
        'V' => 0b10001_10001_10001_10001_10001_01010_00100,
        'W' => 0b10001_10001_10101_10101_11011_10001_10001,
        'X' => 0b10001_10001_01010_00100_01010_10001_10001,
        'Y' => 0b10001_10001_01010_00100_00100_00100_00100,
        'Z' => 0b11111_00001_00010_00100_01000_10000_11111,
        '0' => 0b01110_10001_10101_10101_10101_10001_01110,
        '1' => 0b00100_01100_00100_00100_00100_00100_01110,
        '2' => 0b01111_00001_00010_00100_01000_10000_11111,
        '3' => 0b11111_00001_00111_00001_00001_10001_01110,
        '4' => 0b00010_00110_01010_10010_11111_00010_00010,
        '5' => 0b11111_10000_11110_00001_00001_10001_01110,
        '6' => 0b01110_10000_11110_10001_10001_10001_01110,
        '7' => 0b11111_00001_00010_00100_01000_01000_01000,
        '8' => 0b01110_10001_01110_10001_10001_10001_01110,
        '9' => 0b01110_10001_10001_01111_00001_00010_01100,
        // Thai glyphs (consonants, vowels, combining marks, digits) —
        // generated table between the markers below; patterns are
        // simplified 5x7 forms. Marks are designed to overlay a base
        // consonant in the same cell (see draw_label clustering).
        // THAI_GLYPHS_START
        // (Thai glyphs moved to crate::thai_glyphs — generated from Loma)
        // THAI_GLYPHS_END
        ' ' => 0,
        '.' => 0b00000_00000_00000_00000_00000_00100_00100,
        ',' => 0b00000_00000_00000_00000_00100_00100_00000,
        ':' => 0b00000_00100_00000_00000_00100_00100_00000,
        '!' => 0b00100_00100_00100_00100_00100_00000_00100,
        '?' => 0b01110_00001_00010_00100_00000_00100_00000,
        '-' => 0b00000_00000_00100_00000_00000_00000_00000,
        '+' => 0b00000_00100_00100_01110_00100_00100_00000,
        '=' => 0b00000_00000_01110_00000_01110_00000_00000,
        'x' => 0b10001_01010_00100_01010_10001_00000_00000,
        '[' => 0b11110_10000_10000_10000_10000_10000_11110,
        ']' => 0b01111_00001_00001_00001_00001_00001_01111,
        '(' => 0b00010_00100_01000_01000_01000_00100_00010,
        ')' => 0b01000_00100_00010_00010_00010_00100_01000,
        '/' => 0b00001_00010_00010_00100_01000_01000_10000,
        '\'' => 0b00100_00100_00000_00000_00000_00000_00000,
        '_' => 0b00000_00000_00000_00000_00000_00000_11111,
        '%' => 0b11001_11010_00010_00100_01000_01011_10011,
        _ => 0,
    };
    let glyph_w = 5;
    let glyph_h = 7;
    for row in 0..glyph_h {
        for col in 0..glyph_w {
            // The literal groups run top-to-bottom, and within a group the
            // leftmost pixel is the most significant bit.
            let bit = 1u64 << ((glyph_h - 1 - row) * glyph_w + (glyph_w - 1 - col));
            if bitmap & bit != 0 {
                let px = x + col;
                let py = y + row;
                if px < fb.width && py < fb.height {
                    fb.set_pixel(px, py, color);
                }
            }
        }
    }
}

/// Returns whether a point is inside the widget rect.
pub fn widget_contains(w: &WidgetNode, point: Vec2) -> bool {
    w.rect.contains(point)
}

/// Determines the interaction state for a widget given hover/active ids.
pub fn widget_interaction(w: &WidgetNode, hovered: Option<u64>, active: Option<u64>) -> WidgetInteraction {
    if w.disabled {
        return WidgetInteraction::None;
    }
    if active == Some(w.id) {
        return WidgetInteraction::Pressed;
    }
    if hovered == Some(w.id) {
        return WidgetInteraction::Hovered;
    }
    WidgetInteraction::None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::canvas::{WidgetNode, WidgetKind};
    use crate::style::{Theme, WidgetState};

    #[test]
    fn interaction_states() {
        let w = WidgetNode { id: 1, rect: Default::default(), kind: WidgetKind::Button, state: WidgetState::Normal, disabled: false, label: String::new() };
        assert_eq!(widget_interaction(&w, Some(1), None), WidgetInteraction::Hovered);
        assert_eq!(widget_interaction(&w, Some(1), Some(1)), WidgetInteraction::Pressed);
        let disabled = WidgetNode { disabled: true, ..w };
        assert_eq!(widget_interaction(&disabled, Some(1), Some(1)), WidgetInteraction::None);
    }

    #[test]
    fn draw_button_does_not_panic() {
        let mut fb = Framebuffer::new(40, 20);
        let theme = Theme::default();
        let w = WidgetNode { id: 1, rect: Rect::from_x_y_w_h(2.0, 2.0, 16.0, 8.0), kind: WidgetKind::Button, state: WidgetState::Normal, disabled: false, label: "OK".into() };
        draw_button(&mut fb, w.rect, &w.label, theme.colors_for(w.state));
        assert!(fb.get_pixel(2, 2).is_some());
    }

    #[test]
    fn ascii_char_renders() {
        let mut fb = Framebuffer::new(10, 10);
        draw_ascii_char(&mut fb, 0, 0, 'A', Color::WHITE);
        // 'A' top row is 01110 -> column 2 is lit, column 0 is not.
        assert_eq!(fb.get_pixel(2, 0), Some(Color::WHITE));
        assert_eq!(fb.get_pixel(0, 0), Some(Color::TRANSPARENT));
    }

    #[test]
    fn four_has_diagonal_and_crossbar() {
        // '4' must read as a four (diagonal from upper-right down to the
        // crossbar, right stem continuing below), not as a ¥/H shape:
        //   ...#.   <- top of the right stem only (no left stroke)
        //   ..##.
        //   .#.#.
        //   #..#.   <- diagonal reaches the left edge above the bar
        //   #####
        //   ...#.
        //   ...#.
        let mut fb = Framebuffer::new(10, 10);
        draw_ascii_char(&mut fb, 0, 0, '4', Color::WHITE);
        assert_eq!(fb.get_pixel(3, 0), Some(Color::WHITE), "stem top");
        assert_eq!(fb.get_pixel(0, 0), Some(Color::TRANSPARENT), "no upper-left stroke");
        assert_eq!(fb.get_pixel(0, 3), Some(Color::WHITE), "diagonal foot");
        assert_eq!(fb.get_pixel(4, 4), Some(Color::WHITE), "crossbar right end");
        assert_eq!(fb.get_pixel(3, 6), Some(Color::WHITE), "stem continues below bar");
        assert_eq!(fb.get_pixel(0, 6), Some(Color::TRANSPARENT), "nothing below-left of stem");
    }

    #[test]
    fn thai_base_and_mark_render() {
        let theme = Theme::default();
        let colors = theme.colors_for(WidgetState::Normal);
        let lit = |text: &str| -> usize {
            let mut fb = Framebuffer::new(60, 20);
            fb.clear(Color::TRANSPARENT);
            draw_label(&mut fb, Rect::from_x_y_w_h(0.0, 0.0, 60.0, 14.0), text, colors);
            fb.pixels().iter().filter(|p| p.a > 0.0).count()
        };
        assert!(lit("ก") > 10, "Thai consonant renders");
        assert!(lit("สวัสดีครับ") > lit("ส"), "Thai word renders with clusters");
        // A combining mark adds pixels over its base (overlay, same cell).
        assert!(lit("กิ") >= lit("ก"));
        assert!(crate::thai::is_thai_base('ก'));
        assert!(!crate::thai::is_thai_base('A'));
        assert!(is_thai_combining('ิ'));
        assert!(!is_thai_combining('ก'));
    }

    #[test]
    fn glyphs_are_not_mirrored() {
        let mut fb = Framebuffer::new(10, 10);
        draw_ascii_char(&mut fb, 0, 0, 'L', Color::WHITE);
        // 'L' top row is 10000: the left column must be lit, not the right.
        assert_eq!(fb.get_pixel(0, 0), Some(Color::WHITE));
        assert_eq!(fb.get_pixel(4, 0), Some(Color::TRANSPARENT));
        // Bottom row is 11111: both ends lit.
        assert_eq!(fb.get_pixel(0, 6), Some(Color::WHITE));
        assert_eq!(fb.get_pixel(4, 6), Some(Color::WHITE));
    }
}
