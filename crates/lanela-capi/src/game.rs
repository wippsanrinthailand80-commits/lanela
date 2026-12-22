//! C ABI bindings for driving a game loop from C/C++.

use lanela_app::runner::{Runner, RunnerConfig};
use lanela_audio::{Sfx, Waveform};
use lanela_core::app::{AppContext, Game};
use lanela_math::Vec2;
use lanela_render::framebuffer::Framebuffer;
use std::ffi::{c_char, c_int, c_void, CStr};
use std::path::Path;

/// Callbacks for a game driven by the lanela runner.
///
/// Every callback receives the `user_data` pointer from this struct.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanelaGameCallbacks {
    /// Called once at startup.
    pub init: Option<extern "C" fn(user_data: *mut c_void)>,
    /// Called every fixed step with `(user_data, dt, elapsed_time)`.
    pub update: Option<extern "C" fn(user_data: *mut c_void, dt: f32, time: f32)>,
    /// Called every frame with `(user_data, framebuffer, dt)`. The framebuffer
    /// pointer is only valid for the duration of the call.
    pub render: Option<extern "C" fn(user_data: *mut c_void, fb: *mut c_void, dt: f32)>,
    /// Called when the framebuffer is resized.
    pub resize: Option<extern "C" fn(user_data: *mut c_void, width: u32, height: u32)>,
    /// Opaque pointer passed back to every callback.
    pub user_data: *mut c_void,
}

impl Default for LanelaGameCallbacks {
    fn default() -> Self {
        Self {
            init: None,
            update: None,
            render: None,
            resize: None,
            user_data: std::ptr::null_mut(),
        }
    }
}

/// Configuration for a C/C++ game.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanelaGameConfig {
    pub width: u32,
    pub height: u32,
    /// Window title (NUL-terminated, may be null for the default).
    pub title: *const c_char,
    /// Fixed update step in seconds (<= 0 uses 1/60).
    pub fixed_dt: f32,
}

impl Default for LanelaGameConfig {
    fn default() -> Self {
        Self {
            width: 640,
            height: 480,
            title: std::ptr::null(),
            fixed_dt: 1.0 / 60.0,
        }
    }
}

struct CApiGame {
    callbacks: LanelaGameCallbacks,
}

impl Game for CApiGame {
    fn init(&mut self, _ctx: &mut AppContext) {
        if let Some(f) = self.callbacks.init {
            f(self.callbacks.user_data);
        }
    }

    fn update(&mut self, ctx: &mut AppContext, dt: f32) {
        if let Some(f) = self.callbacks.update {
            f(self.callbacks.user_data, dt, ctx.time);
        }
    }

    fn render(&mut self, ctx: &mut AppContext, fb: &mut Framebuffer) {
        if let Some(f) = self.callbacks.render {
            f(
                self.callbacks.user_data,
                fb as *mut Framebuffer as *mut c_void,
                ctx.delta,
            );
        }
    }

    fn resize(&mut self, _ctx: &mut AppContext, size: Vec2) {
        if let Some(f) = self.callbacks.resize {
            f(self.callbacks.user_data, size.x as u32, size.y as u32);
        }
    }
}

type GameRunner = Runner<CApiGame>;

#[inline]
fn as_runner<'a>(game: *mut c_void) -> Option<&'a mut GameRunner> {
    if game.is_null() {
        None
    } else {
        Some(unsafe { &mut *(game as *mut GameRunner) })
    }
}

/// Creates a game runner from a config and callbacks. Returns an opaque
/// handle, or null on failure. Free it with [`lanela_game_destroy`].
#[no_mangle]
pub extern "C" fn lanela_game_create(
    config: *const LanelaGameConfig,
    callbacks: *const LanelaGameCallbacks,
) -> *mut c_void {
    let cfg = if config.is_null() {
        LanelaGameConfig::default()
    } else {
        unsafe { *config }
    };
    let cbs = if callbacks.is_null() {
        LanelaGameCallbacks::default()
    } else {
        unsafe { *callbacks }
    };

    let title = if cfg.title.is_null() {
        "lanela".to_string()
    } else {
        unsafe { CStr::from_ptr(cfg.title) }.to_string_lossy().into_owned()
    };
    let fixed_dt = if cfg.fixed_dt > 0.0 { cfg.fixed_dt } else { 1.0 / 60.0 };

    let runner_config = RunnerConfig {
        width: cfg.width.max(1),
        height: cfg.height.max(1),
        title,
        fixed_dt,
        ..Default::default()
    };

    let runner = Box::new(Runner::new(CApiGame { callbacks: cbs }, runner_config));
    Box::into_raw(runner) as *mut c_void
}

