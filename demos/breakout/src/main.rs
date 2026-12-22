//! lanela Breakout: paddle, ball and a brick level loaded from a `.lnl`
//! scene file. Destroyed bricks are hidden through their runtime entities,
//! so the level is editable in `assets/level.lnl` like any other scene.
//!
//! Play it interactively (desktop display required):
//!   LANELA_WINDOWED=1 cargo run -p lanela-breakout-demo --features windowed
//! Mouse moves the paddle; Space launches / restarts; P pauses.
//!
//! Without a display it runs headless in autopilot (pointer glued to the
//! ball through the same input path a player uses) and exports PNG
//! frames to `out/breakout/`.

use lanela_2d::camera::Camera2D;
use lanela_2d::sprite::Sprite;
use lanela_app::export::{ascii_preview, export_png};
use lanela_app::runner::{Runner, RunnerConfig};
use lanela_audio::Sfx;
use lanela_core::app::{AppContext, Game};
use lanela_core::entity::Visible;
use lanela_core::input::{Key, PointerEvent, PointerKind};
use lanela_math::{Color, Rect, Vec2};
use lanela_render::framebuffer::Framebuffer;
use lanela_render::raster;
use lanela_scene::runtime::{draw_2d, LoadedScene, SceneAssets};
use lanela_ui::canvas::UiCanvas;

const WIDTH: u32 = 480;
const HEIGHT: u32 = 360;
const BRICK_W: f32 = 52.0;
const BRICK_H: f32 = 20.0;
const PADDLE_W: f32 = 72.0;
const PADDLE_H: f32 = 10.0;
const PADDLE_Y: f32 = HEIGHT as f32 - 28.0;
const BALL_R: f32 = 6.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum State {
    Serving,
    Playing,
    Paused,
    GameOver,
}

struct Breakout {
    loaded: LoadedScene,
    assets: SceneAssets,
    state: State,
    paddle_x: f32, // center
    ball: Vec2,    // center
    vel: Vec2,     // px/sec
    score: u32,
    lives: u32,
    level: u32,
    auto: bool,
}

impl Breakout {
    fn new(loaded: LoadedScene, auto: bool) -> Self {
        let mut assets = SceneAssets::new();
        assets.add_sprite(
            1,
            Sprite {
                id: 1,
                size: Vec2::new(BRICK_W, BRICK_H),
                pivot: Vec2::ZERO,
                uv: Rect::ZERO,
            },
        );
        let mut g = Self {
            loaded,
            assets,
            state: State::Serving,
            paddle_x: WIDTH as f32 * 0.5,
            ball: Vec2::new(WIDTH as f32 * 0.5, PADDLE_Y - BALL_R - 1.0),
            vel: Vec2::ZERO,
            score: 0,
            lives: 3,
            level: 1,
            auto,
        };
        g.serve();
        g
    }

    fn serve(&mut self) {
        self.state = State::Serving;
        self.vel = Vec2::ZERO;
        self.ball = Vec2::new(self.paddle_x, PADDLE_Y - BALL_R - 1.0);
    }

    fn launch(&mut self) {
        let speed = 260.0 + (self.level as f32 - 1.0) * 30.0;
        let angle = -std::f32::consts::FRAC_PI_2 + (self.score % 7) as f32 * 0.06 - 0.18;
        self.vel = Vec2::new(angle.cos(), angle.sin()) * speed;
        self.state = State::Playing;
    }

    fn bricks_left(&self) -> usize {
        self.loaded
            .find_by_tag("brick")
            .iter()
            .filter(|o| {
                self.loaded
                    .scene
                    .object(o.entity)
                    .and_then(|go| go.component::<Visible>())
                    .is_some()
            })
            .count()
    }

    fn restore_bricks(&mut self) {
        let ids: Vec<u64> = self.loaded.find_by_tag("brick").iter().map(|o| o.entity).collect();
        for entity in ids {
            if let Some(go) = self.loaded.scene.object_mut(entity) {
                go.add_component(Visible);
            }
        }
    }

    fn reset(&mut self) {
        self.score = 0;
        self.lives = 3;
        self.level = 1;
        self.restore_bricks();
        self.serve();
    }

