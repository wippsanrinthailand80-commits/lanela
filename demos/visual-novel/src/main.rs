//! lanela visual novel demo: a 2D Live2D-style scene — portrait
//! characters on a drawn background, driven by a dialogue script
//! (`assets/story.dlg`) with branches, choices and a backlog.
//!
//! Play it interactively (desktop display required):
//!   LANELA_WINDOWED=1 cargo run -p lanela-visual-novel-demo --features windowed
//! Space/click advances, 1-3 pick a choice, B toggles the backlog.
//!
//! Without a display it runs headless in autopilot (advancing and
//! picking choices on a timer) and exports PNG frames to
//! `out/visual-novel/`.

use lanela_app::export::{ascii_preview, export_png};
use lanela_app::runner::{Runner, RunnerConfig};
use lanela_core::app::{AppContext, Game};
use lanela_core::input::Key;
use lanela_dialog::{draw_dialog_ui, wrap_text, Dialog, DialogAction, DialogState};
use lanela_math::{Color, Rect};
use lanela_render::framebuffer::Framebuffer;
use lanela_render::raster;
use lanela_ui::canvas::UiCanvas;

const WIDTH: u32 = 480;
const HEIGHT: u32 = 360;
const BOX_RECT_Y: f32 = HEIGHT as f32 - 118.0;

/// Thai edition by default (English version: `assets/story.dlg`).
const SCRIPT: &str = include_str!("../assets/story_th.dlg");

struct VisualNovel {
    dialog: Dialog,
    backlog_open: bool,
    auto: bool,
}

impl VisualNovel {
    fn new(auto: bool) -> Self {
        Self {
            dialog: Dialog::new(SCRIPT).expect("story.dlg must parse"),
            backlog_open: false,
            auto,
        }
    }

    fn restart(&mut self) {
        self.dialog = Dialog::new(SCRIPT).expect("story.dlg must parse");
        self.backlog_open = false;
    }

    fn draw_character(&self, fb: &mut Framebuffer, name: &str, cx: i32, speaking: bool) {
        let hair = self.dialog.speaker_color(name);
        let dim = if speaking { 1.0 } else { 0.55 };
        let tint = |c: Color| c.scale_rgb(dim);
        let skin = tint(Color::rgb(1.0, 0.87, 0.72));
        let [hr, hg, hb, _] = hair.to_rgba8();
        let hair_c = tint(Color::rgba8(hr, hg, hb, 255));

        // Body (coat) then head: hair mass behind/above the face. The
        // figure is sized so the dialog box (top at HEIGHT-118) only
        // covers its lower coat, like a stage portrait.
        let body_y = 158;
        raster::fill_rect(fb, (cx - 27).max(0) as u32, body_y, 54, 96, tint(Color::rgb(0.30, 0.32, 0.42)));
        raster::fill_rect(fb, (cx - 27).max(0) as u32, body_y, 54, 14, hair_c);
        raster::fill_circle(fb, cx, 108, 30, hair_c);
        raster::fill_circle(fb, cx, 118, 24, skin);
        // Eyes and mouth (blink-soft dark features).
        raster::fill_rect(fb, (cx - 13).max(0) as u32, 116, 5, 7, tint(Color::rgb(0.12, 0.10, 0.14)));
        raster::fill_rect(fb, (cx + 8).max(0) as u32, 116, 5, 7, tint(Color::rgb(0.12, 0.10, 0.14)));
        raster::fill_rect(fb, (cx - 4).max(0) as u32, 130, 8, 2, tint(Color::rgb(0.45, 0.25, 0.22)));
        // Blush.
        raster::fill_circle(fb, cx - 16, 126, 4, tint(Color::rgba8(246, 150, 150, 255)));
        raster::fill_circle(fb, cx + 16, 126, 4, tint(Color::rgba8(246, 150, 150, 255)));
    }
}

