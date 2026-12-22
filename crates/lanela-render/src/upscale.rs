//! Temporal/spatial upscaling support: render small, display large.
//!
//! lanela's renderer is a CPU software rasterizer with no GPU device, so
//! the vendor GPU paths cannot execute here. What runs everywhere is:
//!
//! - [`UpscaleMode::Fsr`] — an FSR1-style edge-adaptive spatial upsampler
//!   (EASU-inspired: bilinear base plus contrast-scaled sharpening clamped
//!   to the local 3×3 range, so edges stay crisp without halos). This is
//!   the same *class* of algorithm as AMD FidelityFX Super Resolution 1,
//!   implemented on CPU framebuffers; FSR 2/3 (temporal, GPU compute)
//!   would need a Vulkan/DX12 backend this engine does not have.
//! - [`UpscaleMode::Bilinear`] — plain bilinear stretch (soft).
//! - [`UpscaleMode::Dlss`] — requested DLSS resolves through
//!   [`UpscaleMode::effective`] to FSR when DLSS is unavailable (it needs
//!   an NVIDIA RTX GPU and the proprietary NGX SDK; see
//!   [`capabilities`]). Asking for DLSS never fails: you always get the
//!   best available upscaler, which is how games should expose the option.
//!
//! Pair with [`UpscaleQuality`] preset scales (the same factors FSR uses:
//! Ultra Quality 0.5×, Quality 0.67×, Balanced 0.77×, Performance 0.83×).
//! The runner applies this automatically when `render_scale < 1.0`.

use crate::framebuffer::Framebuffer;
use lanela_math::Color;

/// What hardware/software acceleration this build can actually use.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Capabilities {
    /// CPU ray tracing ([`crate::raytrace`]) works on any framebuffer.
    pub software_ray_tracing: bool,
    /// FSR1-style spatial upscaling on CPU framebuffers.
    pub fsr1_software: bool,
    /// GPU ray tracing (DXR/Vulkan RT): needs a GPU backend — absent here.
    pub hardware_ray_tracing: bool,
    /// FSR 2/3 temporal GPU upscaling: needs a Vulkan/DX12 backend.
    pub fsr2_gpu: bool,
    /// NVIDIA DLSS: needs an RTX GPU + NGX SDK + GPU backend.
    pub dlss: bool,
    /// Feature bitmask: 1 SW ray tracing, 2 FSR1 SW, 4 DLSS, 8 HW RT, 16 FSR2 GPU.
    pub feature_bits: u32,
}

/// Capabilities of this renderer build. The software paths are always
/// available; the GPU-vendor paths report false because the engine has
/// no GPU device — [`UpscaleMode::effective`] falls back gracefully.
pub fn capabilities() -> Capabilities {
    Capabilities {
        software_ray_tracing: true,
        fsr1_software: true,
        hardware_ray_tracing: false,
        fsr2_gpu: false,
        dlss: false,
        feature_bits: 0b0001 | 0b0010,
    }
}

/// Requested upscaler. `Dlss` means "DLSS if available, else best fallback".
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UpscaleMode {
    /// No upscaling (render at display resolution). When forced onto a
    /// differently-sized target via [`upscale_into`], acts as nearest.
    Off,
    Bilinear,
    /// FSR1-style edge-adaptive spatial upsampling.
    Fsr,
    /// DLSS when available; falls back to FSR, then Bilinear.
    Dlss,
}

impl UpscaleMode {
    /// The mode that will actually run given `caps`.
    pub fn effective(self, caps: &Capabilities) -> UpscaleMode {
        match self {
            UpscaleMode::Dlss if caps.dlss => UpscaleMode::Dlss,
            UpscaleMode::Dlss if caps.fsr1_software => UpscaleMode::Fsr,
            UpscaleMode::Dlss => UpscaleMode::Bilinear,
            UpscaleMode::Fsr if !caps.fsr1_software => UpscaleMode::Bilinear,
            other => other,
        }
    }

    /// Parses the C ABI mode integer: 0 off, 1 bilinear, 2 FSR, 3 DLSS.
    pub fn from_c_int(mode: i32) -> UpscaleMode {
        match mode {
            1 => UpscaleMode::Bilinear,
            2 => UpscaleMode::Fsr,
            3 => UpscaleMode::Dlss,
            _ => UpscaleMode::Off,
        }
    }
}

/// Render-scale presets (FSR factor conventions).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum UpscaleQuality {
    Native,
    UltraQuality,
    Quality,
    Balanced,
    Performance,
}