    /// Headless autopilot: the pointer the paddle follows.
    fn autopilot_pointer_x(&self) -> f32 {
        if self.state == State::Serving {
            self.ball.x
        } else {
            self.ball.x + self.vel.x * 0.35
        }
    }

    fn update_ball(&mut self, dt: f32, ctx: &mut AppContext) {
        self.ball += self.vel * dt;
        let (w, h) = (WIDTH as f32, HEIGHT as f32);

        // Side and top walls.
        if self.ball.x - BALL_R < 0.0 {
            self.ball.x = BALL_R;
            self.vel.x = self.vel.x.abs();
            ctx.audio.play(Sfx::tone(440.0, 0.04).with_volume(0.15));
        }
        if self.ball.x + BALL_R > w {
            self.ball.x = w - BALL_R;
            self.vel.x = -self.vel.x.abs();
            ctx.audio.play(Sfx::tone(440.0, 0.04).with_volume(0.15));
        }
        if self.ball.y - BALL_R < 0.0 {
            self.ball.y = BALL_R;
            self.vel.y = self.vel.y.abs();
            ctx.audio.play(Sfx::tone(440.0, 0.04).with_volume(0.15));
        }

        // Paddle: bounce angle depends on where the ball lands on it.
        let paddle = Rect::from_pos_size(
            Vec2::new(self.paddle_x - PADDLE_W * 0.5, PADDLE_Y),
            Vec2::new(PADDLE_W, PADDLE_H),
        );
        if self.vel.y > 0.0 && ball_rect(self.ball).intersects(&paddle) {
            let offset = ((self.ball.x - self.paddle_x) / (PADDLE_W * 0.5)).clamp(-1.0, 1.0);
            let speed = self.vel.length();
            let angle = -std::f32::consts::FRAC_PI_2 + offset * 1.1;
            self.vel = Vec2::new(angle.cos(), angle.sin()) * speed;
            self.ball.y = PADDLE_Y - BALL_R - 0.5;
            ctx.audio.play(Sfx::tone(330.0, 0.05).with_volume(0.2));
        }

        // Bricks (hide the entity; the .lnl object stays in the file).
        let brick_ids: Vec<u64> = self.loaded.find_by_tag("brick").iter().map(|o| o.entity).collect();
        for id in brick_ids {
            let Some(go) = self.loaded.scene.object(id) else { continue };
            if go.component::<Visible>().is_none() {
                continue;
            }
            let rect = Rect::from_pos_size(
                Vec2::new(go.position.x, go.position.y),
                Vec2::new(BRICK_W * go.scale.x, BRICK_H * go.scale.y),
            );
            if ball_rect(self.ball).intersects(&rect) {
                if let Some(go) = self.loaded.scene.object_mut(id) {
                    go.remove_component::<Visible>();
                }
                // Reflect off the shorter penetration axis.
                let pen_x = (BALL_R + rect.width() * 0.5) - (self.ball.x - rect.center().x).abs();
                let pen_y = (BALL_R + rect.height() * 0.5) - (self.ball.y - rect.center().y).abs();
                if pen_x < pen_y {
                    self.vel.x = -self.vel.x;
                } else {
                    self.vel.y = -self.vel.y;
                }
                self.score += 50;
                ctx.audio.play(Sfx::tone(700.0 + (self.score % 5) as f32 * 60.0, 0.05).with_volume(0.2));
                break;
            }
        }

        if self.bricks_left() == 0 {
            self.level += 1;
            self.score += 500;
            self.restore_bricks();
            self.serve();
            ctx.audio.play(Sfx::sine(880.0, 0.3).with_volume(0.3).with_slide(1320.0));
            return;
        }

        // Missed the paddle.
        if self.ball.y - BALL_R > h {
            self.lives = self.lives.saturating_sub(1);
            ctx.audio.play(Sfx::tone(180.0, 0.25).with_volume(0.3).with_slide(70.0));
            if self.lives == 0 {
                self.state = State::GameOver;
            } else {
                self.serve();
            }
        }
    }
}

fn ball_rect(center: Vec2) -> Rect {
    Rect::from_pos_size(center - Vec2::splat(BALL_R), Vec2::splat(BALL_R * 2.0))
}

