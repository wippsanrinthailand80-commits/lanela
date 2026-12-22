//! lanela MCP server: exposes the engine to AI agents over MCP
//! (Model Context Protocol) on stdio.
//!
//! Agents (Claude Desktop/Code, OpenCode, …) launch this binary and talk
//! JSON-RPC 2.0, one message per line on stdin/stdout:
//!
//! ```json
//! {"mcpServers": {"lanela": {"command": "lanela-mcp"}}}
//! ```
//!
//! Tools: engine info/capabilities, game listing, `.lnl` scene
//! inspect/create/render-to-PNG, cargo build/test, and headless demo runs.
//! The workspace root defaults to the current directory (overridable with
//! `LANELA_WORKSPACE`); relative file arguments resolve against it.
//! All diagnostics go to stderr — stdout carries protocol messages only.

use lanela_math::{Color, Vec2};
use lanela_render::framebuffer::Framebuffer;
use lanela_scene::runtime::{draw_2d, LoadedScene, SceneAssets};
use lanela_scene::scene::{ObjectDef, SceneFile};
use serde_json::{json, Value};
use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};
use std::process::Command;

const SERVER_NAME: &str = "lanela-mcp";
const SUPPORTED_PROTOCOLS: &[&str] = &["2025-06-18", "2025-03-26", "2024-11-05"];
const DEFAULT_PROTOCOL: &str = "2025-03-26";

/// name → (package, description)
const GAMES: &[(&str, &str, &str)] = &[
    ("2d", "lanela-2d-demo", "Bouncing ball + UI widgets demo"),
    ("3d", "lanela-3d-demo", "Primitives + imported OBJ, z-buffered shading"),
    ("scene", "lanela-scene-demo", ".lnl level animated at runtime with synthesized audio"),
    ("snake", "lanela-snake-demo", "Snake: arrows/WASD or analog stick, P pause, Space restart"),
    ("breakout", "lanela-breakout-demo", "Breakout: bricks from a .lnl level, mouse/arrows"),
    ("visual-novel", "lanela-visual-novel-demo", "Thai dialogue scene: Space advance, 1-3 choices, B backlog"),
    ("raytrace", "lanela-raytrace-demo", "CPU ray-traced scene, FSR-upscaled 160x100 -> 480x300"),
];

pub struct Server {
    workspace: PathBuf,
}

impl Server {
    pub fn new(workspace: PathBuf) -> Self {
        Self { workspace }
    }

    fn resolve(&self, path: &str) -> PathBuf {
        let p = Path::new(path);
        if p.is_absolute() {
            p.to_path_buf()
        } else {
            self.workspace.join(p)
        }
    }

    /// Handles one JSON-RPC message. Returns a response value, or None for
    /// notifications (no `id`.
    pub fn handle(&self, req: &Value) -> Option<Value> {
        let method = req.get("method").and_then(Value::as_str)?;
        let id = req.get("id").cloned();
        let rpc_error = |id: &Value, code: i64, message: &str| -> Value {
            json!({"jsonrpc": "2.0", "id": id, "error": {"code": code, "message": message}})
        };
        let ok = |id: &Value, result: Value| -> Value {
            json!({"jsonrpc": "2.0", "id": id, "result": result})
        };

        match method {
            "initialize" => {
                let requested = req
                    .pointer("/params/protocolVersion")
                    .and_then(Value::as_str)
                    .unwrap_or(DEFAULT_PROTOCOL);
                let version = if SUPPORTED_PROTOCOLS.contains(&requested) {
                    requested.to_string()
                } else {
                    DEFAULT_PROTOCOL.to_string()
                };
                let id = id?;
                Some(ok(
                    &id,
                    json!({
                        "protocolVersion": version,
                        "capabilities": {"tools": {"listChanged": false}},
                        "serverInfo": {
                            "name": SERVER_NAME,
                            "version": env!("CARGO_PKG_VERSION"),
                        },
                    }),
                ))
            }
            "ping" => Some(ok(&id?, json!({}))),
            "tools/list" => Some(ok(&id?, json!({"tools": tool_definitions()}))),
            "tools/call" => {
                let id = id?;
                let params = req.get("params").cloned().unwrap_or_else(|| json!({}));
                let name = params.get("name").and_then(Value::as_str).unwrap_or("");
                let arguments = params.get("arguments").cloned().unwrap_or_else(|| json!({}));
                if !is_known_tool(name) {
                    return Some(rpc_error(&id, -32602, &format!("unknown tool '{name}'")));
                }
                let result = match self.call_tool(name, &arguments) {
                    Ok(text) => json!({
                        "content": [{"type": "text", "text": text}],
                        "isError": false,
                    }),
                    Err(err) => json!({
                        "content": [{"type": "text", "text": format!("error: {err}")}],
                        "isError": true,
                    }),
                };
                Some(ok(&id, result))
            }
            _ => match id {
                Some(id) => Some(rpc_error(&id, -32601, &format!("method not found: {method}"))),
                None => None, // notification: silently ignore
            },
        }
    }