impl UpscaleQuality {
    /// Fraction of display resolution to render at.
    pub fn render_scale(&self) -> f32 {
        match self {
            UpscaleQuality::Native => 1.0,
            UpscaleQuality::UltraQuality => 0.5,
            UpscaleQuality::Quality => 0.67,
            UpscaleQuality::Balanced => 0.77,
            UpscaleQuality::Performance => 0.83,
        }
    }
}

fn src_pixel(src: &Framebuffer, x: i32, y: i32) -> Color {
    let cx = x.clamp(0, src.width.saturating_sub(1) as i32) as u32;
    let cy = y.clamp(0, src.height.saturating_sub(1) as i32) as u32;
    src.get_pixel(cx, cy).unwrap_or(Color::TRANSPARENT)
}

fn bilinear_sample(src: &Framebuffer, u: f32, v: f32) -> Color {
    let x = (u * src.width as f32 - 0.5).clamp(0.0, (src.width.max(1) - 1) as f32);
    let y = (v * src.height as f32 - 0.5).clamp(0.0, (src.height.max(1) - 1) as f32);
    let x0 = x.floor() as i32;
    let y0 = y.floor() as i32;
    let fx = x - x0 as f32;
    let fy = y - y0 as f32;
    let c00 = src_pixel(src, x0, y0);
    let c10 = src_pixel(src, x0 + 1, y0);
    let c01 = src_pixel(src, x0, y0 + 1);
    let c11 = src_pixel(src, x0 + 1, y0 + 1);
    let top = c00.lerp(c10, fx);
    let bottom = c01.lerp(c11, fx);
    top.lerp(bottom, fy)
}

fn luminance(c: Color) -> f32 {
    c.r * 0.2126 + c.g * 0.7152 + c.b * 0.0722
}

/// FSR1-style edge-adaptive sample: bilinear base, plus sharpening from
/// the local detail (bilinear − 3×3 mean) scaled by local edge contrast,
/// clamped to the neighborhood range so no ringing/halo overshoot.
fn fsr_sample(src: &Framebuffer, u: f32, v: f32) -> Color {
    let base = bilinear_sample(src, u, v);
    let cx = (u * src.width as f32).floor() as i32;
    let cy = (v * src.height as f32).floor() as i32;
    let (mut lo, mut hi) = (1.0f32, 0.0f32);
    let (mut mn, mut mx) = (Color::WHITE, Color::TRANSPARENT);
    let mut sum = Color::TRANSPARENT;
    let mut count = 0.0f32;
    for dy in -1..=1 {
        for dx in -1..=1 {
            let c = src_pixel(src, cx + dx, cy + dy);
            let l = luminance(c);
            lo = lo.min(l);
            hi = hi.max(l);
            mn = Color::new(mn.r.min(c.r), mn.g.min(c.g), mn.b.min(c.b), 1.0);
            mx = Color::new(mx.r.max(c.r), mx.g.max(c.g), mx.b.max(c.b), 1.0);
            sum = sum + c;
            count += 1.0;
        }
    }
    let mean = sum * (1.0 / count.max(1.0));
    let contrast = (hi - lo).clamp(0.0, 1.0);
    let gain = (contrast * 2.5).clamp(0.0, 1.0) * 0.8;
    let sharpened = base + (base - mean) * gain;
    Color::new(
        sharpened.r.clamp(mn.r - 0.02, mx.r + 0.02).clamp(0.0, 1.0),
        sharpened.g.clamp(mn.g - 0.02, mx.g + 0.02).clamp(0.0, 1.0),
        sharpened.b.clamp(mn.b - 0.02, mx.b + 0.02).clamp(0.0, 1.0),
        base.a,
    )
}