impl Game for Breakout {
    fn update(&mut self, ctx: &mut AppContext, dt: f32) {
        // Paddle follows the pointer once it has moved; held arrow keys /
        // A-D always work.
        if ctx.input.pointer_position != Vec2::ZERO {
            self.paddle_x = ctx.input.pointer_position.x.clamp(PADDLE_W * 0.5, WIDTH as f32 - PADDLE_W * 0.5);
        }
        let key_speed = 380.0 * dt;
        if ctx.input.key(Key::Left) || ctx.input.key(Key::A) {
            self.paddle_x -= key_speed;
        }
        if ctx.input.key(Key::Right) || ctx.input.key(Key::D) {
            self.paddle_x += key_speed;
        }
        self.paddle_x = self.paddle_x.clamp(PADDLE_W * 0.5, WIDTH as f32 - PADDLE_W * 0.5);

        match self.state {
            State::Serving => {
                self.ball.x = self.paddle_x;
                if ctx.input.key_down(Key::Space)
                    || ctx.input.button_down(0)
                    || (self.auto && ctx.time > 1.0)
                {
                    self.launch();
                }
            }
            State::Playing => self.update_ball(dt, ctx),
            State::Paused => {
                if ctx.input.key_down(Key::P) {
                    self.state = State::Playing;
                }
            }
            State::GameOver => {
                if ctx.input.key_down(Key::Space) || ctx.input.key_down(Key::Enter) {
                    self.reset();
                }
            }
        }
        if self.state == State::Playing && ctx.input.key_down(Key::P) {
            self.state = State::Paused;
        }
    }

    fn render(&mut self, _ctx: &mut AppContext, fb: &mut Framebuffer) {
        fb.clear(Color::rgb(0.05, 0.06, 0.10));
        // Bricks come from the .lnl level via the scene runtime.
        let mut cam = Camera2D::new();
        cam.viewport_width = fb.width as f32;
        cam.viewport_height = fb.height as f32;
        cam.position = Vec2::new(fb.width as f32 * 0.5, fb.height as f32 * 0.5);
        draw_2d(fb, &cam, &self.loaded, &self.assets, Color::WHITE);

        // Paddle with end caps.
        let px = (self.paddle_x - PADDLE_W * 0.5) as u32;
        raster::fill_rect(fb, px, PADDLE_Y as u32, PADDLE_W as u32, PADDLE_H as u32, Color::WHITE);
        raster::fill_rect(fb, px, PADDLE_Y as u32, 8, PADDLE_H as u32, Color::RED);
        raster::fill_rect(fb, px + PADDLE_W as u32 - 8, PADDLE_Y as u32, 8, PADDLE_H as u32, Color::RED);

        // Ball with a small trail highlight.
        raster::fill_circle(fb, self.ball.x as i32, self.ball.y as i32, BALL_R as i32, Color::YELLOW);
        raster::fill_circle(fb, self.ball.x as i32 - 2, self.ball.y as i32 - 2, 2, Color::WHITE);
    }

    fn ui(&mut self, ui: &mut UiCanvas, _ctx: &mut AppContext) {
        ui.panel(1, Rect::from_x_y_w_h(8.0, HEIGHT as f32 - 52.0, 250.0, 44.0));
        ui.label(
            2,
            Rect::from_x_y_w_h(16.0, HEIGHT as f32 - 47.0, 230.0, 16.0),
            &format!("SCORE {}  LEVEL {}", self.score, self.level),
        );
        let status = match self.state {
            State::Serving => "SPACE/CLICK TO LAUNCH",
            State::Playing => "MOUSE OR ARROWS  P=PAUSE",
            State::Paused => "PAUSED - P TO RESUME",
            State::GameOver => "GAME OVER - SPACE TO RESTART",
        };
        ui.label(3, Rect::from_x_y_w_h(16.0, HEIGHT as f32 - 30.0, 230.0, 16.0), status);
        ui.label(
            4,
            Rect::from_x_y_w_h(WIDTH as f32 - 96.0, HEIGHT as f32 - 47.0, 88.0, 16.0),
            &format!("LIVES {}", self.lives),
        );
        if self.state == State::GameOver
            && ui.button(10, Rect::from_x_y_w_h(WIDTH as f32 / 2.0 - 50.0, HEIGHT as f32 / 2.0 - 12.0, 100.0, 24.0), "RESTART")
        {
            self.reset();
        }
    }
}