    fn call_tool(&self, name: &str, args: &Value) -> Result<String, String> {
        match name {
            "lanela_engine_info" => Ok(self.engine_info()),
            "lanela_list_games" => Ok(list_games_text()),
            "lanela_scene_info" => {
                let loaded = self.load_scene_arg(args)?;
                Ok(scene_summary(&loaded))
            }
            "lanela_scene_create" => self.scene_create(args),
            "lanela_scene_render" => self.scene_render(args),
            "lanela_build" => self.cargo(&["build"], args),
            "lanela_run_tests" => self.cargo(&["test"], args),
            "lanela_run_demo" => self.run_demo(args),
            _ => Err(format!("unknown tool '{name}'")),
        }
    }

    fn engine_info(&self) -> String {
        let caps = lanela_render::upscale::capabilities();
        let info = json!({
            "name": SERVER_NAME,
            "version": env!("CARGO_PKG_VERSION"),
            "workspace": self.workspace.display().to_string(),
            "fileExtension": ".lnl (scene files), .dlg (dialogue scripts)",
            "renderFeatures": {
                "bitmask": caps.feature_bits,
                "softwareRayTracing": caps.software_ray_tracing,
                "fsr1Software": caps.fsr1_software,
                "hardwareRayTracing": caps.hardware_ray_tracing,
                "fsr2Gpu": caps.fsr2_gpu,
                "dlss": caps.dlss,
                "note": "DLSS/FSR2-GPU/hardware-RT need a GPU backend; requests fall back to the software FSR upscaler",
            },
            "games": GAMES.iter().map(|(n, p, d)| json!({"name": n, "package": p, "description": d})).collect::<Vec<_>>(),
            "tools": tool_definitions().iter().filter_map(|t| t.get("name").and_then(Value::as_str).map(str::to_string)).collect::<Vec<_>>(),
        });
        serde_json::to_string_pretty(&info).unwrap_or_default()
    }

    fn load_scene_arg(&self, args: &Value) -> Result<LoadedScene, String> {
        if let Some(text) = args.get("text").and_then(Value::as_str) {
            return LoadedScene::load_str(text).map_err(|e| format!("parse error: {e}"));
        }
        if let Some(path) = args.get("path").and_then(Value::as_str) {
            let full = self.resolve(path);
            return LoadedScene::load_file(&full)
                .map_err(|e| format!("failed to load {}: {e}", full.display()));
        }
        Err("provide either 'text' (.lnl contents) or 'path' (file to load)".into())
    }

