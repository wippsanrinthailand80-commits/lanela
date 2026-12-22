# lanela

A modular game engine written in Rust, with a C ABI so it can also be driven
from C++. Ships with a software renderer, so it runs anywhere — including
headless environments with no GPU or display server.

**File extension:** `.lnl` (scene files)

## About this project

Lanela was conceived and created with the help of AI — please keep
expectations accordingly. It is an experimental, indie-scale engine with
simplified systems (software rendering, CPU ray tracing, a small bitmap
font), not a production AAA toolchain.

**Thai language:** Thai is supported in the latest version — this README
has a Thai edition ([README.th.md](README.th.md)), and Thai text works
end-to-end in `.lnl` scenes, dialogue scripts and the C ABI (UTF-8),
including Thai names, tags and dialogue lines. The bundled UI font
covers Latin A–Z / 0–9 (5×7) plus Thai consonants, spacing vowels,
combining tone marks and Thai digits (9×18 glyphs generated from the
Loma font — see the font note in the License section), so Thai UI text
renders in labels, buttons and dialogue boxes alike.

## What's inside

| Crate | Purpose |
|-------|---------|
| `lanela-math` | `Vec2/3/4`, `Mat3/4`, `Color`, `Rect`, `AABB`, scalar helpers |
| `lanela-core` | Game loop contract, time, input, entities/components, cameras, scenes |
| `lanela-render` | Framebuffer, textures (PNG loading), 2D raster primitives, z-buffered 3D triangle renderer, CPU ray tracing, FSR-style upscaling |
| `lanela-2d` | Camera, sprites, text, tilemaps |
| `lanela-3d` | Camera, meshes (cube/sphere/cylinder/cone/plane, mesh builder, OBJ import), materials, lights |
| `lanela-ui` | Canvas, widgets (button/checkbox/slider/text input/analog stick), theming, layout, bitmap fonts (Latin 5×7 + Thai 9×18) |
| `lanela-dialog` | Visual-novel dialogue runtime: `.dlg` scripts, typewriter, choices/vars, backlog, dialog-box UI |
| `lanela-scene` | `.lnl` scene file parser and writer |
| `lanela-audio` | Software synth, WAV encode/decode, sample buffers, mixer with looping voices |
| `lanela-app` | Runner, headless window + PNG export + ASCII preview |
| `lanela-capi` | C ABI (`extern "C"`) + `include/lanela.h` for C++ |
| `lanela-mcp` | MCP server for AI agents (stdio): scene inspect/create/render, build/test, demo runs, engine info |

## Downloads

