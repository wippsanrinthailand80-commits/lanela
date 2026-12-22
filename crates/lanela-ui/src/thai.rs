//! Thai script rendering for UI labels: base glyphs from the generated
//! 9×12 bitmap table ([`crate::thai_glyphs`], from the Loma font) with
//! combining-mark overlays. `draw_label` routes Thai runs here; Latin
//! text keeps the 5×7 font everywhere else.

use crate::thai_glyphs::{THAI_BASE, THAI_MARKS};
use lanela_math::Color;
use lanela_render::framebuffer::Framebuffer;

/// Glyph cell width in pixels.
pub const THAI_CELL_W: i32 = 9;
/// Cursor advance per Thai base character.
pub const THAI_ADVANCE: u32 = 10;
/// Glyph cell height in pixels.
pub const THAI_CELL_H: i32 = 12;

fn glyph_for(ch: char) -> Option<&'static crate::thai_glyphs::ThaiGlyph> {
    THAI_BASE.binary_search_by_key(&ch, |g| g.ch).ok().map(|i| &THAI_BASE[i])
}

/// True if `ch` has a Thai base glyph (consonant, spacing vowel, Thai digit).
pub fn is_thai_base(ch: char) -> bool {
    glyph_for(ch).is_some()
}

fn plot(fb: &mut Framebuffer, x: i32, y: i32, color: Color) {
    if x >= 0 && y >= 0 {
        fb.set_pixel(x as u32, y as u32, color);
    }
}

/// Draws a Thai base glyph with its cell top-left at `(x, y)`.
/// Returns false if the character has no Thai glyph.
pub fn draw_thai_base(fb: &mut Framebuffer, x: i32, y: i32, ch: char, color: Color) -> bool {
    let Some(g) = glyph_for(ch) else { return false };
    for (row, mask) in g.rows.iter().enumerate() {
        for col in 0..THAI_CELL_W {
            if mask & (1u16 << (8 - col)) != 0 {
                plot(fb, x + col, y + row as i32, color);
            }
        }
    }
    true
}

/// Draws a combining mark over the base cell whose top-left is `(x, y)`:
/// above-base marks sit in the top rows, below-base marks at the baseline.
/// Returns false if the character has no mark glyph.
pub fn draw_thai_mark(fb: &mut Framebuffer, x: i32, y: i32, ch: char, color: Color) -> bool {
    let Some(m) = THAI_MARKS.iter().find(|m| m.ch == ch) else { return false };
    let h = m.rows.len() as i32;
    let mx = x + (THAI_CELL_W - m.width as i32) / 2;
    // Above marks: bottom edge at row 3. Below marks: top edge at row 9.
    let my = if m.above { y + 3 - h } else { y + 9 };
    for (row, mask) in m.rows.iter().enumerate() {
        for col in 0..m.width as i32 {
            if mask & (1u16 << (m.width - 1 - col as u32)) != 0 {
                plot(fb, mx + col, my + row as i32, color);
            }
        }
    }
    true
}