    fn scene_create(&self, args: &Value) -> Result<String, String> {
        let name = args.get("name").and_then(Value::as_str).unwrap_or("Untitled");
        let mut scene = SceneFile::default();
        scene.name = name.to_string();
        let objects = args
            .get("objects")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        for obj in &objects {
            let obj_name = obj
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or("Object")
                .to_string();
            let mut def = ObjectDef::new(&obj_name);
            if let Some(p) = vec3_arg(obj, "position") {
                def.position = p;
            }
            if let Some(r) = vec3_arg(obj, "rotation") {
                def.rotation = r;
            }
            if let Some(s) = vec3_arg(obj, "scale") {
                def.scale = s;
            }
            def.sprite = u64_arg(obj, "sprite");
            def.mesh = u64_arg(obj, "mesh");
            def.material = u64_arg(obj, "material");
            if let Some(v) = obj.get("visible").and_then(Value::as_bool) {
                def.visible = v;
            }
            if let Some(tags) = obj.get("tags").and_then(Value::as_array) {
                def.tags = tags.iter().filter_map(Value::as_str).map(str::to_string).collect();
            }
            if let Some(c) = obj.get("color") {
                def.color = Some(color_arg(c)?);
            }
            scene.objects.push(def);
        }
        let text = lanela_scene::write::write(&scene);
        if let Some(path) = args.get("path").and_then(Value::as_str) {
            let full = self.resolve(path);
            if let Some(parent) = full.parent() {
                std::fs::create_dir_all(parent)
                    .map_err(|e| format!("failed to create {}: {e}", parent.display()))?;
            }
            std::fs::write(&full, &text)
                .map_err(|e| format!("failed to write {}: {e}", full.display()))?;
            return Ok(format!("wrote {} ({} object(s)):\n{text}", full.display(), scene.objects.len()));
        }
        Ok(text)
    }

    fn scene_render(&self, args: &Value) -> Result<String, String> {
        let loaded = self.load_scene_arg(args)?;
        let width = args.get("width").and_then(Value::as_u64).unwrap_or(480) as u32;
        let height = args.get("height").and_then(Value::as_u64).unwrap_or(360) as u32;
        let output = args
            .get("output")
            .and_then(Value::as_str)
            .unwrap_or("out/mcp/scene.png")
            .to_string();

        // Center the camera on the objects; missing sprite assets draw as
        // tinted placeholders (the runtime fallback), so any .lnl renders.
        let mut center = lanela_math::Vec3::ZERO;
        for o in &loaded.objects {
            center += o.def.position;
        }
        if !loaded.objects.is_empty() {
            center = center * (1.0 / loaded.objects.len() as f32);
        }

        let mut cam = lanela_2d::camera::Camera2D::new();
        cam.viewport_width = width as f32;
        cam.viewport_height = height as f32;
        cam.position = Vec2::new(center.x, center.y);

        let assets = SceneAssets::new();
        let mut fb = Framebuffer::new(width, height);
        fb.clear(Color::rgb(0.05, 0.06, 0.10));
        draw_2d(&mut fb, &cam, &loaded, &assets, Color::WHITE);

        let full = self.resolve(&output);
        if let Some(parent) = full.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("failed to create {}: {e}", parent.display()))?;
        }
        lanela_app::export::export_png(&fb, &full)
            .map_err(|e| format!("failed to write {}: {e}", full.display()))?;
        Ok(format!(
            "rendered scene '{}' ({} object(s)) to {}",
            loaded.name,
            loaded.objects.len(),
            full.display()
        ))
    }

    fn cargo(&self, verb: &[&str], args: &Value) -> Result<String, String> {
        let mut cmd: Vec<String> = verb.iter().map(|s| s.to_string()).collect();
        if let Some(pkg) = args.get("package").and_then(Value::as_str) {
            if !is_valid_package(pkg) {
                return Err(format!("invalid package name '{pkg}'"));
            }
            cmd.push("-p".into());
            cmd.push(pkg.to_string());
        }
        if args.get("release").and_then(Value::as_bool).unwrap_or(false) {
            cmd.push("--release".into());
        }
        if let Some(target) = args.get("target").and_then(Value::as_str) {
            if !is_valid_package(target) {
                return Err(format!("invalid target triple '{target}'"));
            }
            cmd.push("--target".into());
            cmd.push(target.to_string());
        }
        self.run_cargo(&cmd)
    }

    fn run_demo(&self, args: &Value) -> Result<String, String> {
        let game = args
            .get("game")
            .and_then(Value::as_str)
            .ok_or("provide 'game' (see lanela_list_games)")?;
        let pkg = GAMES
            .iter()
            .find(|(n, p, _)| *n == game || *p == game)
            .map(|(_, p, _)| *p)
            .ok_or_else(|| format!("unknown game '{game}'"))?;
        self.run_cargo(&["run".to_string(), "-p".to_string(), pkg.to_string()])
    }

    fn run_cargo(&self, args: &[String]) -> Result<String, String> {
        let out = Command::new("cargo")
            .args(args)
            .current_dir(&self.workspace)
            .output()
            .map_err(|e| format!("failed to run cargo: {e}"))?;
        let mut text = String::from_utf8_lossy(&out.stdout).into_owned();
        text.push_str(&String::from_utf8_lossy(&out.stderr));
        let tail: String = text.chars().rev().take(12_000).collect::<String>().chars().rev().collect();
        Ok(format!(
            "exit code: {}\n--- output (tail) ---\n{tail}",
            out.status.code().map(|c| c.to_string()).unwrap_or_else(|| "signal".into())
        ))
    }
}

