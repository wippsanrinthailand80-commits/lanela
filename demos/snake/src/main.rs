//! lanela Snake: the classic grid game, playable with arrow keys / WASD.
//!
//! Run it interactively (desktop display required):
//!   LANELA_WINDOWED=1 cargo run -p lanela-snake-demo --features windowed
//!
//! Without a display it runs headless in autopilot (the main loop steers
//! the snake toward the food through the same input path a player uses)
//! and exports PNG frames to `out/snake/`.

use lanela_app::export::{ascii_preview, export_png};
use lanela_app::runner::{Runner, RunnerConfig};
use lanela_audio::{AudioBuffer, Sfx};
use lanela_core::app::{AppContext, Game};
use lanela_core::input::{Input, Key, KeyEvent, KeyKind};
use lanela_math::{Color, Rect, Vec2};
use lanela_render::framebuffer::Framebuffer;
use lanela_render::raster;
use lanela_ui::canvas::UiCanvas;

const COLS: i32 = 24;
const ROWS: i32 = 18;
const CELL: u32 = 20;
/// Framebuffer size: the grid fills the whole frame; the HUD is UI overlay.
const WIDTH: u32 = COLS as u32 * CELL;
const HEIGHT: u32 = ROWS as u32 * CELL;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum State {
    Playing,
    Paused,
    GameOver,
}

struct Snake {
    state: State,
    body: Vec<(i32, i32)>, // head first
    dir: (i32, i32),
    next_dir: (i32, i32),
    food: (i32, i32),
    score: u32,
    best: u32,
    step_timer: f32,
    rng: u32,
    /// Headless autopilot: Space-like auto behaviors (restart) stay manual,
    /// but P/Esc handling is identical; autopilot only injects steering.
    auto: bool,
    /// Pre-rendered eat blip, played through the buffer-voice path.
    eat_buffer: AudioBuffer,
    /// Last analog-stick deflection from the UI (touch/mouse steering).
    stick: Vec2,
}

impl Snake {
    fn new(auto: bool) -> Self {
        let mut s = Self {
            state: State::Playing,
            body: vec![(12, 9), (11, 9), (10, 9)],
            dir: (1, 0),
            next_dir: (1, 0),
            food: (18, 9),
            score: 0,
            best: 0,
            step_timer: 0.0,
            rng: 0x2545_F491,
            auto,
            eat_buffer: AudioBuffer::from_sfx(
                &Sfx::tone(660.0, 0.08).with_volume(0.25).with_slide(990.0),
                44_100,
            ),
            stick: Vec2::ZERO,
        };
        s.spawn_food();
        s
    }

    fn reset(&mut self) {
        *self = Self::new(self.auto);
        self.best = 0;
    }

    fn step_interval(&self) -> f32 {
        (0.14 - self.score as f32 * 0.002).max(0.06)
    }

    fn next_rand(&mut self) -> u32 {
        self.rng = self.rng.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        self.rng
    }

    fn spawn_food(&mut self) {
        loop {
            let x = (self.next_rand() % COLS as u32) as i32;
            let y = (self.next_rand() % ROWS as u32) as i32;
            if !self.body.contains(&(x, y)) {
                self.food = (x, y);
                return;
            }
        }
    }

    /// One grid step. Returns true when food was eaten.
    fn step(&mut self) -> bool {
        // Never reverse directly into the neck.
        if self.next_dir != (-self.dir.0, -self.dir.1) {
            self.dir = self.next_dir;
        }
        let head = (self.body[0].0 + self.dir.0, self.body[0].1 + self.dir.1);
        let hits_wall = !(0..COLS).contains(&head.0) || !(0..ROWS).contains(&head.1);
        let hits_self = self.body.contains(&head);
        if hits_wall || hits_self {
            self.state = State::GameOver;
            self.best = self.best.max(self.score);
            return false;
        }
        self.body.insert(0, head);
        if head == self.food {
            self.score += 1;
            self.spawn_food();
            true
        } else {
            self.body.pop();
            false
        }
    }

    /// Greedy steering used by the headless autopilot: head for the food,
    /// avoid walls, the snake's own body and reversing. Returns the key to
    /// press, if a turn is needed.
    fn autopilot_key(&self) -> Option<Key> {
        if self.state != State::Playing {
            return None;
        }
        let head = self.body[0];
        let candidates = [
            ((1, 0), Key::Right),
            ((-1, 0), Key::Left),
            ((0, 1), Key::Down),
            ((0, -1), Key::Up),
        ];
        let mut best: Option<(i32, Key)> = None;
        for (d, key) in candidates {
            if d == (-self.dir.0, -self.dir.1) {
                continue;
            }
            let cell = (head.0 + d.0, head.1 + d.1);
            if !(0..COLS).contains(&cell.0) || !(0..ROWS).contains(&cell.1) {
                continue;
            }
            // Body cells vacate when the tail moves (unless eating), so only
            // treat the head-adjacent body strictly; distance decides.
            if self.body[..self.body.len().saturating_sub(1)].contains(&cell) {
                continue;
            }
            let dist = (cell.0 - self.food.0).abs() + (cell.1 - self.food.1).abs();
            if best.map(|(bd, _)| dist < bd).unwrap_or(true) {
                best = Some((dist, key));
            }
        }
        best.map(|(_, k)| k)
    }

