//! Framebuffer: a grid of pixels with alpha blending.

use lanela_math::Color;

/// A mutable framebuffer of `Color` pixels.
#[derive(Clone, Debug)]
pub struct Framebuffer {
    pub width: u32,
    pub height: u32,
    pixels: Vec<Color>,
}

impl Framebuffer {
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            width,
            height,
            pixels: vec![Color::TRANSPARENT; (width * height) as usize],
        }
    }

    pub fn clear(&mut self, color: Color) {
        for p in self.pixels.iter_mut() {
            *p = color;
        }
    }

    #[inline]
    fn index(&self, x: u32, y: u32) -> Option<usize> {
        if x < self.width && y < self.height {
            Some((y * self.width + x) as usize)
        } else {
            None
        }
    }

    /// Sets a pixel with alpha blending over the existing color.
    pub fn set_pixel(&mut self, x: u32, y: u32, color: Color) {
        let Some(i) = self.index(x, y) else { return };
        let dst = &mut self.pixels[i];
        let src = color.premultiply();
        let inv = 1.0 - src.a;
        *dst = Color {
            r: src.r + dst.r * inv,
            g: src.g + dst.g * inv,
            b: src.b + dst.b * inv,
            a: src.a + dst.a * inv,
        };
    }

    /// Sets a pixel without blending.
    pub fn set_pixel_raw(&mut self, x: u32, y: u32, color: Color) {
        if let Some(i) = self.index(x, y) {
            self.pixels[i] = color;
        }
    }

    pub fn get_pixel(&self, x: u32, y: u32) -> Option<Color> {
        self.index(x, y).map(|i| self.pixels[i])
    }

    pub fn pixels(&self) -> &[Color] {
        &self.pixels
    }

    pub fn pixels_mut(&mut self) -> &mut [Color] {
        &mut self.pixels
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clear_and_set() {
        let mut fb = Framebuffer::new(4, 4);
        fb.clear(Color::RED);
        assert_eq!(fb.get_pixel(0, 0), Some(Color::RED));
        fb.set_pixel_raw(2, 2, Color::BLUE);
        assert_eq!(fb.get_pixel(2, 2), Some(Color::BLUE));
    }

    #[test]
    fn out_of_bounds_is_noop() {
        let mut fb = Framebuffer::new(2, 2);
        fb.set_pixel(10, 10, Color::WHITE);
        assert_eq!(fb.get_pixel(10, 10), None);
    }
}