/// Upsamples `src` into `dst` (any size, typically larger) using `mode`
/// resolved against this build's [`capabilities`]. `Off` stretches with
/// nearest-neighbour (useful for pixel-art pipelines).
pub fn upscale_into(src: &Framebuffer, dst: &mut Framebuffer, mode: UpscaleMode) {
    let mode = mode.effective(&capabilities());
    if src.width == 0 || src.height == 0 || dst.width == 0 || dst.height == 0 {
        return;
    }
    for y in 0..dst.height {
        let v = (y as f32 + 0.5) / dst.height as f32;
        for x in 0..dst.width {
            let u = (x as f32 + 0.5) / dst.width as f32;
            let c = match mode {
                UpscaleMode::Off => src_pixel(
                    src,
                    (u * src.width as f32) as i32,
                    (v * src.height as f32) as i32,
                ),
                UpscaleMode::Bilinear | UpscaleMode::Dlss => bilinear_sample(src, u, v),
                UpscaleMode::Fsr => fsr_sample(src, u, v),
            };
            dst.set_pixel_raw(x, y, c);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn step_image() -> Framebuffer {
        // 4x1: black black white white — one hard vertical edge.
        let mut fb = Framebuffer::new(4, 1);
        fb.set_pixel_raw(0, 0, Color::BLACK);
        fb.set_pixel_raw(1, 0, Color::BLACK);
        fb.set_pixel_raw(2, 0, Color::WHITE);
        fb.set_pixel_raw(3, 0, Color::WHITE);
        fb
    }

    #[test]
    fn bilinear_blends_across_the_edge() {
        let src = step_image();
        let mut dst = Framebuffer::new(8, 2);
        upscale_into(&src, &mut dst, UpscaleMode::Bilinear);
        let left = dst.get_pixel(0, 0).unwrap();
        let right = dst.get_pixel(7, 0).unwrap();
        assert!(left.r < 0.05 && right.r > 0.95);
        // The middle pixels straddle the edge: mid-gray.
        let mid = dst.get_pixel(4, 0).unwrap();
        assert!(mid.r > 0.3 && mid.r < 0.9, "edge blends, got {}", mid.r);
    }

    #[test]
    fn fsr_sharpens_the_edge_vs_bilinear() {
        let src = step_image();
        let mut bil = Framebuffer::new(16, 2);
        let mut fsr = Framebuffer::new(16, 2);
        upscale_into(&src, &mut bil, UpscaleMode::Bilinear);
        upscale_into(&src, &mut fsr, UpscaleMode::Fsr);
        // Just right of the edge: FSR is closer to the white side than a
        // plain bilinear blend (edge-adaptive sharpening).
        let b = bil.get_pixel(9, 0).unwrap().r;
        let f = fsr.get_pixel(9, 0).unwrap().r;
        assert!(f > b, "fsr {f} should beat bilinear {b} at the edge");
        assert!(f <= 1.02, "no overshoot beyond local max: {f}");
        // Flat regions stay flat in both.
        assert!(fsr.get_pixel(0, 0).unwrap().r < 0.05);
        assert!(fsr.get_pixel(15, 0).unwrap().r > 0.95);
    }

    #[test]
    fn dlss_request_falls_back_to_fsr_here() {
        let caps = capabilities();
        assert!(caps.software_ray_tracing && caps.fsr1_software);
        assert!(!caps.dlss && !caps.hardware_ray_tracing && !caps.fsr2_gpu);
        assert_eq!(UpscaleMode::Dlss.effective(&caps), UpscaleMode::Fsr);
        assert_eq!(UpscaleMode::Fsr.effective(&caps), UpscaleMode::Fsr);
        assert_eq!(UpscaleMode::from_c_int(3), UpscaleMode::Dlss);
        assert_eq!(UpscaleMode::from_c_int(99), UpscaleMode::Off);
    }

    #[test]
    fn quality_scales_match_fsr_presets() {
        assert_eq!(UpscaleQuality::Native.render_scale(), 1.0);
        assert_eq!(UpscaleQuality::UltraQuality.render_scale(), 0.5);
        assert_eq!(UpscaleQuality::Quality.render_scale(), 0.67);
        assert_eq!(UpscaleQuality::Balanced.render_scale(), 0.77);
        assert_eq!(UpscaleQuality::Performance.render_scale(), 0.83);
    }

    #[test]
    fn upscale_preserves_corners_and_size() {
        let mut src = Framebuffer::new(2, 2);
        src.set_pixel_raw(0, 0, Color::RED);
        src.set_pixel_raw(1, 0, Color::GREEN);
        src.set_pixel_raw(0, 1, Color::BLUE);
        src.set_pixel_raw(1, 1, Color::WHITE);
        let mut dst = Framebuffer::new(6, 4);
        upscale_into(&src, &mut dst, UpscaleMode::Fsr);
        assert_eq!(dst.get_pixel(0, 0).unwrap().r, 1.0);
        assert!(dst.get_pixel(5, 3).unwrap().r > 0.9);
        assert!(dst.get_pixel(0, 3).unwrap().b > 0.9);
    }
}