/// Destroys a game created by [`lanela_game_create`].
#[no_mangle]
pub extern "C" fn lanela_game_destroy(game: *mut c_void) {
    if !game.is_null() {
        unsafe { drop(Box::from_raw(game as *mut GameRunner)) };
    }
}

/// Runs the game loop: `max_frames` frames, or until quit when `max_frames`
/// is 0. Each frame advances by `fixed_dt` seconds.
#[no_mangle]
pub extern "C" fn lanela_game_run(game: *mut c_void, max_frames: u64) {
    let Some(runner) = as_runner(game) else { return };
    let dt = runner.config().fixed_dt;
    if max_frames == 0 {
        while runner.is_running() {
            runner.run_frame(dt);
        }
    } else {
        for _ in 0..max_frames {
            if !runner.is_running() {
                break;
            }
            runner.run_frame(dt);
        }
    }
}

/// Asks the game loop to stop after the current frame.
#[no_mangle]
pub extern "C" fn lanela_game_quit(game: *mut c_void) {
    if let Some(runner) = as_runner(game) {
        runner.quit();
    }
}

/// Returns the runner's framebuffer (valid while the game handle is alive).
#[no_mangle]
pub extern "C" fn lanela_game_fb(game: *mut c_void) -> *mut c_void {
    match as_runner(game) {
        Some(runner) => runner.fb_mut() as *mut Framebuffer as *mut c_void,
        None => std::ptr::null_mut(),
    }
}

/// Returns the elapsed game time in seconds.
#[no_mangle]
pub extern "C" fn lanela_game_time(game: *mut c_void) -> f32 {
    as_runner(game).map(|r| r.ctx().time).unwrap_or(0.0)
}

/// Sets internal render scale + upscaler (FSR/DLSS-style): `mode`
/// 0 = off, 1 = bilinear, 2 = FSR, 3 = DLSS (falls back to FSR where
/// unavailable); `scale` in `(0, 1]` (1.0 = native). The game renders
/// into the smaller target; the runner upscales to the window size and
/// draws UI at display resolution.
#[no_mangle]
pub extern "C" fn lanela_game_set_upscale(game: *mut c_void, mode: c_int, scale: f32) {
    if let Some(runner) = as_runner(game) {
        runner.set_upscale(lanela_render::upscale::UpscaleMode::from_c_int(mode), scale);
    }
}

/// Schedules a synthesized tone on the game's audio mixer.
///
/// `waveform`: 0 sine, 1 square, 2 triangle, 3 saw, 4 noise.
/// Returns 1 on success, 0 on failure.
#[no_mangle]
pub extern "C" fn lanela_game_play_tone(
    game: *mut c_void,
    waveform: u32,
    frequency: f32,
    duration: f32,
    volume: f32,
) -> c_int {
    let Some(runner) = as_runner(game) else { return 0 };
    let sfx = Sfx::new(Waveform::from_index(waveform), frequency, duration).with_volume(volume);
    runner.ctx_mut().audio.play(sfx);
    1
}

/// Renders the next `frames` mixed audio samples into `out` and returns the
/// number of samples written. Call this from the render callback to capture
/// this frame's audio (the playhead is at the current frame time there).
#[no_mangle]
pub extern "C" fn lanela_game_render_audio(game: *mut c_void, out: *mut f32, frames: u32) -> u32 {
    if out.is_null() || frames == 0 {
        return 0;
    }
    let Some(runner) = as_runner(game) else { return 0 };
    let pcm = runner.ctx().audio.render(frames as usize);
    unsafe {
        std::ptr::copy_nonoverlapping(pcm.as_ptr(), out, pcm.len());
    }
    pcm.len() as u32
}