fn is_valid_package(s: &str) -> bool {
    !s.is_empty()
        && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

fn is_known_tool(name: &str) -> bool {
    tool_definitions().iter().any(|t| t.get("name").and_then(Value::as_str) == Some(name))
}

fn list_games_text() -> String {
    GAMES
        .iter()
        .map(|(n, p, d)| format!("{n} ({p}): {d}"))
        .collect::<Vec<_>>()
        .join("\n")
}

fn vec3_arg(obj: &Value, key: &str) -> Option<lanela_math::Vec3> {
    let a = obj.get(key)?.as_array()?;
    if a.len() < 3 {
        return None;
    }
    Some(lanela_math::Vec3::new(
        a[0].as_f64()? as f32,
        a[1].as_f64()? as f32,
        a[2].as_f64()? as f32,
    ))
}

fn u64_arg(obj: &Value, key: &str) -> Option<u64> {
    obj.get(key).and_then(Value::as_u64)
}

fn color_arg(c: &Value) -> Result<Color, String> {
    if let Some(n) = c.as_u64() {
        return Ok(Color::from_hex(n as u32));
    }
    if let Some(a) = c.as_array() {
        let f = |i: usize| a.get(i).and_then(Value::as_f64).unwrap_or(0.0) as f32;
        return Ok(match a.len() {
            3 => Color::rgb(f(0), f(1), f(2)),
            _ => Color::new(f(0), f(1), f(2), f(3)),
        });
    }
    Err(format!("invalid color value {c} (expected [r,g,b], [r,g,b,a] or 0xRRGGBB integer)"))
}

fn scene_summary(loaded: &LoadedScene) -> String {
    let objects: Vec<Value> = loaded
        .objects
        .iter()
        .map(|o| {
            let d = &o.def;
            json!({
                "name": d.name,
                "position": [d.position.x, d.position.y, d.position.z],
                "rotation": [d.rotation.x, d.rotation.y, d.rotation.z],
                "scale": [d.scale.x, d.scale.y, d.scale.z],
                "sprite": d.sprite,
                "mesh": d.mesh,
                "material": d.material,
                "visible": d.visible,
                "tags": d.tags,
                "color": d.color.map(|c| [c.r, c.g, c.b, c.a]),
            })
        })
        .collect();
    serde_json::to_string_pretty(&json!({
        "name": loaded.name,
        "objectCount": loaded.objects.len(),
        "objects": objects,
    }))
    .unwrap_or_default()
}

fn tool_definitions() -> Vec<Value> {
    vec![
        json!({
            "name": "lanela_engine_info",
            "description": "Engine version, workspace, render capabilities (FSR/DLSS/ray tracing availability) and game list.",
            "inputSchema": {"type": "object", "properties": {}},
        }),
        json!({
            "name": "lanela_list_games",
            "description": "List the playable games/demos shipped with lanela (name, package, controls).",
            "inputSchema": {"type": "object", "properties": {}},
        }),
        json!({
            "name": "lanela_scene_info",
            "description": "Parse a .lnl scene (from 'text' or a workspace-relative 'path') and return its name and every object's decided properties as JSON.",
            "inputSchema": {"type": "object", "properties": {
                "text": {"type": "string", "description": ".lnl contents"},
                "path": {"type": "string", "description": "Scene file path, relative to the workspace"},
            }},
        }),
        json!({
            "name": "lanela_scene_create",
            "description": "Build a .lnl scene from JSON (name + objects with position/rotation/scale/sprite/mesh/material/visible/tags/color) and return the .lnl text; pass 'path' to also save it into the workspace.",
            "inputSchema": {"type": "object", "properties": {
                "name": {"type": "string"},
                "objects": {"type": "array", "items": {"type": "object"}},
                "path": {"type": "string", "description": "Optional workspace-relative save path"},
            }, "required": ["name", "objects"]},
        }),
        json!({
            "name": "lanela_scene_render",
            "description": "Render a .lnl scene (from 'text' or 'path') headless to a PNG (missing sprite assets draw as tinted placeholders).",
            "inputSchema": {"type": "object", "properties": {
                "text": {"type": "string"},
                "path": {"type": "string"},
                "width": {"type": "integer", "default": 480},
                "height": {"type": "integer", "default": 360},
                "output": {"type": "string", "default": "out/mcp/scene.png"},
            }},
        }),
        json!({
            "name": "lanela_build",
            "description": "Run cargo build in the workspace (optional package/release/target). Returns exit code and output tail.",
            "inputSchema": {"type": "object", "properties": {
                "package": {"type": "string"},
                "release": {"type": "boolean", "default": false},
                "target": {"type": "string"},
            }},
        }),
        json!({
            "name": "lanela_run_tests",
            "description": "Run cargo test in the workspace (optional package). Returns exit code and output tail.",
            "inputSchema": {"type": "object", "properties": {
                "package": {"type": "string"},
            }},
        }),
        json!({
            "name": "lanela_run_demo",
            "description": "Run a game headless in autopilot (game: one of lanela_list_games names). Frames land under out/<game>/ in the workspace.",
            "inputSchema": {"type": "object", "properties": {
                "game": {"type": "string"},
            }, "required": ["game"]},
        }),
    ]
}

fn detect_workspace() -> PathBuf {
    if let Ok(ws) = std::env::var("LANELA_WORKSPACE") {
        if !ws.is_empty() {
            return PathBuf::from(ws);
        }
    }
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    for dir in cwd.ancestors() {
        if dir.join("crates/lanela-scene").is_dir() && dir.join("Cargo.toml").is_file() {
            return dir.to_path_buf();
        }
    }
    cwd
}

fn main() {
    let server = Server::new(detect_workspace());
    eprintln!("[lanela-mcp] serving on stdio, workspace={}", server.workspace.display());
    let stdin = std::io::stdin();
    let mut stdout = std::io::stdout().lock();
    for line in stdin.lock().lines() {
        let Ok(line) = line else { break };
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let response = match serde_json::from_str::<Value>(line) {
            Ok(req) => server.handle(&req),
            Err(e) => Some(json!({
                "jsonrpc": "2.0", "id": null,
                "error": {"code": -32700, "message": format!("parse error: {e}")},
            })),
        };
        if let Some(resp) = response {
            let mut s = serde_json::to_string(&resp).unwrap_or_default();
            s.push('\n');
            if stdout.write_all(s.as_bytes()).is_err() {
                break;
            }
            let _ = stdout.flush();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn server() -> Server {
        Server::new(std::env::temp_dir().join("lanela_mcp_test_ws"))
    }

    #[test]
    fn initialize_negotiates_protocol() {
        let s = server();
        let req = json!({
            "jsonrpc": "2.0", "id": 1, "method": "initialize",
            "params": {"protocolVersion": "2024-11-05", "capabilities": {}, "clientInfo": {"name": "test", "version": "0"}},
        });
        let resp = s.handle(&req).unwrap();
        assert_eq!(resp["result"]["protocolVersion"], "2024-11-05");
        assert_eq!(resp["result"]["serverInfo"]["name"], "lanela-mcp");
    }

    #[test]
    fn tools_list_has_engine_tools() {
        let s = server();
        let resp = s.handle(&json!({"jsonrpc": "2.0", "id": 2, "method": "tools/list"})).unwrap();
        let names: Vec<&str> = resp["result"]["tools"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|t| t.get("name").and_then(Value::as_str))
            .collect();
        for expected in ["lanela_engine_info", "lanela_scene_info", "lanela_scene_create", "lanela_scene_render", "lanela_run_demo"] {
            assert!(names.contains(&expected), "missing {expected}: {names:?}");
        }
    }

    #[test]
    fn scene_info_and_create_roundtrip() {
        let s = server();
        // Create a scene via the tool, then inspect the produced .lnl.
        let create = json!({
            "jsonrpc": "2.0", "id": 3, "method": "tools/call",
            "params": {"name": "lanela_scene_create", "arguments": {
                "name": "ร้านกาแฟ",
                "objects": [
                    {"name": "ผู้เล่น", "position": [10, 20, 0], "sprite": 1, "tags": ["ฮีโร่"], "color": [1.0, 0.0, 0.0]},
                    {"name": "ผนัง", "mesh": 2, "visible": false},
                ],
            }},
        });
        let resp = s.handle(&create).unwrap();
        let text = resp["result"]["content"][0]["text"].as_str().unwrap().to_string();
        assert!(text.contains("ร้านกาแฟ") && text.contains("ผู้เล่น"), "{text}");

        let info = json!({
            "jsonrpc": "2.0", "id": 4, "method": "tools/call",
            "params": {"name": "lanela_scene_info", "arguments": {"text": text}},
        });
        let resp = s.handle(&info).unwrap();
        let body = resp["result"]["content"][0]["text"].as_str().unwrap();
        let parsed: Value = serde_json::from_str(body).unwrap();
        assert_eq!(parsed["name"], "ร้านกาแฟ");
        assert_eq!(parsed["objectCount"], 2);
        assert_eq!(parsed["objects"][0]["tags"][0], "ฮีโร่");
        assert_eq!(parsed["objects"][1]["visible"], false);
    }

    #[test]
    fn scene_render_writes_png() {
        let s = server();
        let out = std::env::temp_dir().join("lanela_mcp_test_scene.png");
        let req = json!({
            "jsonrpc": "2.0", "id": 5, "method": "tools/call",
            "params": {"name": "lanela_scene_render", "arguments": {
                "text": "scene \"T\" object \"A\" { position 0 0 0 sprite 1 color 0xFF0000 }",
                "output": out.to_str().unwrap(),
            }},
        });
        let resp = s.handle(&req).unwrap();
        assert_eq!(resp["result"]["isError"], false, "{resp}");
        assert!(out.exists());
        std::fs::remove_file(&out).ok();
    }

    #[test]
    fn errors_for_unknown_method_and_tool() {
        let s = server();
        let resp = s.handle(&json!({"jsonrpc": "2.0", "id": 9, "method": "nope"})).unwrap();
        assert_eq!(resp["error"]["code"], -32601);
        let resp = s.handle(&json!({
            "jsonrpc": "2.0", "id": 10, "method": "tools/call",
            "params": {"name": "nope_tool", "arguments": {}},
        })).unwrap();
        assert_eq!(resp["error"]["code"], -32602);
        // Notifications get no response.
        assert!(s.handle(&json!({"jsonrpc": "2.0", "method": "notifications/initialized"})).is_none());
    }
}
