//! C ABI bindings for loading `.lnl` scene files.

use lanela_scene::parse::parse;
use lanela_scene::scene::SceneFile;
use std::ffi::{c_char, c_int, c_void, CStr, CString};
use std::path::Path;

/// A loaded `.lnl` scene plus stable C strings for names and tags.
struct CApiScene {
    file: SceneFile,
    name: CString,
    object_names: Vec<CString>,
    object_tags: Vec<Vec<CString>>,
}

fn to_cstring(s: &str) -> CString {
    CString::new(s.replace('\0', "")).unwrap_or_default()
}

fn make_scene(file: SceneFile) -> *mut c_void {
    let name = to_cstring(&file.name);
    let object_names = file.objects.iter().map(|o| to_cstring(&o.name)).collect();
    let object_tags = file
        .objects
        .iter()
        .map(|o| o.tags.iter().map(|t| to_cstring(t)).collect())
        .collect();
    Box::into_raw(Box::new(CApiScene { file, name, object_names, object_tags })) as *mut c_void
}

#[inline]
fn as_scene<'a>(scene: *mut c_void) -> Option<&'a CApiScene> {
    if scene.is_null() {
        None
    } else {
        Some(unsafe { &*(scene as *mut CApiScene) })
    }
}

/// Parses `.lnl` text and returns an opaque scene handle, or null on error.
#[no_mangle]
pub extern "C" fn lanela_scene_load_text(src: *const c_char) -> *mut c_void {
    if src.is_null() {
        return std::ptr::null_mut();
    }
    let Ok(text) = unsafe { CStr::from_ptr(src) }.to_str() else {
        return std::ptr::null_mut();
    };
    match parse(text) {
        Ok(file) => make_scene(file),
        Err(_) => std::ptr::null_mut(),
    }
}

/// Loads a `.lnl` file from disk and returns an opaque scene handle, or null
/// on error.
#[no_mangle]
pub extern "C" fn lanela_scene_load_file(path: *const c_char) -> *mut c_void {
    if path.is_null() {
        return std::ptr::null_mut();
    }
    let Ok(path_str) = unsafe { CStr::from_ptr(path) }.to_str() else {
        return std::ptr::null_mut();
    };
    let Ok(text) = std::fs::read_to_string(Path::new(path_str)) else {
        return std::ptr::null_mut();
    };
    match parse(&text) {
        Ok(file) => make_scene(file),
        Err(_) => std::ptr::null_mut(),
    }
}

/// Destroys a scene created by [`lanela_scene_load_text`] or
/// [`lanela_scene_load_file`].
#[no_mangle]
pub extern "C" fn lanela_scene_destroy(scene: *mut c_void) {
    if !scene.is_null() {
        unsafe { drop(Box::from_raw(scene as *mut CApiScene)) };
    }
}

/// Returns the scene name (valid while the scene handle is alive).
#[no_mangle]
pub extern "C" fn lanela_scene_name(scene: *mut c_void) -> *const c_char {
    as_scene(scene).map(|s| s.name.as_ptr()).unwrap_or(std::ptr::null())
}

/// Returns the number of objects in the scene.
#[no_mangle]
pub extern "C" fn lanela_scene_object_count(scene: *mut c_void) -> u32 {
    as_scene(scene).map(|s| s.file.objects.len() as u32).unwrap_or(0)
}

/// Returns object `index`'s name, or null if out of range.
#[no_mangle]
pub extern "C" fn lanela_scene_object_name(scene: *mut c_void, index: u32) -> *const c_char {
    as_scene(scene)
        .and_then(|s| s.object_names.get(index as usize))
        .map(|n| n.as_ptr())
        .unwrap_or(std::ptr::null())
}

/// Finds an object by name. Returns its index, or -1 if not found.
#[no_mangle]
pub extern "C" fn lanela_scene_find(scene: *mut c_void, name: *const c_char) -> c_int {
    let Some(s) = as_scene(scene) else { return -1 };
    if name.is_null() {
        return -1;
    }
    let Ok(name) = unsafe { CStr::from_ptr(name) }.to_str() else {
        return -1;
    };
    s.file
        .objects
        .iter()
        .position(|o| o.name == name)
        .map(|i| i as c_int)
        .unwrap_or(-1)
}

/// Writes object `index`'s position (3 floats) to `out`. Returns 1 on success.
#[no_mangle]
pub extern "C" fn lanela_scene_object_position(
    scene: *mut c_void,
    index: u32,
    out: *mut f32,
) -> c_int {
    let Some(s) = as_scene(scene) else { return 0 };
    let Some(obj) = s.file.objects.get(index as usize) else { return 0 };
    if out.is_null() {
        return 0;
    }
    unsafe {
        *out = obj.position.x;
        *out.add(1) = obj.position.y;
        *out.add(2) = obj.position.z;
    }
    1
}

/// Writes object `index`'s rotation (3 floats, Euler radians) to `out`.
#[no_mangle]
pub extern "C" fn lanela_scene_object_rotation(
    scene: *mut c_void,
    index: u32,
    out: *mut f32,
) -> c_int {
    let Some(s) = as_scene(scene) else { return 0 };
    let Some(obj) = s.file.objects.get(index as usize) else { return 0 };
    if out.is_null() {
        return 0;
    }
    unsafe {
        *out = obj.rotation.x;
        *out.add(1) = obj.rotation.y;
        *out.add(2) = obj.rotation.z;
    }
    1
}

