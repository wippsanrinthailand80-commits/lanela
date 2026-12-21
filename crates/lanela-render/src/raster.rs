//! Software rasterizer: lines, circles, filled rectangles and textured quads.

use crate::framebuffer::Framebuffer;
use lanela_math::{Color, Vec2};

/// Draws a horizontal line.
pub fn hline(fb: &mut Framebuffer, x0: u32, x1: u32, y: u32, color: Color) {
    let x0 = x0.min(fb.width.saturating_sub(1));
    let x1 = x1.min(fb.width.saturating_sub(1));
    if y >= fb.height {
        return;
    }
    for x in x0..=x1 {
        fb.set_pixel(x, y, color);
    }
}

/// Draws a vertical line.
pub fn vline(fb: &mut Framebuffer, x: u32, y0: u32, y1: u32, color: Color) {
    let y0 = y0.min(fb.height.saturating_sub(1));
    let y1 = y1.min(fb.height.saturating_sub(1));
    if x >= fb.width {
        return;
    }
    for y in y0..=y1 {
        fb.set_pixel(x, y, color);
    }
}

/// Draws an axis-aligned filled rectangle.
pub fn fill_rect(fb: &mut Framebuffer, x: u32, y: u32, w: u32, h: u32, color: Color) {
    if x >= fb.width || y >= fb.height || w == 0 || h == 0 {
        return;
    }
    let x_end = (x + w).min(fb.width);
    let y_end = (y + h).min(fb.height);
    for yy in y..y_end {
        for xx in x..x_end {
            fb.set_pixel(xx, yy, color);
        }
    }
}

/// Draws the outline of a rectangle.
pub fn stroke_rect(fb: &mut Framebuffer, x: u32, y: u32, w: u32, h: u32, color: Color) {
    if w == 0 || h == 0 {
        return;
    }
    hline(fb, x, x + w.saturating_sub(1), y, color);
    hline(fb, x, x + w.saturating_sub(1), y + h.saturating_sub(1), color);
    vline(fb, x, y, y + h.saturating_sub(1), color);
    vline(fb, x + w.saturating_sub(1), y, y + h.saturating_sub(1), color);
}

/// Bresenham line.
pub fn line(fb: &mut Framebuffer, p0: Vec2, p1: Vec2, color: Color) {
    let mut x0 = p0.x.round() as i32;
    let mut y0 = p0.y.round() as i32;
    let x1 = p1.x.round() as i32;
    let y1 = p1.y.round() as i32;
    let dx = (x1 - x0).abs();
    let dy = (y1 - y0).abs();
    let sx = if x0 < x1 { 1 } else { -1 };
    let sy = if y0 < y1 { 1 } else { -1 };
    let mut err = dx - dy;
    loop {
        if x0 >= 0 && x0 < fb.width as i32 && y0 >= 0 && y0 < fb.height as i32 {
            fb.set_pixel(x0 as u32, y0 as u32, color);
        }
        if x0 == x1 && y0 == y1 {
            break;
        }
        let e2 = 2 * err;
        if e2 > -dy {
            err -= dy;
            x0 += sx;
        }
        if e2 < dx {
            err += dx;
            y0 += sy;
        }
    }
}

/// Fills a convex quadrilateral given its four corners in order.
///
/// Used for transformed sprites: the corners are usually already in screen
/// space. Blends with alpha like [`Framebuffer::set_pixel`].
pub fn fill_quad(fb: &mut Framebuffer, corners: [Vec2; 4], color: Color) {
    let mut min_x = f32::MAX;
    let mut min_y = f32::MAX;
    let mut max_x = f32::MIN;
    let mut max_y = f32::MIN;
    for c in corners {
        min_x = min_x.min(c.x);
        min_y = min_y.min(c.y);
        max_x = max_x.max(c.x);
        max_y = max_y.max(c.y);
    }
    if max_x < 0.0 || max_y < 0.0 || min_x >= fb.width as f32 || min_y >= fb.height as f32 {
        return;
    }
    let x0 = (min_x.floor().max(0.0)) as u32;
    let x1 = (max_x.ceil().min(fb.width as f32 - 1.0)) as u32;
    let y0 = (min_y.floor().max(0.0)) as u32;
    let y1 = (max_y.ceil().min(fb.height as f32 - 1.0)) as u32;

    for y in y0..=y1 {
        for x in x0..=x1 {
            let px = x as f32 + 0.5;
            let py = y as f32 + 0.5;
            if point_in_quad(&corners, px, py) {
                fb.set_pixel(x, y, color);
            }
        }
    }
}

