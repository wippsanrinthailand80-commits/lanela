//! Textures: RGBA pixel images that sprites can sample.
//!
//! A [`Texture`] is a plain grid of [`Color`] texels — the software
//! renderer's counterpart to a GPU texture. Load one from a PNG file with
//! [`Texture::load_png`] / [`Texture::load_png_bytes`], or build one
//! procedurally with [`Texture::new`] and [`Texture::set_pixel`]. Sampling
//! is nearest-neighbour with coordinates clamped to `[0, 1]`.

use lanela_math::Color;
use std::io::{self, Cursor, Read};

/// An RGBA image that can be sampled by the rasterizer.
#[derive(Clone, Debug)]
pub struct Texture {
    pub width: u32,
    pub height: u32,
    pixels: Vec<Color>,
}

impl Texture {
    /// Creates an all-transparent texture of the given size.
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            width,
            height,
            pixels: vec![Color::TRANSPARENT; (width * height) as usize],
        }
    }

    /// Creates a texture from `width * height` texels in row-major order.
    ///
    /// Returns `None` if the pixel count does not match the dimensions.
    pub fn from_pixels(width: u32, height: u32, pixels: Vec<Color>) -> Option<Self> {
        if pixels.len() != (width * height) as usize {
            return None;
        }
        Some(Self { width, height, pixels })
    }

    /// Creates a texture filled with a single color.
    pub fn solid(width: u32, height: u32, color: Color) -> Self {
        Self { width, height, pixels: vec![color; (width * height) as usize] }
    }

    /// Loads a texture from a PNG file on disk.
    pub fn load_png(path: &std::path::Path) -> io::Result<Self> {
        let file = std::fs::File::open(path)?;
        Self::decode_png(file)
    }

    /// Loads a texture from PNG bytes held in memory.
    pub fn load_png_bytes(bytes: &[u8]) -> io::Result<Self> {
        Self::decode_png(Cursor::new(bytes))
    }

    fn decode_png<R: Read>(reader: R) -> io::Result<Self> {
        let map_err = |e: png::DecodingError| io::Error::new(io::ErrorKind::InvalidData, e);
        let mut decoder = png::Decoder::new(reader);
        // Expand palette/grey images to full samples and strip 16-bit input
        // down to 8-bit so texels always arrive as bytes.
        decoder.set_transformations(
            png::Transformations::EXPAND | png::Transformations::STRIP_16,
        );
        let mut reader = decoder.read_info().map_err(map_err)?;
        let mut buf = vec![0u8; reader.output_buffer_size()];
        let info = reader.next_frame(&mut buf).map_err(map_err)?;

        // After STRIP_16 the depth is 8, but handle 16 defensively by taking
        // the high byte of each big-endian sample.
        let bytes_per_sample = match info.bit_depth {
            png::BitDepth::Eight => 1,
            png::BitDepth::Sixteen => 2,
            _ => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "unsupported PNG bit depth",
                ))
            }
        };
        let channels = info.color_type.samples();
        let sample = |x: u32, y: u32, ch: usize, buf: &[u8]| -> u8 {
            buf[y as usize * info.line_size + (x as usize * channels + ch) * bytes_per_sample]
        };

        let mut pixels = Vec::with_capacity((info.width * info.height) as usize);
        for y in 0..info.height {
            for x in 0..info.width {
                let c = match info.color_type {
                    png::ColorType::Rgba => Color::rgba8(
                        sample(x, y, 0, &buf),
                        sample(x, y, 1, &buf),
                        sample(x, y, 2, &buf),
                        sample(x, y, 3, &buf),
                    ),
                    png::ColorType::Rgb => Color::rgba8(
                        sample(x, y, 0, &buf),
                        sample(x, y, 1, &buf),
                        sample(x, y, 2, &buf),
                        255,
                    ),
                    png::ColorType::GrayscaleAlpha => {
                        let g = sample(x, y, 0, &buf);
                        Color::rgba8(g, g, g, sample(x, y, 1, &buf))
                    }
                    png::ColorType::Grayscale => {
                        let g = sample(x, y, 0, &buf);
                        Color::rgba8(g, g, g, 255)
                    }
                    png::ColorType::Indexed => {
                        return Err(io::Error::new(
                            io::ErrorKind::InvalidData,
                            "indexed PNG was not expanded",
                        ))
                    }
                };
                pixels.push(c);
            }
        }
        Ok(Self { width: info.width, height: info.height, pixels })
    }

    /// Sets a texel without blending (textures are sources, not targets).
    pub fn set_pixel(&mut self, x: u32, y: u32, color: Color) {
        if x < self.width && y < self.height {
            self.pixels[(y * self.width + x) as usize] = color;
        }
    }

    /// Returns the texel at `(x, y)`, or `None` when out of bounds.
    pub fn get_pixel(&self, x: u32, y: u32) -> Option<Color> {
        if x < self.width && y < self.height {
            Some(self.pixels[(y * self.width + x) as usize])
        } else {
            None
        }
    }

    /// The texels in row-major order.
    pub fn pixels(&self) -> &[Color] {
        &self.pixels
    }

    /// Samples the texture at normalized coordinates `(u, v)`.
    ///
    /// Nearest-neighbour: `u`/`v` are clamped to `[0, 1]` and mapped onto
    /// texels, so `sample(0, 0)` is the top-left texel and `sample(1, 1)`
    /// the bottom-right one. An empty texture samples as transparent.
    pub fn sample(&self, u: f32, v: f32) -> Color {
        if self.width == 0 || self.height == 0 {
            return Color::TRANSPARENT;
        }
        let x = ((u.clamp(0.0, 1.0) * self.width as f32) as u32).min(self.width - 1);
        let y = ((v.clamp(0.0, 1.0) * self.height as f32) as u32).min(self.height - 1);
        self.get_pixel(x, y).unwrap_or(Color::TRANSPARENT)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn sample_texture() -> Texture {
        // 2x2: red, green / blue, white.
        Texture::from_pixels(
            2,
            2,
            vec![Color::RED, Color::GREEN, Color::BLUE, Color::WHITE],
        )
        .unwrap()
    }

    #[test]
    fn sample_maps_uv_to_nearest_texel() {
        let tex = sample_texture();
        assert_eq!(tex.sample(0.0, 0.0), Color::RED);
        assert_eq!(tex.sample(0.49, 0.49), Color::RED);
        assert_eq!(tex.sample(0.5, 0.0), Color::GREEN);
        assert_eq!(tex.sample(0.0, 0.5), Color::BLUE);
        assert_eq!(tex.sample(1.0, 1.0), Color::WHITE);
    }

    #[test]
    fn sample_clamps_out_of_range_uv() {
        let tex = sample_texture();
        assert_eq!(tex.sample(-3.0, -1.0), Color::RED);
        assert_eq!(tex.sample(9.0, 9.0), Color::WHITE);
        assert_eq!(Texture::new(0, 0).sample(0.5, 0.5), Color::TRANSPARENT);
    }

    #[test]
    fn from_pixels_rejects_wrong_count() {
        assert!(Texture::from_pixels(2, 2, vec![Color::RED]).is_none());
        assert!(Texture::from_pixels(1, 1, vec![Color::RED]).is_some());
    }

    #[test]
    fn png_bytes_roundtrip() {
        // Encode the 2x2 texture as PNG bytes, then decode it back.
        let tex = sample_texture();
        let mut bytes = Vec::new();
        {
            let mut encoder = png::Encoder::new(Cursor::new(&mut bytes), 2, 2);
            encoder.set_color(png::ColorType::Rgba);
            encoder.set_depth(png::BitDepth::Eight);
            let mut writer = encoder.write_header().unwrap();
            let mut data = Vec::new();
            for c in tex.pixels() {
                data.extend_from_slice(&c.to_rgba8());
            }
            writer.write_image_data(&data).unwrap();
        }
        let decoded = Texture::load_png_bytes(&bytes).unwrap();
        assert_eq!(decoded.width, 2);
        assert_eq!(decoded.height, 2);
        assert_eq!(decoded.get_pixel(0, 0), Some(Color::RED));
        assert_eq!(decoded.get_pixel(1, 0), Some(Color::GREEN));
        assert_eq!(decoded.get_pixel(0, 1), Some(Color::BLUE));
        assert_eq!(decoded.get_pixel(1, 1), Some(Color::WHITE));
    }

    #[test]
    fn png_garbage_is_an_error_not_a_panic() {
        assert!(Texture::load_png_bytes(b"not a png").is_err());
        let mut sink = Vec::new();
        sink.write_all(b"").unwrap();
        assert!(Texture::load_png(std::path::Path::new("/nonexistent/lanela.png")).is_err());
    }
}