    fn handle_input(&mut self, input: &Input) {
        match self.state {
            State::Playing | State::Paused => {
                if input.key_down(Key::P) {
                    self.state = if self.state == State::Playing {
                        State::Paused
                    } else {
                        State::Playing
                    };
                }
            }
            State::GameOver => {
                if input.key_down(Key::Space) || input.key_down(Key::Enter) {
                    self.reset();
                    return;
                }
            }
        }
        if self.state != State::Playing {
            return;
        }
        let turn = |d: (i32, i32), s: &mut Snake| {
            if d != (-s.dir.0, -s.dir.1) {
                s.next_dir = d;
            }
        };
        if input.key_down(Key::Left) || input.key_down(Key::A) {
            turn((-1, 0), self);
        }
        if input.key_down(Key::Right) || input.key_down(Key::D) {
            turn((1, 0), self);
        }
        if input.key_down(Key::Up) || input.key_down(Key::W) {
            turn((0, -1), self);
        }
        if input.key_down(Key::Down) || input.key_down(Key::S) {
            turn((0, 1), self);
        }
    }
}

impl Game for Snake {
    fn update(&mut self, ctx: &mut AppContext, dt: f32) {
        let input = ctx.input.clone();
        self.handle_input(&input);
        if self.state != State::Playing {
            return;
        }
        self.step_timer += dt;
        while self.step_timer >= self.step_interval() {
            self.step_timer -= self.step_interval();
            let was_playing = self.state == State::Playing;
            if self.step() {
                ctx.audio.play_buffer(&self.eat_buffer, 1.0, false);
            }
            if was_playing && self.state == State::GameOver {
                ctx.audio.play(Sfx::tone(220.0, 0.35).with_volume(0.3).with_slide(55.0));
            }
            if self.state != State::Playing {
                break;
            }
        }
    }

    fn render(&mut self, _ctx: &mut AppContext, fb: &mut Framebuffer) {
        fb.clear(Color::rgb(0.05, 0.08, 0.06));
        // Checkerboard playfield.
        for gy in 0..ROWS {
            for gx in 0..COLS {
                if (gx + gy) % 2 == 0 {
                    raster::fill_rect(
                        fb,
                        (gx as u32) * CELL,
                        (gy as u32) * CELL,
                        CELL,
                        CELL,
                        Color::rgb(0.10, 0.16, 0.11),
                    );
                }
            }
        }
        // Food: apple with a leaf.
        let (fx, fy) = (self.food.0 as u32 * CELL, self.food.1 as u32 * CELL);
        raster::fill_circle(fb, (fx + CELL / 2) as i32, (fy + CELL / 2 + 1) as i32, 7, Color::RED);
        raster::fill_rect(fb, fx + 11, fy + 1, 6, 3, Color::GREEN);

        // Snake: tail first so the head draws on top.
        for (i, &(gx, gy)) in self.body.iter().enumerate().rev() {
            let x = gx as u32 * CELL;
            let y = gy as u32 * CELL;
            let inset = if i == 0 { 1 } else { 2 };
            let base = if i == 0 {
                Color::rgb(0.35, 0.95, 0.45)
            } else {
                Color::rgb(0.18, 0.75, 0.30)
            };
            raster::fill_rect(fb, x + inset, y + inset, CELL - 2 * inset, CELL - 2 * inset, base);
            if i == 0 {
                // Eyes look along the heading.
                let ex = x + 4 + ((self.dir.0 + 1) * 3) as u32;
                let ey = y + 4 + ((self.dir.1 + 1) * 3) as u32;
                raster::fill_rect(fb, ex, ey, 4, 4, Color::BLACK);
                raster::fill_rect(fb, ex + 7 - ((self.dir.0 + 1) * 3) as u32, ey, 4, 4, Color::BLACK);
            }
        }

        if self.state == State::Paused {
            raster::fill_rect(fb, 0, HEIGHT / 2 - 16, WIDTH, 32, Color::rgba8(0, 0, 0, 160));
        }
        if self.state == State::GameOver {
            raster::fill_rect(fb, 0, HEIGHT / 2 - 40, WIDTH, 80, Color::rgba8(0, 0, 0, 190));
        }
    }

