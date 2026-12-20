//! Writer for the `.lnl` scene format.

use crate::scene::SceneFile;
use std::fmt::Write as _;

/// Serializes a [`SceneFile`] to `.lnl` text.
pub fn write(scene: &SceneFile) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "# lanela scene file");
    let _ = writeln!(out, "scene \"{}\"\n", scene.name);

    for obj in &scene.objects {
        let _ = writeln!(out, "object \"{}\" {{", obj.name);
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
            let _ = writeln!(out, "  tag \"{}\"", tag);
        }
        if let Some(c) = obj.color {
            let [r, g, b, _a] = c.to_rgba8();
            let _ = writeln!(out, "  color 0x{:02X}{:02X}{:02X}", r, g, b);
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
}
