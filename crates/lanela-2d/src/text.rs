//! Simple bitmap font text rendering primitives.

use lanela_math::{Color, Vec2};

/// A single glyph in a bitmap font.
#[derive(Clone, Copy, Debug)]
pub struct Glyph {
    pub char: char,
    pub advance: f32,
    pub bearing: Vec2,
    pub size: Vec2,
    pub uv: lanela_math::Rect,
}

/// A bitmap font.
#[derive(Clone, Debug, Default)]
pub struct Font {
    pub name: String,
    pub size: f32,
    pub glyphs: Vec<Glyph>,
    pub line_height: f32,
}

impl Font {
    pub fn new(name: &str, size: f32) -> Self {
        Self { name: name.to_string(), size, glyphs: Vec::new(), line_height: size * 1.2 }
    }

    pub fn glyph_for(&self, c: char) -> Option<&Glyph> {
        self.glyphs.iter().find(|g| g.char == c)
    }
}

/// Measured text layout.
#[derive(Clone, Debug, Default)]
pub struct TextLayout {
    pub lines: Vec<TextLine>,
    pub width: f32,
    pub height: f32,
}

#[derive(Clone, Debug, Default)]
pub struct TextLine {
    pub text: String,
    pub x: f32,
    pub y: f32,
    pub width: f32,
}

/// True for Thai combining marks (above/below vowels, tone marks, …).
/// Keep in sync with `lanela_ui::widgets::is_thai_combining`.
fn is_thai_combining(ch: char) -> bool {
    matches!(ch, '\u{0E31}' | '\u{0E34}'..='\u{0E3A}' | '\u{0E47}'..='\u{0E4E}')
}

/// A piece of text ready to be drawn.
#[derive(Clone, Debug)]
pub struct Text {
    pub font_id: u64,
    pub content: String,
    pub position: Vec2,
    pub color: Color,
    pub scale: f32,
    pub wrap_width: Option<f32>,
}

impl Default for Text {
    fn default() -> Self {
        Self { font_id: 0, content: String::new(), position: Vec2::ZERO, color: Color::WHITE, scale: 1.0, wrap_width: None }
    }
}

impl Text {
    pub fn new(font_id: u64, content: &str) -> Self {
        Self { font_id, content: content.to_string(), ..Default::default() }
    }

    pub fn measure(&self, font: &Font) -> TextLayout {
        let mut lines = Vec::new();
        let mut x = 0.0;
        let mut y = 0.0;
        let mut max_w: f32 = 0.0;
        let scale = self.scale;
        let wrap = self.wrap_width.unwrap_or(f32::INFINITY);

        for ch in self.content.chars() {
            // Thai combining marks attach to the previous base character
            // and take no advance of their own.
            if is_thai_combining(ch) {
                continue;
            }
            if ch == '\n' {
                lines.push(TextLine { text: String::new(), x: 0.0, y, width: x });
                y += font.line_height * scale;
                x = 0.0;
                continue;
            }
            let default_glyph = Glyph {
                char: ch,
                advance: font.size * 0.6,
                bearing: Vec2::ZERO,
                size: Vec2::splat(font.size * 0.6),
                uv: lanela_math::Rect::ZERO,
            };
            let g = font.glyph_for(ch).unwrap_or(&default_glyph);
            let advance = g.advance * scale;
            if x + advance > wrap && x > 0.0 {
                lines.push(TextLine { text: String::new(), x: 0.0, y, width: x });
                y += font.line_height * scale;
                x = 0.0;
            }
            x += advance;
            max_w = max_w.max(x);
        }
        lines.push(TextLine { text: self.content.clone(), x: 0.0, y, width: x });
        TextLayout { lines, width: max_w, height: y + font.line_height * scale }
    }
}