fn config() -> RunnerConfig {
    RunnerConfig {
        width: WIDTH,
        height: HEIGHT,
        title: "lanela breakout".into(),
        fixed_dt: 1.0 / 60.0,
        ..Default::default()
    }
}

#[cfg(feature = "windowed")]
fn run_windowed(loaded: LoadedScene) -> Result<(), String> {
    use lanela_app::window::windowed::WindowedApp;
    WindowedApp::new(Breakout::new(loaded, false), config()).run()
}

fn load_level() -> LoadedScene {
    LoadedScene::load_str(include_str!("../assets/level.lnl")).expect("breakout level.lnl must parse")
}

fn main() {
    let loaded = load_level();

    #[cfg(feature = "windowed")]
    if std::env::var_os("LANELA_WINDOWED").is_some() {
        if let Err(e) = run_windowed(loaded) {
            eprintln!("[breakout] windowed run failed: {e}");
            std::process::exit(1);
        }
        return;
    }

    // Headless autopilot: move the pointer (the paddle follows it) and
    // launch with Space, exactly as a player would.
    let out_dir = std::path::PathBuf::from("out/breakout");
    if let Err(e) = std::fs::create_dir_all(&out_dir) {
        eprintln!("[breakout] ERROR: failed to create {}: {e}", out_dir.display());
        std::process::exit(1);
    }
    let mut runner = Runner::new(Breakout::new(loaded, true), config());
    let dt = 1.0 / 60.0;
    for frame in 0..5400u32 {
        let pointer_x = runner.game().autopilot_pointer_x();
        let serving = runner.game().state == State::Serving;
        runner.input_mut().pointer_event(PointerEvent {
            kind: PointerKind::Moved,
            position: Vec2::new(pointer_x, PADDLE_Y),
            button: 0,
        });
        if serving && frame % 90 == 0 {
            runner.input_mut().key_event(lanela_core::input::KeyEvent {
                kind: lanela_core::input::KeyKind::Down,
                key: Key::Space,
                character: Some(' '),
            });
        }
        runner.run_frame(dt);
        if frame % 30 == 0 {
            let frame_path = out_dir.join(format!("frame_{frame:06}.png"));
            if let Err(e) = export_png(runner.fb(), &frame_path) {
                eprintln!("[breakout] ERROR: failed to write {}: {e}", frame_path.display());
                std::process::exit(1);
            }
        }
        if runner.game().state == State::GameOver {
            break;
        }
    }
    let final_path = out_dir.join("final.png");
    if let Err(e) = export_png(runner.fb(), &final_path) {
        eprintln!("[breakout] ERROR: failed to write {}: {e}", final_path.display());
        std::process::exit(1);
    }
    let game = runner.game();
    println!(
        "[breakout] score {} level {} lives {} bricks left {}",
        game.score,
        game.level,
        game.lives,
        game.bricks_left()
    );
    println!("{}", ascii_preview(runner.fb(), 80, 30));
    println!("[breakout] wrote {} (LANELA_WINDOWED=1 + --features windowed to play)", out_dir.display());
}

#[cfg(test)]
mod tests {
    use super::*;

    fn game() -> Breakout {
        Breakout::new(load_level(), false)
    }

    #[test]
    fn level_loads_40_bricks() {
        let g = game();
        assert_eq!(g.bricks_left(), 40);
    }

    #[test]
    fn ball_lost_below_paddle_costs_a_life_and_reserves() {
        let mut g = game();
        g.state = State::Playing;
        g.ball = Vec2::new(240.0, HEIGHT as f32 + 20.0);
        g.vel = Vec2::new(0.0, 100.0);
        let mut ctx = AppContext::default();
        g.update_ball(1.0 / 60.0, &mut ctx);
        assert_eq!(g.lives, 2);
        assert_eq!(g.state, State::Serving);
    }

    #[test]
    fn launches_into_play() {
        let mut g = game();
        g.launch();
        assert_eq!(g.state, State::Playing);
        assert!(g.vel.y < 0.0, "ball heads up toward the bricks");
    }
}