impl Game for VisualNovel {
    fn update(&mut self, ctx: &mut AppContext, dt: f32) {
        self.dialog.update(dt);
        if ctx.input.key_down(Key::B) {
            self.backlog_open = !self.backlog_open;
        }
        match self.dialog.state() {
            DialogState::Line => {
                if ctx.input.key_down(Key::Space) || ctx.input.key_down(Key::Enter) {
                    self.dialog.advance();
                }
            }
            DialogState::Choice => {
                for (i, key) in [Key::One, Key::Two, Key::Three].iter().enumerate() {
                    if ctx.input.key_down(*key) {
                        self.dialog.choose(i);
                    }
                }
            }
            DialogState::Finished => {
                if ctx.input.key_down(Key::Space) || ctx.input.key_down(Key::Enter) {
                    self.restart();
                }
            }
        }
        let _ = self.auto;
    }

    fn render(&mut self, _ctx: &mut AppContext, fb: &mut Framebuffer) {
        // Cafe background: warm gradient wall, window glow, floor, lamps.
        for row in 0..fb.height {
            let t = row as f32 / fb.height as f32;
            let c = Color::rgb(0.16 + 0.10 * t, 0.12 + 0.06 * t, 0.10 + 0.02 * t);
            raster::hline(fb, 0, fb.width - 1, row, c);
        }
        raster::fill_rect(fb, 30, 36, 90, 110, Color::rgba8(250, 220, 160, 255));
        raster::fill_rect(fb, 36, 42, 78, 98, Color::rgba8(255, 190, 110, 255));
        raster::fill_rect(fb, 360, 36, 90, 110, Color::rgba8(250, 220, 160, 255));
        raster::fill_rect(fb, 366, 42, 78, 98, Color::rgba8(255, 190, 110, 255));
        raster::fill_rect(fb, 0, HEIGHT - 70, WIDTH, 70, Color::rgb(0.20, 0.14, 0.10));

        // Hanging lamps.
        for lx in [110i32, 240, 370] {
            raster::vline(fb, lx as u32, 0, 34, Color::rgb(0.35, 0.30, 0.25));
            raster::fill_circle(fb, lx, 44, 10, Color::rgba8(255, 205, 120, 255));
        }

        // Characters on stage; the speaker is full-bright, others dimmed.
        let stage: Vec<String> = self.dialog.stage().to_vec();
        let credits = stage.len();
        for (i, name) in stage.iter().enumerate() {
            let cx = match credits {
                0 => 240,
                1 => 240,
                2 => [150, 330][i.min(1)],
                _ => 120 + i as i32 * 120,
            };
            let speaking = self.dialog.state() == DialogState::Line && self.dialog.speaker() == name;
            self.draw_character(fb, name, cx, speaking);
        }
    }

    fn ui(&mut self, ui: &mut UiCanvas, _ctx: &mut AppContext) {
        if self.backlog_open {
            let rect = Rect::from_x_y_w_h(16.0, 16.0, WIDTH as f32 - 32.0, HEIGHT as f32 - 32.0);
            ui.panel(200, rect);
            ui.label(201, Rect::from_pos_size(rect.min + lanela_math::Vec2::splat(10.0), lanela_math::Vec2::new(rect.width() - 20.0, 12.0)), "BACKLOG (B TO CLOSE)");
            let mut y = rect.min.y + 30.0;
            let entries = self.dialog.backlog();
            for (speaker, text) in entries.iter().rev().take(6).rev() {
                let full = if speaker.is_empty() {
                    text.clone()
                } else {
                    format!("{speaker}: {text}")
                };
                for line in wrap_text(&full.to_uppercase(), ((rect.width() - 20.0) / 8.0) as usize).iter().take(2) {
                    let r = Rect::from_pos_size(
                        lanela_math::Vec2::new(rect.min.x + 10.0, y),
                        lanela_math::Vec2::new(rect.width() - 20.0, 12.0),
                    );
                    ui.label(210 + (y as u64), r, line);
                    y += 12.0;
                }
                y += 4.0;
                if y > rect.max.y - 14.0 {
                    break;
                }
            }
            return;
        }

        let rect = Rect::from_x_y_w_h(16.0, BOX_RECT_Y, WIDTH as f32 - 32.0, 102.0);
        match draw_dialog_ui(&mut self.dialog, ui, rect, 100) {
            DialogAction::Advance => self.dialog.advance(),
            DialogAction::Choice(i) => {
                self.dialog.choose(i);
            }
            DialogAction::None => {}
        }
    }
}

