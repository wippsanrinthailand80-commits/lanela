//! Wavefront OBJ import: bring models made in other tools (Blender,
//! Maya, …) into lanela as indexed [`Mesh`]es.
//!
//! Supports the common subset: `v` positions, `vt` texture coordinates,
//! `vn` normals, and `f` faces with 3+ corners (fan-triangulated) in
//! `v`, `v/vt`, `v//vn` and `v/vt/vn` forms, including negative
//! (relative) indices. `o`/`g` set the mesh name; material directives
//! (`mtllib`, `usemtl`) are accepted and ignored — assign a lanela
//! `Material` by id in your scene instead. Faces sharing a
//! position/uv/normal triple share a vertex; when the file has no
//! normals, smooth normals are computed from the triangles.

use crate::mesh::{Mesh, Vertex};
use lanela_math::{Color, Vec2, Vec3};
use std::collections::HashMap;

/// Errors produced while parsing an OBJ file.
#[derive(Clone, Debug, PartialEq)]
pub enum ObjError {
    /// IO while reading from disk.
    Io(String),
    /// A line that does not match the expected directive shape.
    InvalidLine(usize, String),
    /// A face index that is zero or resolves outside its array.
    IndexOutOfRange(usize, i32),
}

impl std::fmt::Display for ObjError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ObjError::Io(msg) => write!(f, "OBJ file error: {msg}"),
            ObjError::InvalidLine(line, text) => write!(f, "line {line}: invalid OBJ line '{text}'"),
            ObjError::IndexOutOfRange(line, idx) => write!(f, "line {line}: vertex index {idx} out of range"),
        }
    }
}

impl std::error::Error for ObjError {}

type Corner = (i32, i32, i32); // resolved (position, uv, normal), -1 = absent

fn resolve_index(idx: i32, count: usize, line: usize) -> Result<usize, ObjError> {
    if idx == 0 {
        return Err(ObjError::IndexOutOfRange(line, idx));
    }
    let resolved = if idx > 0 { idx as i64 - 1 } else { count as i64 + idx as i64 };
    if resolved < 0 || resolved as usize >= count {
        return Err(ObjError::IndexOutOfRange(line, idx));
    }
    Ok(resolved as usize)
}

fn parse_corner(
    token: &str,
    positions: usize,
    uvs: usize,
    normals: usize,
    line: usize,
) -> Result<Corner, ObjError> {
    let bad = || ObjError::InvalidLine(line, token.to_string());
    let mut parts = token.split('/');
    let p: i32 = parts.next().ok_or_else(bad)?.parse().map_err(|_| bad())?;
    let t: Option<i32> = match parts.next() {
        Some("") | None => None,
        Some(s) => Some(s.parse().map_err(|_| bad())?),
    };
    let n: Option<i32> = match parts.next() {
        Some("") | None => None,
        Some(s) => Some(s.parse().map_err(|_| bad())?),
    };
    if parts.next().is_some() {
        return Err(bad());
    }
    Ok((
        resolve_index(p, positions, line)? as i32,
        match t {
            Some(t) => resolve_index(t, uvs, line)? as i32,
            None => -1,
        },
        match n {
            Some(n) => resolve_index(n, normals, line)? as i32,
            None => -1,
        },
    ))
}

fn numbers<'a>(line: &'a str, count: usize, line_no: usize) -> Result<Vec<f32>, ObjError> {
    let mut out = Vec::with_capacity(count);
    let mut it = line.split_whitespace();
    for _ in 0..count {
        let tok = it.next().ok_or_else(|| ObjError::InvalidLine(line_no, line.to_string()))?;
        out.push(tok.parse::<f32>().map_err(|_| ObjError::InvalidLine(line_no, line.to_string()))?);
    }
    Ok(out)
}