/// Renders all remaining scheduled voices and writes them to a WAV file.
/// Returns 1 on success, 0 on failure.
#[no_mangle]
pub extern "C" fn lanela_game_export_wav(game: *mut c_void, path: *const c_char) -> c_int {
    if path.is_null() {
        return 0;
    }
    let Some(runner) = as_runner(game) else { return 0 };
    let Ok(path_str) = unsafe { CStr::from_ptr(path) }.to_str() else { return 0 };
    match runner.ctx().audio.export_wav(Path::new(path_str)) {
        Ok(()) => 1,
        Err(_) => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU32, Ordering};

    static UPDATES: AtomicU32 = AtomicU32::new(0);
    static RENDERS: AtomicU32 = AtomicU32::new(0);

    extern "C" fn on_update(_user: *mut c_void, _dt: f32, _time: f32) {
        UPDATES.fetch_add(1, Ordering::SeqCst);
    }

    extern "C" fn on_render(_user: *mut c_void, fb: *mut c_void, _dt: f32) {
        RENDERS.fetch_add(1, Ordering::SeqCst);
        assert!(!fb.is_null());
        let fb = unsafe { &mut *(fb as *mut Framebuffer) };
        assert_eq!((fb.width, fb.height), (64, 48));
    }

    #[test]
    fn c_game_loop_runs_callbacks() {
        UPDATES.store(0, Ordering::SeqCst);
        RENDERS.store(0, Ordering::SeqCst);

        let cfg = LanelaGameConfig {
            width: 64,
            height: 48,
            title: std::ptr::null(),
            fixed_dt: 1.0 / 60.0,
        };
        let cbs = LanelaGameCallbacks {
            init: None,
            update: Some(on_update),
            render: Some(on_render),
            resize: None,
            user_data: std::ptr::null_mut(),
        };
        let game = lanela_game_create(&cfg, &cbs);
        assert!(!game.is_null());

        lanela_game_run(game, 10);
        assert_eq!(UPDATES.load(Ordering::SeqCst), 10);
        assert_eq!(RENDERS.load(Ordering::SeqCst), 10);
        assert!(!lanela_game_fb(game).is_null());
        assert!(lanela_game_time(game) > 0.0);

        lanela_game_quit(game);
        lanela_game_run(game, 5);
        assert_eq!(UPDATES.load(Ordering::SeqCst), 10, "quit stops the loop");

        lanela_game_destroy(game);
    }

    static RENDER_W: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    static RENDER_H: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

    extern "C" fn on_render_any(_user: *mut c_void, fb: *mut c_void, _dt: f32) {
        let fb = unsafe { &*(fb as *mut Framebuffer) };
        RENDER_W.store(fb.width, Ordering::SeqCst);
        RENDER_H.store(fb.height, Ordering::SeqCst);
    }

    #[test]
    fn c_game_set_upscale_shrinks_render_target() {
        let cfg = LanelaGameConfig {
            width: 64,
            height: 48,
            title: std::ptr::null(),
            fixed_dt: 1.0 / 60.0,
        };
        let cbs = LanelaGameCallbacks { render: Some(on_render_any), ..Default::default() };
        let game = lanela_game_create(&cfg, &cbs);
        assert!(!game.is_null());

        // DLSS mode (3) at 0.5x: falls back to FSR internally, renders at 32x24.
        lanela_game_set_upscale(game, 3, 0.5);
        lanela_game_run(game, 2);
        assert_eq!(RENDER_W.load(Ordering::SeqCst), 32);
        assert_eq!(RENDER_H.load(Ordering::SeqCst), 24);

        // Back to native.
        lanela_game_set_upscale(game, 0, 1.0);
        lanela_game_run(game, 1);
        assert_eq!(RENDER_W.load(Ordering::SeqCst), 64);

        lanela_game_destroy(game);
    }

    #[test]
    fn c_game_audio_tone_and_render() {
        let game = lanela_game_create(std::ptr::null(), std::ptr::null());
        assert!(!game.is_null());
        assert_eq!(lanela_game_play_tone(game, 1, 440.0, 0.1, 0.5), 1);
        let mut buf = vec![0.0f32; 400];
        let written = lanela_game_render_audio(game, buf.as_mut_ptr(), buf.len() as u32);
        assert_eq!(written, 400);
        assert!(buf.iter().any(|s| s.abs() > 0.05));
        lanela_game_destroy(game);
    }
}