/// Writes object `index`'s scale (3 floats) to `out`.
#[no_mangle]
pub extern "C" fn lanela_scene_object_scale(
    scene: *mut c_void,
    index: u32,
    out: *mut f32,
) -> c_int {
    let Some(s) = as_scene(scene) else { return 0 };
    let Some(obj) = s.file.objects.get(index as usize) else { return 0 };
    if out.is_null() {
        return 0;
    }
    unsafe {
        *out = obj.scale.x;
        *out.add(1) = obj.scale.y;
        *out.add(2) = obj.scale.z;
    }
    1
}

/// Returns object `index`'s sprite id, or 0 if it has none / is invalid.
#[no_mangle]
pub extern "C" fn lanela_scene_object_sprite(scene: *mut c_void, index: u32) -> u64 {
    as_scene(scene)
        .and_then(|s| s.file.objects.get(index as usize))
        .and_then(|o| o.sprite)
        .unwrap_or(0)
}

/// Returns object `index`'s mesh id, or 0 if it has none / is invalid.
#[no_mangle]
pub extern "C" fn lanela_scene_object_mesh(scene: *mut c_void, index: u32) -> u64 {
    as_scene(scene)
        .and_then(|s| s.file.objects.get(index as usize))
        .and_then(|o| o.mesh)
        .unwrap_or(0)
}

/// Returns object `index`'s material id, or 0 if it has none / is invalid.
#[no_mangle]
pub extern "C" fn lanela_scene_object_material(scene: *mut c_void, index: u32) -> u64 {
    as_scene(scene)
        .and_then(|s| s.file.objects.get(index as usize))
        .and_then(|o| o.material)
        .unwrap_or(0)
}

/// Returns 1 if object `index` is visible, 0 otherwise.
#[no_mangle]
pub extern "C" fn lanela_scene_object_visible(scene: *mut c_void, index: u32) -> c_int {
    as_scene(scene)
        .and_then(|s| s.file.objects.get(index as usize))
        .map(|o| o.visible as c_int)
        .unwrap_or(0)
}

/// Writes object `index`'s RGB color to `out` (3 floats). Returns 1 if the
/// object defines a color, 0 otherwise.
#[no_mangle]
pub extern "C" fn lanela_scene_object_color(
    scene: *mut c_void,
    index: u32,
    out: *mut f32,
) -> c_int {
    let Some(s) = as_scene(scene) else { return 0 };
    let Some(obj) = s.file.objects.get(index as usize) else { return 0 };
    let Some(c) = obj.color else { return 0 };
    if out.is_null() {
        return 0;
    }
    unsafe {
        *out = c.r;
        *out.add(1) = c.g;
        *out.add(2) = c.b;
    }
    1
}

/// Returns the number of tags on object `index`.
#[no_mangle]
pub extern "C" fn lanela_scene_object_tag_count(scene: *mut c_void, index: u32) -> u32 {
    as_scene(scene)
        .and_then(|s| s.object_tags.get(index as usize))
        .map(|t| t.len() as u32)
        .unwrap_or(0)
}

/// Returns tag `tag_index` of object `index`, or null if out of range.
#[no_mangle]
pub extern "C" fn lanela_scene_object_tag(
    scene: *mut c_void,
    index: u32,
    tag_index: u32,
) -> *const c_char {
    as_scene(scene)
        .and_then(|s| s.object_tags.get(index as usize))
        .and_then(|tags| tags.get(tag_index as usize))
        .map(|t| t.as_ptr())
        .unwrap_or(std::ptr::null())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scene_ffi_queries() {
        let src = CString::new(
            r#"scene "T" object "A" { position 1 2 3 sprite 4 mesh 5 tag "x" tag "y" color 0xFF0000 } object "B" { visible false }"#,
        )
        .unwrap();
        let scene = lanela_scene_load_text(src.as_ptr());
        assert!(!scene.is_null());

        let name = unsafe { CStr::from_ptr(lanela_scene_name(scene)) }.to_str().unwrap();
        assert_eq!(name, "T");
        assert_eq!(lanela_scene_object_count(scene), 2);

        let obj_name = unsafe { CStr::from_ptr(lanela_scene_object_name(scene, 0)) }.to_str().unwrap();
        assert_eq!(obj_name, "A");

        let query = CString::new("A").unwrap();
        assert_eq!(lanela_scene_find(scene, query.as_ptr()), 0);
        let missing = CString::new("Nope").unwrap();
        assert_eq!(lanela_scene_find(scene, missing.as_ptr()), -1);

        let mut pos = [0f32; 3];
        assert_eq!(lanela_scene_object_position(scene, 0, pos.as_mut_ptr()), 1);
        assert_eq!(pos, [1.0, 2.0, 3.0]);
        assert_eq!(lanela_scene_object_sprite(scene, 0), 4);
        assert_eq!(lanela_scene_object_mesh(scene, 0), 5);
        assert_eq!(lanela_scene_object_visible(scene, 0), 1);
        assert_eq!(lanela_scene_object_visible(scene, 1), 0);

        let mut col = [0f32; 3];
        assert_eq!(lanela_scene_object_color(scene, 0, col.as_mut_ptr()), 1);
        assert!((col[0] - 1.0).abs() < 1e-6 && col[1] == 0.0 && col[2] == 0.0);

        assert_eq!(lanela_scene_object_tag_count(scene, 0), 2);
        let tag = unsafe { CStr::from_ptr(lanela_scene_object_tag(scene, 0, 1)) }.to_str().unwrap();
        assert_eq!(tag, "y");

        assert!(lanela_scene_load_text(std::ptr::null()).is_null());
        lanela_scene_destroy(scene);
    }
}