fn config() -> RunnerConfig {
    RunnerConfig {
        width: WIDTH,
        height: HEIGHT,
        title: "lanela visual novel".into(),
        fixed_dt: 1.0 / 60.0,
        ..Default::default()
    }
}

#[cfg(feature = "windowed")]
fn run_windowed() -> Result<(), String> {
    use lanela_app::window::windowed::WindowedApp;
    WindowedApp::new(VisualNovel::new(false), config()).run()
}

fn main() {
    #[cfg(feature = "windowed")]
    if std::env::var_os("LANELA_WINDOWED").is_some() {
        if let Err(e) = run_windowed() {
            eprintln!("[visual-novel] windowed run failed: {e}");
            std::process::exit(1);
        }
        return;
    }

    // Headless autopilot: advance on a timer (typewriter at 45 cps needs
    // ~1-2 s per line), alternating choices so both branches get shown.
    let out_dir = std::path::PathBuf::from("out/visual-novel");
    if let Err(e) = std::fs::create_dir_all(&out_dir) {
        eprintln!("[visual-novel] ERROR: failed to create {}: {e}", out_dir.display());
        std::process::exit(1);
    }
    let mut runner = Runner::new(VisualNovel::new(true), config());
    let dt = 1.0 / 60.0;
    let mut tick = 0u32;
    let mut completions = 0u32;
    let mut max_backlog = 0usize;
    // 3600 frames = exactly 40 autopilot ticks; +45 leaves the final
    // frame mid-line (typewriter partially revealed) instead of blank.
    for frame in 0..3645u32 {
        tick += 1;
        if tick >= 90 {
            tick = 0;
            let game = runner.game_mut();
            match game.dialog.state() {
                // Complete the typewriter first so exported frames at this
                // boundary show the full line, then turn the page next tick.
                DialogState::Line => {
                    if game.dialog.line_complete() {
                        game.dialog.advance();
                    } else {
                        game.dialog.skip_typewriter();
                    }
                }
                DialogState::Choice => {
                    let n = game.dialog.choices().len();
                    if n > 0 {
                        let pick = (frame / 90 % n as u32) as usize;
                        game.dialog.choose(pick);
                    }
                }
                DialogState::Finished => {
                    completions += 1;
                    game.restart();
                }
            }
            max_backlog = max_backlog.max(runner.game().dialog.backlog().len());
        }
        runner.run_frame(dt);
        if frame % 30 == 0 {
            let frame_path = out_dir.join(format!("frame_{frame:06}.png"));
            if let Err(e) = export_png(runner.fb(), &frame_path) {
                eprintln!("[visual-novel] ERROR: failed to write {}: {e}", frame_path.display());
                std::process::exit(1);
            }
        }
    }
    let final_path = out_dir.join("final.png");
    if let Err(e) = export_png(runner.fb(), &final_path) {
        eprintln!("[visual-novel] ERROR: failed to write {}: {e}", final_path.display());
        std::process::exit(1);
    }
    let game = runner.game();
    println!(
        "[visual-novel] completions={completions} max_lines={max_backlog} stage={:?} state={:?}",
        game.dialog.stage(),
        game.dialog.state()
    );
    println!("{}", ascii_preview(runner.fb(), 80, 30));
    println!("[visual-novel] wrote {} (LANELA_WINDOWED=1 + --features windowed to play)", out_dir.display());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn story_loads_and_stages_mika() {
        let vn = VisualNovel::new(false);
        assert_eq!(vn.dialog.stage(), ["Mika"]);
        assert_eq!(vn.dialog.state(), DialogState::Line);
    }
}
