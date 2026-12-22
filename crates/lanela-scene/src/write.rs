//! Writer for the `.lnl` scene format.

use crate::scene::SceneFile;
use std::fmt::Write as _;

/// Escapes a string for inclusion inside `.lnl` quotes. The parser's
/// `unescape` reverses this exactly, so names/tags roundtrip faithfully.
fn escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            other => out.push(other),
        }
    }
    out
}

/// Serializes a [`SceneFile`] to `.lnl` text.
pub fn write(scene: &SceneFile) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "# lanela scene file");
    let _ = writeln!(out, "scene \"{}\"\n", escape(&scene.name));

    for obj in &scene.objects {
        let _ = writeln!(out, "object \"{}\" {{", escape(&obj.name));
        let _ = writeln!(out, "  position {} {} {}", obj.position.x, obj.position.y, obj.position.z);
        let _ = writeln!(out, "  rotation {} {} {}", obj.rotation.x, obj.rotation.y, obj.rotation.z);
        let _ = writeln!(out, "  scale {} {} {}", obj.scale.x, obj.scale.y, obj.scale.z);
        if let Some(id) = obj.sprite {
            let _ = writeln!(out, "  sprite {}", id);
        }
        if let Some(id) = obj.mesh {
            let _ = writeln!(out, "  mesh {}", id);
        }
        if let Some(id) = obj.material {
            let _ = writeln!(out, "  material {}", id);
        }
        let _ = writeln!(out, "  visible {}", obj.visible);
        for tag in &obj.tags {
            let _ = writeln!(out, "  tag \"{}\"", escape(tag));
        }
        if let Some(c) = obj.color {
            let [r, g, b, a] = c.to_rgba8();
            if a == 255 {
                let _ = writeln!(out, "  color 0x{:02X}{:02X}{:02X}", r, g, b);
            } else {
                // 0xAARRGGBB preserves alpha through a roundtrip.
                let _ = writeln!(out, "  color 0x{:02X}{:02X}{:02X}{:02X}", a, r, g, b);
            }
        }
        let _ = writeln!(out, "}}\n");
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parse::parse;
    use crate::scene::ObjectDef;
    use lanela_math::Vec3;

    #[test]
    fn write_parse_roundtrip() {
        let mut scene = SceneFile::default();
        scene.name = "Roundtrip".into();
        let mut obj = ObjectDef::new("Thing");
        obj.position = Vec3::new(1.5, -2.0, 3.0);
        obj.sprite = Some(9);
        obj.visible = false;
        obj.tags.push("solid".into());
        scene.objects.push(obj);

        let text = write(&scene);
        let parsed = parse(&text).unwrap();
        assert_eq!(parsed.name, "Roundtrip");
        assert_eq!(parsed.objects.len(), 1);
        assert_eq!(parsed.objects[0].position, Vec3::new(1.5, -2.0, 3.0));
        assert_eq!(parsed.objects[0].sprite, Some(9));
        assert!(!parsed.objects[0].visible);
        assert_eq!(parsed.objects[0].tags, vec!["solid"]);
    }

    #[test]
    fn thai_text_roundtrips() {
        // UTF-8 Thai names/tags work end-to-end (latest-version support).
        let mut scene = SceneFile::default();
        scene.name = "ร้านกาแฟ".into();
        scene.objects.push(
            ObjectDef::new("ผู้เล่น")
                .with_position(10.0, 20.0, 0.0)
                .with_sprite(1)
                .with_tag("ฮีโร่")
                .with_tag("สวัสดีครับ"),
        );
        let parsed = parse(&write(&scene)).unwrap();
        assert_eq!(parsed, scene);
    }

    #[test]
    fn write_parse_roundtrip_all_properties() {
        use lanela_math::Color;
        let mut scene = SceneFile::default();
        scene.name = "Room #3 \"west\"".into();
        let obj = ObjectDef::new("Player \\ Hero")
            .with_position(1.5, -2.0, 3.25)
            .with_rotation(0.1, 0.2, 0.3)
            .with_scale(2.0, 1.0, 1.0)
            .with_sprite(9)
            .with_mesh(7)
            .with_material(5)
            .with_visible(false)
            .with_tag("hero")
            .with_tag("a#b")
            .with_color(Color::rgba8(255, 128, 0, 128));
        scene.objects.push(obj);

        let parsed = parse(&write(&scene)).unwrap();
        assert_eq!(parsed, scene);
    }
}
