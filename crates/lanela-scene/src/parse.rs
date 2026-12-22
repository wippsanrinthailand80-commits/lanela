//! Parser for the `.lnl` scene format.

use crate::scene::{ObjectDef, SceneFile};
use lanela_math::Color;

/// Errors produced while parsing a `.lnl` file.
#[derive(Clone, Debug, PartialEq)]
pub enum ParseError {
    UnexpectedToken(usize, String),
    MissingBrace,
    InvalidNumber(usize, String),
    InvalidBool(usize, String),
    UnterminatedString(usize),
    MissingName(usize),
    TrailingContent(String),
}

impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ParseError::UnexpectedToken(line, tok) => write!(f, "line {}: unexpected token '{}'", line, tok),
            ParseError::MissingBrace => write!(f, "missing closing brace"),
            ParseError::InvalidNumber(line, s) => write!(f, "line {}: invalid number '{}'", line, s),
            ParseError::InvalidBool(line, s) => write!(f, "line {}: invalid boolean '{}' (expected true/false)", line, s),
            ParseError::UnterminatedString(line) => write!(f, "line {}: unterminated string", line),
            ParseError::MissingName(line) => write!(f, "line {}: missing name", line),
            ParseError::TrailingContent(s) => write!(f, "trailing content: '{}'", s),
        }
    }
}

impl std::error::Error for ParseError {}

/// A token with its source line number.
#[derive(Clone, Debug)]
struct Token {
    text: String,
    line: usize,
}

/// Tokenizes `.lnl` text. Braces are always separate tokens.
///
/// `#` starts a comment only outside a quoted string, so names like
/// `"Room #3"` survive intact. Inside a string, `\"` and `\\` are kept as
/// two characters in the token and unescaped later by [`next_string`]; a
/// string still open at end of input is an error.
fn tokenize(input: &str) -> Result<Vec<Token>, ParseError> {
    let mut tokens = Vec::new();
    let mut in_quotes = false;
    let mut quote_line = 1usize;
    for (line_idx, raw) in input.lines().enumerate() {
        let line_no = line_idx + 1;
        let chars: Vec<char> = raw.chars().collect();
        let mut i = 0;
        let mut current = String::new();
        while i < chars.len() {
            let c = chars[i];
            // Escaped quote/backslash inside a string: keep both characters
            // (next_string unescapes) and do not toggle the quote state.
            if in_quotes
                && c == '\\'
                && i + 1 < chars.len()
                && (chars[i + 1] == '"' || chars[i + 1] == '\\')
            {
                current.push(c);
                current.push(chars[i + 1]);
                i += 2;
                continue;
            }
            if c == '"' {
                if !in_quotes {
                    quote_line = line_no;
                }
                current.push(c);
                in_quotes = !in_quotes;
                i += 1;
                continue;
            }
            if !in_quotes && c == '#' {
                break; // comment runs to end of line
            }
            if !in_quotes && (c == '{' || c == '}') {
                if !current.is_empty() {
                    tokens.push(Token { text: std::mem::take(&mut current), line: line_no });
                }
                tokens.push(Token { text: c.to_string(), line: line_no });
                i += 1;
                continue;
            }
            if !in_quotes && c.is_whitespace() {
                if !current.is_empty() {
                    tokens.push(Token { text: std::mem::take(&mut current), line: line_no });
                }
                i += 1;
                continue;
            }
            current.push(c);
            i += 1;
        }
        if !current.is_empty() {
            tokens.push(Token { text: current, line: line_no });
        }
    }
    if in_quotes {
        return Err(ParseError::UnterminatedString(quote_line));
    }
    Ok(tokens)
}