    fn ui(&mut self, ui: &mut UiCanvas, _ctx: &mut AppContext) {
        ui.panel(1, Rect::from_x_y_w_h(8.0, 8.0, 210.0, 58.0));
        ui.label(2, Rect::from_x_y_w_h(16.0, 13.0, 190.0, 16.0), "SNAKE");
        ui.label(
            3,
            Rect::from_x_y_w_h(16.0, 31.0, 190.0, 16.0),
            &format!("SCORE {}  BEST {}", self.score, self.best.max(self.score)),
        );
        let status = match self.state {
            State::Playing => "ARROWS/WASD  P=PAUSE",
            State::Paused => "PAUSED - P TO RESUME",
            State::GameOver => "GAME OVER - SPACE TO RESTART",
        };
        ui.label(4, Rect::from_x_y_w_h(16.0, 48.0, 200.0, 16.0), status);

        // Virtual analog stick (touch/mouse): deflecting past half-way
        // steers along the dominant axis, like a thumbstick in 2D games.
        let stick_rect = Rect::from_x_y_w_h(WIDTH as f32 - 92.0, HEIGHT as f32 - 92.0, 80.0, 80.0);
        let v = ui.analog_stick(20, stick_rect, self.stick);
        self.stick = v;
        if self.state == State::Playing && v.length() > 0.5 {
            let dir = if v.x.abs() >= v.y.abs() {
                (v.x.signum() as i32, 0)
            } else {
                (0, v.y.signum() as i32)
            };
            if dir != (-self.dir.0, -self.dir.1) {
                self.next_dir = dir;
            }
        }
        if self.state == State::GameOver
            && ui.button(10, Rect::from_x_y_w_h(WIDTH as f32 / 2.0 - 50.0, HEIGHT as f32 / 2.0 + 8.0, 100.0, 24.0), "RESTART")
        {
            self.reset();
        }
    }
}

fn config() -> RunnerConfig {
    RunnerConfig {
        width: WIDTH,
        height: HEIGHT,
        title: "lanela snake".into(),
        fixed_dt: 1.0 / 60.0,
        ..Default::default()
    }
}

#[cfg(feature = "windowed")]
fn run_windowed() -> Result<(), String> {
    use lanela_app::window::windowed::WindowedApp;
    WindowedApp::new(Snake::new(false), config()).run()
}

fn main() {
    #[cfg(feature = "windowed")]
    if std::env::var_os("LANELA_WINDOWED").is_some() {
        if let Err(e) = run_windowed() {
            eprintln!("[snake] windowed run failed: {e}");
            std::process::exit(1);
        }
        return;
    }

    // Headless autopilot: steer through the real input path, exactly as a
    // player pressing arrow keys would.
    let out_dir = std::path::PathBuf::from("out/snake");
    if let Err(e) = std::fs::create_dir_all(&out_dir) {
        eprintln!("[snake] ERROR: failed to create {}: {e}", out_dir.display());
        std::process::exit(1);
    }
    let mut runner = Runner::new(Snake::new(true), config());
    let dt = 1.0 / 60.0;
    for frame in 0..3600u32 {
        if let Some(key) = runner.game().autopilot_key() {
            runner.input_mut().key_event(KeyEvent {
                kind: KeyKind::Down,
                key,
                character: key.character(),
            });
        }
        runner.run_frame(dt);
        if frame % 30 == 0 {
            let frame_path = out_dir.join(format!("frame_{frame:06}.png"));
            if let Err(e) = export_png(runner.fb(), &frame_path) {
                eprintln!("[snake] ERROR: failed to write {}: {e}", frame_path.display());
                std::process::exit(1);
            }
        }
        if runner.game().state == State::GameOver && frame > 60 {
            // One restart so the exported sequence shows a fresh run too.
            runner.game_mut().reset();
        }
    }
    let final_path = out_dir.join("final.png");
    if let Err(e) = export_png(runner.fb(), &final_path) {
        eprintln!("[snake] ERROR: failed to write {}: {e}", final_path.display());
        std::process::exit(1);
    }
    let game = runner.game();
    println!("[snake] final score {} best {} length {}", game.score, game.best.max(game.score), game.body.len());
    println!("{}", ascii_preview(runner.fb(), 80, 30));
    println!("[snake] wrote {} (LANELA_WINDOWED=1 + --features windowed to play)", out_dir.display());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grows_when_eating() {
        let mut s = Snake::new(false);
        s.food = (13, 9); // directly ahead of the head at (12,9) moving +x
        let before = s.body.len();
        assert!(s.step());
        assert_eq!(s.body.len(), before + 1);
        assert_eq!(s.score, 1);
        assert!(!s.body.contains(&s.food));
    }

    #[test]
    fn wall_collision_ends_game() {
        let mut s = Snake::new(false);
        s.body = vec![(23, 9), (22, 9)];
        s.dir = (1, 0);
        s.next_dir = (1, 0);
        s.step();
        assert_eq!(s.state, State::GameOver);
    }

    #[test]
    fn cannot_reverse_into_neck() {
        let mut s = Snake::new(false);
        s.next_dir = (-1, 0);
        s.step();
        assert_eq!(s.dir, (1, 0)); // reversal ignored
        assert_eq!(s.body[0], (13, 9));
    }

    #[test]
    fn autopilot_avoids_wall() {
        let mut s = Snake::new(false);
        s.body = vec![(23, 9), (22, 9), (21, 9)];
        s.dir = (1, 0);
        s.next_dir = (1, 0);
        s.food = (0, 9);
        let key = s.autopilot_key().expect("must turn away from the wall");
        assert_ne!(key, Key::Right);
    }
}