/// Parses OBJ text into an indexed [`Mesh`].
pub fn parse_obj(text: &str) -> Result<Mesh, ObjError> {
    let mut positions: Vec<Vec3> = Vec::new();
    let mut uvs: Vec<Vec2> = Vec::new();
    let mut normals: Vec<Vec3> = Vec::new();
    let mut mesh = Mesh::new("obj");
    let mut dedup: HashMap<Corner, u32> = HashMap::new();
    let mut name_set = false;
    let mut any_normals = false;

    for (line_idx, raw) in text.lines().enumerate() {
        let line_no = line_idx + 1;
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (directive, rest) = match line.split_once(char::is_whitespace) {
            Some((d, r)) => (d, r.trim()),
            None => (line, ""),
        };
        match directive {
            "v" => {
                let n = numbers(rest, 3, line_no)?;
                positions.push(Vec3::new(n[0], n[1], n[2]));
            }
            "vt" => {
                let n = numbers(rest, 2, line_no)?;
                uvs.push(Vec2::new(n[0], n[1]));
            }
            "vn" => {
                let n = numbers(rest, 3, line_no)?;
                normals.push(Vec3::new(n[0], n[1], n[2]));
                any_normals = true;
            }
            "o" | "g" => {
                if !name_set && !rest.is_empty() {
                    mesh.name = rest.to_string();
                    name_set = true;
                }
            }
            "f" => {
                let tokens: Vec<&str> = rest.split_whitespace().collect();
                if tokens.len() < 3 {
                    return Err(ObjError::InvalidLine(line_no, line.to_string()));
                }
                let mut corners = Vec::with_capacity(tokens.len());
                for tok in &tokens {
                    corners.push(parse_corner(tok, positions.len(), uvs.len(), normals.len(), line_no)?);
                }
                // Fan-triangulate: (0,1,2), (0,2,3), …
                for i in 1..corners.len() - 1 {
                    for corner in [corners[0], corners[i], corners[i + 1]] {
                        let idx = *dedup.entry(corner).or_insert_with(|| {
                            let vertex = Vertex {
                                position: positions[corner.0 as usize],
                                uv: if corner.1 >= 0 { uvs[corner.1 as usize] } else { Vec2::ZERO },
                                normal: if corner.2 >= 0 { normals[corner.2 as usize] } else { Vec3::ZERO },
                                color: Color::WHITE,
                            };
                            mesh.vertices.push(vertex);
                            (mesh.vertices.len() - 1) as u32
                        });
                        mesh.indices.push(idx);
                    }
                }
            }
            // mtllib / usemtl / s / anything else: accepted, ignored.
            _ => {}
        }
    }

    if !any_normals {
        mesh.compute_normals();
    }
    Ok(mesh)
}

/// Loads a mesh from an OBJ file on disk.
pub fn load_obj(path: &std::path::Path) -> Result<Mesh, ObjError> {
    let text = std::fs::read_to_string(path).map_err(|e| ObjError::Io(e.to_string()))?;
    parse_obj(&text)
}

impl Mesh {
    /// Parses a mesh from OBJ text (see the [`obj`] module).
    pub fn parse_obj(text: &str) -> Result<Mesh, ObjError> {
        parse_obj(text)
    }

    /// Loads a mesh from an OBJ file on disk.
    pub fn load_obj(path: &std::path::Path) -> Result<Mesh, ObjError> {
        load_obj(path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CUBE: &str = r#"
o Cube
v -0.5 -0.5 -0.5
v  0.5 -0.5 -0.5
v  0.5  0.5 -0.5
v -0.5  0.5 -0.5
v -0.5 -0.5  0.5
v  0.5 -0.5  0.5
v  0.5  0.5  0.5
v -0.5  0.5  0.5
vt 0 0
vt 1 0
vt 1 1
vt 0 1
vn 0 0 -1
vn 0 0 1
f 1/1/1 2/2/1 3/3/1 4/4/1
f 5/1/2 6/2/2 7/3/2 8/4/2
"#;

    #[test]
    fn parses_quad_faces_with_uv_and_normals() {
        let mesh = Mesh::parse_obj(CUBE).unwrap();
        assert_eq!(mesh.name, "Cube");
        // Two quad faces -> 4 triangles.
        assert_eq!(mesh.triangle_count(), 4);
        // 8 unique (v,vt,vn) corners across the two faces.
        assert_eq!(mesh.vertices.len(), 8);
        assert_eq!(mesh.vertices[0].normal, Vec3::new(0.0, 0.0, -1.0));
        assert_eq!(mesh.vertices[0].uv, Vec2::ZERO);
    }

    #[test]
    fn computes_normals_when_file_has_none() {
        let mesh = Mesh::parse_obj("v 0 0 0\nv 1 0 0\nv 0 0 1\nf 1 2 3\n").unwrap();
        assert_eq!(mesh.triangle_count(), 1);
        for v in &mesh.vertices {
            assert!((v.normal.length() - 1.0).abs() < 1e-6);
            assert!(v.normal.y.abs() > 0.99);
        }
    }

    #[test]
    fn supports_negative_indices() {
        let mesh = Mesh::parse_obj("v 0 0 0\nv 1 0 0\nv 0 1 0\nf -3 -2 -1\n").unwrap();
        assert_eq!(mesh.triangle_count(), 1);
        assert_eq!(mesh.vertices[0].position, Vec3::ZERO);
    }

    #[test]
    fn errors_carry_line_numbers() {
        assert_eq!(
            Mesh::parse_obj("v 0 0\n"),
            Err(ObjError::InvalidLine(1, "0 0".into()))
        );
        assert_eq!(
            Mesh::parse_obj("v 0 0 0\nf 1 2 9\n"),
            Err(ObjError::IndexOutOfRange(2, 2))
        );
    }
}