Prebuilt binaries are on the [v0.1.0 release](https://github.com/wippsanrinthailand80-commits/lanela/releases/tag/v0.1.0):

| File | Platform |
|---|---|
| `lanela-demo.apk` | Android (arm64-v8a, signed) |
| `lanela_0.1.0_arm64.deb` | Linux arm64 |
| `lanela-2d-demo.exe` / `lanela-3d-demo.exe` | Windows x86_64 |
| `lanela_capi.dll` | Windows x86_64 (C ABI) |

macOS/iOS builds are produced by `.github/workflows/build-apple.yml` on a macOS runner.

> Note: the v0.1.0 assets above predate the newer games and features
> (Snake, Breakout, Visual Novel, Ray Trace, textured sprites, Thai
> font). For current binaries build from source with
> `./scripts/build-games.sh` (see [Games](#games)).

## Quick start

```bash
# Build everything
cargo build

# Run all tests
cargo test --workspace

# Run every game headless (autopilot; they export PNGs + ASCII previews)
cargo run -p lanela-2d-demo
cargo run -p lanela-3d-demo
cargo run -p lanela-scene-demo
cargo run -p lanela-snake-demo
cargo run -p lanela-breakout-demo
cargo run -p lanela-visual-novel-demo
cargo run -p lanela-raytrace-demo
```

Games write frames under the relative `out/` directory of the current
working directory (`out/2d/`, `out/3d/`, `out/scene/`, `out/snake/`,
`out/breakout/`, `out/visual-novel/`, `out/raytrace/`) and print an
error to stderr (exit 1) if a file cannot be written.

## Games

Seven playable games/demos ship in `demos/`:

| Game | Package | What it shows |
|---|---|---|
| 2D demo | `lanela-2d-demo` | Bouncing ball, UI widgets (button/checkbox/slider/text) |
| 3D demo | `lanela-3d-demo` | Built-in primitives (tower) + imported OBJ gem, z-buffered shading |
| Scene demo | `lanela-scene-demo` | A `.lnl` level animated at runtime, with synthesized audio |
| Snake | `lanela-snake-demo` | Grid snake: arrows/WASD, `P` pause, `Space` restart |
| Breakout | `lanela-breakout-demo` | Bricks from a `.lnl` level: mouse/arrows, `Space` launch, `P` pause |
| Visual novel | `lanela-visual-novel-demo` | 2D dialogue scene from a `.dlg` script: `Space`/click advance, `1`-`3` choices, `B` backlog |
| Ray trace | `lanela-raytrace-demo` | CPU ray-traced chrome/matte spheres + imported OBJ gem, FSR-upscaled 160×100 → 480×300 |

Snake, Breakout, Visual Novel and Ray Trace are fully playable in a
window on desktop:

```bash
LANELA_WINDOWED=1 cargo run -p lanela-snake-demo --features windowed
LANELA_WINDOWED=1 cargo run -p lanela-breakout-demo --features windowed
LANELA_WINDOWED=1 cargo run -p lanela-visual-novel-demo --features windowed
LANELA_WINDOWED=1 cargo run -p lanela-raytrace-demo --features windowed
```

Without `--features windowed` (or without `LANELA_WINDOWED=1`) they run
headless in autopilot (steering/advancing through the real input path)
and export PNG frames under `out/`, which is how they're exercised in
CI-less environments.

Engine pieces behind the games: dialogue scripts (`lanela-dialog`: labels,
choices, vars, stage portraits, backlog), a virtual analog-stick widget
(`UiCanvas::analog_stick`, deadzone + spring-back; touch forwarded in the
windowed backend) plus `Input::analog`/`move_vector()` for 2D movement,
3D models built in code (`Mesh::cylinder/cone/plane`, `compute_normals`) or
imported from OBJ files (`Mesh::load_obj`/`parse_obj`), and audio clips
loaded from WAV (`AudioBuffer::load_wav`) played/looped through the mixer
(`play_buffer`/`stop_voice`).

Build every game for every platform in one go:

```bash
./scripts/build-games.sh   # Linux .deb + Windows .exe + Android APK/binaries
                           # (+ macOS/iOS on a Mac; see build-apple.yml for CI)
```

## Writing a game

Implement the `Game` trait:

```rust
use lanela_core::app::{AppContext, Game};
use lanela_math::{Color, Vec2};
use lanela_render::{framebuffer::Framebuffer, raster};
use lanela_ui::canvas::UiCanvas;

struct MyGame;

impl Game for MyGame {
    fn update(&mut self, ctx: &mut AppContext, dt: f32) { /* ... */ }

    fn render(&mut self, ctx: &mut AppContext, fb: &mut Framebuffer) {
        raster::fill_circle(fb, 100, 100, 20, Color::RED);
    }

    fn ui(&mut self, ui: &mut UiCanvas, ctx: &mut AppContext) {
        ui.button(1, lanela_math::Rect::from_x_y_w_h(10.0, 10.0, 80.0, 24.0), "CLICK");
    }
}
```

Then run it headless:

```rust
use lanela_app::runner::RunnerConfig;
use lanela_app::window::HeadlessWindow;

let config = RunnerConfig { width: 480, height: 360, ..Default::default() };
let mut window = HeadlessWindow::new(MyGame, config, "out/my_game");
window.run_frames(60);
```

## `.lnl` scene files

```text
# my_scene.lnl
scene "Demo Scene"

object "Player" {
  position 200 150 0
  rotation 0 0 0
  scale 1 1 1
  sprite 1
  visible true
  tag "player"
  color 0x6495ED
}
```

Parse and write them with `lanela_scene::parse` / `lanela_scene::write`.
The property set is fixed: `position`, `rotation`, `scale`, `sprite`,
`mesh`, `material`, `visible`, repeatable `tag`, and `color` as
`0xRRGGBB` (or `0xAARRGGBB` with alpha; three floats also parse).
Runtime scenes convert back with `LoadedScene::to_scene_file` /
`save_file`, and the C ABI mirrors this (`lanela_scene_write_text`,
`lanela_scene_save_file`, `lanela_scene_object_color_rgba`, `has_*`
predicates), so a scene roundtrips parse → mutate → write → parse
without losing any property.

## C++ usage

Build the C library and link your C++ program against it:

```bash
cargo build -p lanela-capi --release
clang++ examples/cpp_hello.cpp -Iinclude -Ltarget/release -llanela_capi \
  -Wl,-rpath,target/release -o cpp_hello
./cpp_hello
```

Include `include/lanela.h`. It exposes a plain `extern "C"` API plus
optional RAII wrappers (`LanelaFramebuffer`, `LanelaScene`). See
`examples/cpp_hello.cpp` and `examples/cpp_game.cpp` (game loop + scene +
audio + upscaling controls via `lanela_game_set_upscale`).

Rust remains the primary language for engine development; the C ABI lets C++
applications consume the engine without knowing Rust.

## Rendering notes

- The 2D renderer is an alpha-blending pixel framebuffer.
- The 3D renderer is a software rasterizer with barycentric triangles,
  perspective projection and a z-buffer. It supports meshes, transforms and
  simple directional/flat shading — no GPU required.
- The UI is drawn into the same framebuffer with embedded bitmap fonts:
  Latin 5×7 plus Thai 9×18 glyphs with combining-mark overlays (so Thai
  labels, buttons and dialogue render correctly).
- Sprites can sample real textures: load a PNG with
  `Texture::load_png` (lanela-render) and register it per sprite id with
  `SceneAssets::add_texture`; scene drawing then samples it honoring the
  sprite's UV sub-rect and flips. Sprites without a texture still draw as
  solid tinted quads.

## Upscaling (FSR / DLSS) and ray tracing

lanela renders on CPU (no GPU backend), so the vendor GPU paths report
unavailable and requests fall back gracefully — the standard way games
expose these options:

| Feature | Support here | Notes |
|---|---|---|
| FSR (1-style) | ✅ software | Edge-adaptive spatial upsampler (`lanela_render::upscale`), presets 0.5×–0.83× |
| DLSS | ⚠️ API + fallback | `UpscaleMode::Dlss` resolves to FSR; needs RTX GPU + NGX SDK + GPU backend |
| FSR 2/3 GPU | ⚠️ capability only | Needs Vulkan/DX12 compute; reports unavailable |
| Ray tracing (CPU) | ✅ software | Spheres/triangles/ground, shadows, recursive reflections (`lanela_render::raytrace`) |
| Ray tracing (hardware) | ⚠️ capability only | DXR/Vulkan RT needs a GPU backend |

Set them via `RunnerConfig { render_scale, upscale_mode }` (or
`runner.set_upscale(..)` / C `lanela_game_set_upscale`), query with
`lanela_render_features()` (bitmask: 1 SW-RT, 2 FSR1-SW, 4 DLSS, 8 HW-RT,
16 FSR2-GPU). The raytrace demo renders at 160×100 internally and
FSR-upscales to 480×300.

## Platform support

| Platform | Buildable here? | Command / notes |
|---|---|---|
| Linux | ✅ native | `./scripts/package-linux.sh` → `dist/linux/*.deb` |
| Windows | ✅ **real `.exe`/`.dll` built here** | `./scripts/build-windows.sh` → `dist/windows/*.exe` + `lanela_capi.dll` |
| Android | ✅ **full APK built here** | `./scripts/build-android-apk.sh` → signed `dist/android/lanela-demo.apk` + arm64 binaries for every game |
| macOS | ⚠️ Mac only | `.github/workflows/build-apple.yml` on `macos-latest`, or `./scripts/build-apple.sh` on a Mac |
| iOS | ⚠️ Mac only | Same Apple workflow; requires Xcode + signing |

**Why Apple needs a Mac:** Apple's SDK ships only with Xcode (macOS), and iOS
requires codesigning with an Apple certificate. Cross-compiling from Linux is
not possible with the official toolchain. The engine code itself already
targets `aarch64-apple-darwin` and `aarch64-apple-ios` — only the final build
step must run on macOS.

### Android in this environment

A complete signed APK is built here with `./scripts/build-android-apk.sh`:

- Rust builds `liblanela_capi.so` for `aarch64-linux-android`
- A JNI bridge (`android/app/src/main/cpp/lanela_jni.c`) is compiled with clang
- Java is compiled with `javac`, then `d8` produces `classes.dex`
- A binary `AndroidManifest.xml` is generated by `scripts/tools/build_axml.py`
  (the SDK's `aapt2` is x86_64 and can't run on this aarch64 device)
- The APK is zipped with Python, signed with `apksigner`, and verified

Output: `dist/android/lanela-demo.apk` (v1/v2/v3 signed). Install it on an
arm64 Android device with `adb install dist/android/lanela-demo.apk`.
`package-android.sh` is also available if you only want the `.so` libraries.

## Windowed mode

The optional `windowed` feature adds an interactive backend on top of
`winit` + `softbuffer` — the software framebuffer is presented straight to the
window, so no GPU is required. Keyboard, mouse, touch and scroll events are
translated into the engine's input and UI event types (touch drives the
analog-stick widget on mobile), and the framebuffer follows window
resizes (including HiDPI physical sizes). Games read input from
`ctx.input` (held keys, this-frame presses, pointer, analog vector).

```bash
cargo run -p lanela-app --features windowed --example windowed
```

This needs a display server on desktop (X11/Wayland on Linux, native windows on
Windows/macOS). On Android the backend compiles against winit's game-activity
implementation, but running it requires an APK host rather than a plain binary.

## MCP server (AI agents)

`lanela-mcp` exposes the engine to AI agents over the Model Context
Protocol (stdio, JSON-RPC): inspect/create/render `.lnl` scenes, list
games, run builds/tests, run demos headless, and query engine/render
capabilities (FSR/DLSS/ray-tracing availability).

Build it once, then point your client at the binary:

```bash
cargo build --release -p lanela-mcp
```

```json
{"mcpServers": {"lanela": {"command": "/path/to/lanela/target/release/lanela-mcp"}}}
```

Or use the checked-in `.mcp.json` (Claude Code / compatible clients that
read project MCP config): it runs `cargo run --quiet -p lanela-mcp` from
the repository root. Set `LANELA_WORKSPACE` if your agent launches the
server from another directory. Tools: `lanela_engine_info`,
`lanela_list_games`, `lanela_scene_info`, `lanela_scene_create`,
`lanela_scene_render`, `lanela_build`, `lanela_run_tests`,
`lanela_run_demo`.

## License & attribution

Lanela is released under the **MIT License** (see [LICENSE](LICENSE)):
you may use, copy, modify and redistribute it freely, including in
commercial projects.

One requirement from the project: **anyone who modifies or redistributes
Lanela must state in their README that their project is based on
Lanela** — for example: “Based on Lanela
(https://github.com/wippsanrinthailand80-commits/lanela)”.
Please keep the MIT notice from this repository and add the
based-on-Lanela statement to yours.

Font note: the Thai glyph bitmaps in `lanela-ui` (`thai_glyphs.rs`)
are generated from the Loma font (fonts-thai-tlwg, GPLv2) and are
distributed under that font's license terms; everything else in the
engine is MIT as above.

## Status

Core systems, all seven games/demos, UI (incl. analog stick and Thai
glyphs), dialogue runtime, `.lnl` scenes (parse/write/runtime/save-back),
textured sprites, OBJ import, audio clips with looping voices, FSR-style
upscaling and CPU ray tracing, and the C ABI are implemented and covered
by unit tests. The interactive window
backend (winit + softbuffer) is implemented behind the `windowed` feature
and its input/key mapping is covered by tests; the headless path remains
the default and needs no display server. Note: the `windowed` feature
cannot *compile* in a Termux/proot environment — with host triple
`aarch64-linux-android`, proc-macro `.so`s link bionic `libc`/`libdl`
(symbol version `LIBC`), which `rustc` running under glibc cannot dlopen
(E0463). It builds normally on regular desktop toolchains (Windows,
macOS, glibc Linux).