/// Parses `.lnl` text into a [`SceneFile`].
pub fn parse(input: &str) -> Result<SceneFile, ParseError> {
    let tokens = tokenize(input)?;
    let mut pos = 0;
    let mut scene = SceneFile::default();

    // Optional `scene "name"` or `scene name`.
    if tokens.get(pos).map(|t| t.text.as_str()) == Some("scene") {
        pos += 1;
        let name = next_string(&tokens, &mut pos)?;
        scene.name = name;
    }

    while pos < tokens.len() {
        if tokens[pos].text == "object" {
            pos += 1;
            let name = next_string(&tokens, &mut pos)?;
            let mut obj = ObjectDef::new(&name);

            if tokens.get(pos).map(|t| t.text.as_str()) != Some("{") {
                return Err(ParseError::MissingBrace);
            }
            pos += 1;

            loop {
                if pos >= tokens.len() {
                    return Err(ParseError::MissingBrace);
                }
                if tokens[pos].text == "}" {
                    pos += 1;
                    break;
                }
                let key_tok = tokens[pos].clone();
                pos += 1;
                let key = key_tok.text.as_str();
                match key {
                    "position" | "rotation" | "scale" => {
                        let v = parse_vec3(&tokens, &mut pos)?;
                        match key {
                            "position" => obj.position = v,
                            "rotation" => obj.rotation = v,
                            "scale" => obj.scale = v,
                            _ => unreachable!(),
                        }
                    }
                    "sprite" => obj.sprite = Some(parse_u64(&tokens, &mut pos)?),
                    "mesh" => obj.mesh = Some(parse_u64(&tokens, &mut pos)?),
                    "material" => obj.material = Some(parse_u64(&tokens, &mut pos)?),
                    "visible" => obj.visible = parse_bool(&tokens, &mut pos)?,
                    "tag" => obj.tags.push(next_string(&tokens, &mut pos)?),
                    "color" => obj.color = Some(parse_color(&tokens, &mut pos)?),
                    _ => return Err(ParseError::UnexpectedToken(key_tok.line, key.to_string())),
                }
            }
            scene.objects.push(obj);
        } else {
            return Err(ParseError::UnexpectedToken(tokens[pos].line, tokens[pos].text.clone()));
        }
    }

    Ok(scene)
}

/// Line number reported for errors at end of input: the last token's line.
fn eof_line(tokens: &[Token]) -> usize {
    tokens.last().map(|t| t.line).unwrap_or(1)
}

fn next_string(tokens: &[Token], pos: &mut usize) -> Result<String, ParseError> {
    let tok = tokens.get(*pos).ok_or(ParseError::MissingName(eof_line(tokens)))?;
    *pos += 1;
    let s = &tok.text;
    if s.len() >= 2 && s.starts_with('"') && s.ends_with('"') {
        Ok(unescape(&s[1..s.len() - 1]))
    } else {
        Ok(s.clone())
    }
}

/// Resolves the escapes the writer emits inside quoted strings:
/// `\"` → `"`, `\\` → `\`, `\n` → newline. Other backslashes stay literal.
fn unescape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('"') => out.push('"'),
                Some('\\') => out.push('\\'),
                Some('n') => out.push('\n'),
                Some(other) => {
                    out.push('\\');
                    out.push(other);
                }
                None => out.push('\\'),
            }
        } else {
            out.push(c);
        }
    }
    out
}

fn parse_vec3(tokens: &[Token], pos: &mut usize) -> Result<lanela_math::Vec3, ParseError> {
    let x = parse_f32(tokens, pos)?;
    let y = parse_f32(tokens, pos)?;
    let z = parse_f32(tokens, pos)?;
    Ok(lanela_math::Vec3::new(x, y, z))
}

fn parse_f32(tokens: &[Token], pos: &mut usize) -> Result<f32, ParseError> {
    let tok = tokens.get(*pos).ok_or(ParseError::InvalidNumber(eof_line(tokens), String::new()))?;
    *pos += 1;
    tok.text.parse::<f32>().map_err(|_| ParseError::InvalidNumber(tok.line, tok.text.clone()))
}

fn parse_u64(tokens: &[Token], pos: &mut usize) -> Result<u64, ParseError> {
    let tok = tokens.get(*pos).ok_or(ParseError::MissingName(eof_line(tokens)))?;
    *pos += 1;
    tok.text.parse::<u64>().map_err(|_| ParseError::InvalidNumber(tok.line, tok.text.clone()))
}

fn parse_bool(tokens: &[Token], pos: &mut usize) -> Result<bool, ParseError> {
    let tok = tokens.get(*pos).ok_or(ParseError::MissingName(eof_line(tokens)))?;
    *pos += 1;
    match tok.text.as_str() {
        "true" => Ok(true),
        "false" => Ok(false),
        _ => Err(ParseError::InvalidBool(tok.line, tok.text.clone())),
    }
}

