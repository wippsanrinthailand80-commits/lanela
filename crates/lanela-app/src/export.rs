//! PNG export for headless rendering and screenshot capture.

use lanela_math::Color;
use lanela_render::framebuffer::Framebuffer;
use png::Encoder;

/// Exports a framebuffer to a PNG file at `path`.
pub fn export_png(fb: &Framebuffer, path: &std::path::Path) -> std::io::Result<()> {
    let file = std::fs::File::create(path)?;
    let w = fb.width as u32;
    let h = fb.height as u32;
    let mut encoder = Encoder::new(file, w, h);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header()?;
    let mut data = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h {
        for x in 0..w {
            let c = fb.get_pixel(x, y).unwrap_or(Color::TRANSPARENT);
            let [r, g, b, a] = c.to_rgba8();
            data.push(r);
            data.push(g);
            data.push(b);
            data.push(a);
        }
    }
    writer.write_image_data(&data)?;
    Ok(())
}

/// Exports a framebuffer to PNG bytes in memory.
pub fn export_png_bytes(fb: &Framebuffer) -> std::io::Result<Vec<u8>> {
    let w = fb.width as u32;
    let h = fb.height as u32;
    let mut data = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h {
        for x in 0..w {
            let c = fb.get_pixel(x, y).unwrap_or(Color::TRANSPARENT);
            let [r, g, b, a] = c.to_rgba8();
            data.push(r);
            data.push(g);
            data.push(b);
            data.push(a);
        }
    }
    let mut buf = Vec::new();
    {
        let cursor = std::io::Cursor::new(&mut buf);
        let mut encoder = Encoder::new(cursor, w, h);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header()?;
        writer.write_image_data(&data)?;
    }
    Ok(buf)
}

/// Prints an ASCII preview of the framebuffer to stdout (useful headless).
pub fn ascii_preview(fb: &Framebuffer, cols: u32, rows: u32) -> String {
    let chars = " .:-=+*#%@";
    let mut out = String::new();
    let sx = fb.width as f32 / cols.max(1) as f32;
    let sy = fb.height as f32 / rows.max(1) as f32;
    for ry in 0..rows {
        for cx in 0..cols {
            let x = (cx as f32 * sx) as u32;
            let y = (ry as f32 * sy) as u32;
            let c = fb.get_pixel(x, y).unwrap_or(Color::TRANSPARENT);
            let lum = (c.r * 0.2126 + c.g * 0.7152 + c.b * 0.0722) * c.a;
            let idx = (lum * (chars.len() as f32 - 1.0)).round() as usize;
            out.push(chars.as_bytes()[idx.min(chars.len() - 1)] as char);
        }
        out.push('\n');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use lanela_render::raster;

    #[test]
    fn ascii_preview_is_nonempty() {
        let mut fb = Framebuffer::new(8, 8);
        fb.clear(Color::WHITE);
        raster::fill_rect(&mut fb, 0, 0, 4, 4, Color::BLACK);
        let preview = ascii_preview(&fb, 8, 8);
        assert!(!preview.is_empty());
        assert!(preview.contains('@'));
        assert!(preview.contains(' '));
    }

    #[test]
    fn export_png_bytes_roundtrip() {
        let mut fb = Framebuffer::new(4, 4);
        fb.clear(Color::RED);
        let bytes = export_png_bytes(&fb).unwrap();
        assert!(bytes.len() > 8);
        // PNG signature
        assert_eq!(&bytes[0..8], &[137, 80, 78, 71, 13, 10, 26, 10]);
    }
}