/// Convexity test: the point must be on the same side of every edge.
fn point_in_quad(corners: &[Vec2; 4], px: f32, py: f32) -> bool {
    let mut saw_positive = false;
    let mut saw_negative = false;
    for i in 0..4 {
        let a = corners[i];
        let b = corners[(i + 1) % 4];
        let cross = (b.x - a.x) * (py - a.y) - (b.y - a.y) * (px - a.x);
        if cross > 1e-6 {
            saw_positive = true;
        } else if cross < -1e-6 {
            saw_negative = true;
        }
        if saw_positive && saw_negative {
            return false;
        }
    }
    true
}

/// Strokes the outline of a quadrilateral.
pub fn stroke_quad(fb: &mut Framebuffer, corners: [Vec2; 4], color: Color) {
    for i in 0..4 {
        line(fb, corners[i], corners[(i + 1) % 4], color);
    }
}

/// Draws a filled circle using the midpoint algorithm.
pub fn fill_circle(fb: &mut Framebuffer, cx: i32, cy: i32, radius: i32, color: Color) {
    if radius <= 0 {
        return;
    }
    for y in -radius..=radius {
        for x in -radius..=radius {
            if x * x + y * y <= radius * radius {
                let px = cx + x;
                let py = cy + y;
                if px >= 0 && px < fb.width as i32 && py >= 0 && py < fb.height as i32 {
                    fb.set_pixel(px as u32, py as u32, color);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lanela_math::Vec2;

    #[test]
    fn rect_and_line() {
        let mut fb = Framebuffer::new(10, 10);
        fill_rect(&mut fb, 2, 2, 4, 4, Color::RED);
        assert_eq!(fb.get_pixel(4, 4), Some(Color::RED));
        line(&mut fb, Vec2::new(0.0, 0.0), Vec2::new(9.0, 9.0), Color::WHITE);
        assert_eq!(fb.get_pixel(0, 0), Some(Color::WHITE));
        assert_eq!(fb.get_pixel(9, 9), Some(Color::WHITE));
    }

    #[test]
    fn axis_aligned_quad_fills() {
        let mut fb = Framebuffer::new(16, 16);
        let corners = [
            Vec2::new(2.0, 2.0),
            Vec2::new(10.0, 2.0),
            Vec2::new(10.0, 8.0),
            Vec2::new(2.0, 8.0),
        ];
        fill_quad(&mut fb, corners, Color::GREEN);
        assert_eq!(fb.get_pixel(5, 5), Some(Color::GREEN));
        assert_eq!(fb.get_pixel(1, 1), Some(Color::TRANSPARENT));
        assert_eq!(fb.get_pixel(12, 12), Some(Color::TRANSPARENT));
    }

    #[test]
    fn rotated_quad_respects_corners() {
        let mut fb = Framebuffer::new(32, 32);
        // Diamond: corners at edge midpoints.
        let corners = [
            Vec2::new(16.0, 2.0),
            Vec2::new(30.0, 16.0),
            Vec2::new(16.0, 30.0),
            Vec2::new(2.0, 16.0),
        ];
        fill_quad(&mut fb, corners, Color::MAGENTA);
        assert_eq!(fb.get_pixel(16, 16), Some(Color::MAGENTA));
        assert_eq!(fb.get_pixel(1, 1), Some(Color::TRANSPARENT));
        assert_eq!(fb.get_pixel(30, 30), Some(Color::TRANSPARENT));
    }

    #[test]
    fn quad_blends_with_alpha() {
        let mut fb = Framebuffer::new(4, 4);
        fb.clear(Color::WHITE);
        let corners = [
            Vec2::new(0.0, 0.0),
            Vec2::new(4.0, 0.0),
            Vec2::new(4.0, 4.0),
            Vec2::new(0.0, 4.0),
        ];
        fill_quad(&mut fb, corners, Color::new(0.0, 0.0, 0.0, 0.5));
        let c = fb.get_pixel(2, 2).unwrap();
        assert!((c.r - 0.5).abs() < 1e-3);
    }
}
