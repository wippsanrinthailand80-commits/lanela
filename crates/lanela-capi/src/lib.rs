//! C ABI for lanela, consumable from C and C++.
//!
//! All exported functions are `extern "C"` and follow the `lanela_*` prefix.
//! See `include/lanela.h` for the C++ header.
//!
//! - Framebuffer primitives live in this module (`lanela_fb_*`)
//! - Game loop: [`game`] (`lanela_game_*`)
//! - Scene loading: [`scene`] (`lanela_scene_*`)
//! - Audio synthesis: [`audio`] (`lanela_audio_*`)

pub mod audio;
pub mod game;
pub mod scene;

use lanela_math::Color;
use lanela_render::framebuffer::Framebuffer;
use std::ffi::{c_char, c_int, c_void, CStr};

/// Engine version string.
static VERSION: &[u8] = b"lanela 0.1.0\0";

/// Returns the engine version string.
#[no_mangle]
pub extern "C" fn lanela_version() -> *const c_char {
    VERSION.as_ptr() as *const c_char
}

/// Creates a framebuffer and returns an opaque pointer.
#[no_mangle]
pub extern "C" fn lanela_fb_create(width: u32, height: u32) -> *mut c_void {
    let fb = Box::new(Framebuffer::new(width, height));
    Box::into_raw(fb) as *mut c_void
}

/// Destroys a framebuffer created by `lanela_fb_create`.
#[no_mangle]
pub extern "C" fn lanela_fb_destroy(fb: *mut c_void) {
    if !fb.is_null() {
        unsafe { drop(Box::from_raw(fb as *mut Framebuffer)) };
    }
}

#[inline]
fn as_fb<'a>(fb: *mut c_void) -> Option<&'a mut Framebuffer> {
    if fb.is_null() {
        None
    } else {
        Some(unsafe { &mut *(fb as *mut Framebuffer) })
    }
}

/// Returns the framebuffer width.
#[no_mangle]
pub extern "C" fn lanela_fb_width(fb: *mut c_void) -> u32 {
    as_fb(fb).map(|f| f.width).unwrap_or(0)
}

/// Returns the framebuffer height.
#[no_mangle]
pub extern "C" fn lanela_fb_height(fb: *mut c_void) -> u32 {
    as_fb(fb).map(|f| f.height).unwrap_or(0)
}

/// Clears the framebuffer to a color.
#[no_mangle]
pub extern "C" fn lanela_fb_clear(fb: *mut c_void, r: f32, g: f32, b: f32, a: f32) {
    if let Some(f) = as_fb(fb) {
        f.clear(Color::new(r, g, b, a));
    }
}

/// Sets a pixel with alpha blending.
#[no_mangle]
pub extern "C" fn lanela_fb_set_pixel(fb: *mut c_void, x: u32, y: u32, r: f32, g: f32, b: f32, a: f32) {
    if let Some(f) = as_fb(fb) {
        f.set_pixel(x, y, Color::new(r, g, b, a));
    }
}

/// Reads a pixel into `out` as four u8 components (RGBA).
#[no_mangle]
pub extern "C" fn lanela_fb_get_pixel(fb: *mut c_void, x: u32, y: u32, out: *mut u8) -> c_int {
    if out.is_null() {
        return 0;
    }
    let Some(f) = as_fb(fb) else { return 0 };
    let Some(c) = f.get_pixel(x, y) else { return 0 };
    let [r, g, b, a] = c.to_rgba8();
    unsafe {
        *out = r;
        *out.add(1) = g;
        *out.add(2) = b;
        *out.add(3) = a;
    }
    1
}

/// Fills a rectangle.
#[no_mangle]
pub extern "C" fn lanela_fb_rect(fb: *mut c_void, x: u32, y: u32, w: u32, h: u32, r: f32, g: f32, b: f32, a: f32) {
    if let Some(f) = as_fb(fb) {
        lanela_render::raster::fill_rect(f, x, y, w, h, Color::new(r, g, b, a));
    }
}

/// Draws a line between two points.
#[no_mangle]
pub extern "C" fn lanela_fb_line(fb: *mut c_void, x0: f32, y0: f32, x1: f32, y1: f32, r: f32, g: f32, b: f32, a: f32) {
    if let Some(f) = as_fb(fb) {
        lanela_render::raster::line(f, lanela_math::Vec2::new(x0, y0), lanela_math::Vec2::new(x1, y1), Color::new(r, g, b, a));
    }
}

/// Draws a filled circle.
#[no_mangle]
pub extern "C" fn lanela_fb_circle(fb: *mut c_void, cx: i32, cy: i32, radius: i32, r: f32, g: f32, b: f32, a: f32) {
    if let Some(f) = as_fb(fb) {
        lanela_render::raster::fill_circle(f, cx, cy, radius, Color::new(r, g, b, a));
    }
}

/// Exports the framebuffer to a PNG file. Returns 1 on success, 0 on failure.
#[no_mangle]
pub extern "C" fn lanela_fb_export_png(fb: *mut c_void, path: *const c_char) -> c_int {
    if path.is_null() {
        return 0;
    }
    let Some(f) = as_fb(fb) else { return 0 };
    let cstr = unsafe { CStr::from_ptr(path) };
    let Ok(path_str) = cstr.to_str() else { return 0 };
    match lanela_app::export::export_png(f, std::path::Path::new(path_str)) {
        Ok(()) => 1,
        Err(_) => 0,
    }
}

/// Prints an ASCII preview of the framebuffer to stdout.
#[no_mangle]
pub extern "C" fn lanela_fb_ascii(fb: *mut c_void, cols: u32, rows: u32) {
    if let Some(f) = as_fb(fb) {
        print!("{}", lanela_app::export::ascii_preview(f, cols, rows));
    }
}