fn parse_color(tokens: &[Token], pos: &mut usize) -> Result<Color, ParseError> {
    let tok = tokens.get(*pos).ok_or(ParseError::MissingName(eof_line(tokens)))?;
    *pos += 1;
    if let Some(hex) = tok.text.strip_prefix("0x") {
        // 0xRRGGBB (opaque) or 0xAARRGGBB (explicit alpha) — the writer
        // emits the 8-digit form whenever alpha is not fully opaque.
        let v = u32::from_str_radix(hex, 16).map_err(|_| ParseError::InvalidNumber(tok.line, tok.text.clone()))?;
        match hex.len() {
            6 => Ok(Color::from_hex(v)),
            8 => Ok(Color::rgba8(
                ((v >> 16) & 0xFF) as u8,
                ((v >> 8) & 0xFF) as u8,
                (v & 0xFF) as u8,
                ((v >> 24) & 0xFF) as u8,
            )),
            _ => Err(ParseError::InvalidNumber(tok.line, tok.text.clone())),
        }
    } else {
        // Three floats, starting with the already-consumed token.
        let r = tok.text.parse::<f32>().map_err(|_| ParseError::InvalidNumber(tok.line, tok.text.clone()))?;
        let g = parse_f32(tokens, pos)?;
        let b = parse_f32(tokens, pos)?;
        Ok(Color::rgb(r, g, b))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lanela_math::Vec3;

    #[test]
    fn parse_basic_scene() {
        let src = r#"
# comment
scene "Test Scene"
object "Player" {
  position 1 2 3
  rotation 0 0 0.5
  scale 2 2 2
  sprite 42
  visible true
  tag "hero"
}
"#;
        let scene = parse(src).unwrap();
        assert_eq!(scene.name, "Test Scene");
        assert_eq!(scene.objects.len(), 1);
        let p = &scene.objects[0];
        assert_eq!(p.name, "Player");
        assert_eq!(p.position, Vec3::new(1.0, 2.0, 3.0));
        assert_eq!(p.scale, Vec3::splat(2.0));
        assert_eq!(p.sprite, Some(42));
        assert!(p.visible);
        assert_eq!(p.tags, vec!["hero"]);
    }

    #[test]
    fn parse_multiple_objects() {
        let src = r#"
scene "Multi"
object "A" { position 0 0 0 visible false }
object "B" { mesh 7 color 0xFF8000 }
"#;
        let scene = parse(src).unwrap();
        assert_eq!(scene.objects.len(), 2);
        assert!(!scene.objects[0].visible);
        assert_eq!(scene.objects[1].mesh, Some(7));
        assert!(scene.objects[1].color.is_some());
    }

    #[test]
    fn hash_inside_quotes_is_not_a_comment() {
        let src = "scene \"Room #3\" object \"A#B\" { tag \"x#y\" } # real comment\n";
        let scene = parse(src).unwrap();
        assert_eq!(scene.name, "Room #3");
        assert_eq!(scene.objects[0].name, "A#B");
        assert_eq!(scene.objects[0].tags, vec!["x#y"]);
    }

    #[test]
    fn escaped_quotes_in_strings() {
        let src = r#"scene "S" object "Say \"hi\" \\ ok" { }"#;
        let scene = parse(src).unwrap();
        assert_eq!(scene.objects[0].name, "Say \"hi\" \\ ok");
    }

    #[test]
    fn unterminated_string_errors() {
        assert_eq!(parse("scene \"oops"), Err(ParseError::UnterminatedString(1)));
    }

    #[test]
    fn color_hex_with_alpha() {
        let src = r#"scene "S" object "A" { color 0x80FF0000 } object "B" { color 0xFF8000 }"#;
        let scene = parse(src).unwrap();
        let a = scene.objects[0].color.unwrap();
        assert_eq!(a.to_rgba8(), [255, 0, 0, 128]);
        let b = scene.objects[1].color.unwrap();
        assert_eq!(b.to_rgba8(), [255, 128, 0, 255]);
    }

    #[test]
    fn invalid_bool_is_its_own_error() {
        let src = "scene \"x\"\nobject \"A\" { visible yes }\n";
        assert_eq!(parse(src), Err(ParseError::InvalidBool(2, "yes".into())));
    }

    #[test]
    fn invalid_number_errors() {
        let src = "scene \"x\"\nobject \"A\" { position a b c }\n";
        assert!(parse(src).is_err());
    }
}
