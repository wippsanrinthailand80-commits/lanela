//! Input handling: keyboard, mouse and gamepad state.

use lanela_math::Vec2;
use std::collections::{HashMap, HashSet};

/// A keyboard key.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Key {
    Unknown,
    Escape,
    Tab,
    Enter,
    Backspace,
    Delete,
    Left,
    Right,
    Up,
    Down,
    Home,
    End,
    PageUp,
    PageDown,
    Space,
    A, B, C, D, E, F, G, H, I, J, K, L, M,
    N, O, P, Q, R, S, T, U, V, W, X, Y, Z,
    Zero, One, Two, Three, Four, Five,
    Six, Seven, Eight, Nine,
    F1, F2, F3, F4, F5, F6,
    F7, F8, F9, F10, F11, F12,
}

impl Key {
    pub fn from_char(c: char) -> Option<Key> {
        match c {
            'a' => Some(Key::A), 'b' => Some(Key::B), 'c' => Some(Key::C),
            'd' => Some(Key::D), 'e' => Some(Key::E), 'f' => Some(Key::F),
            'g' => Some(Key::G), 'h' => Some(Key::H), 'i' => Some(Key::I),
            'j' => Some(Key::J), 'k' => Some(Key::K), 'l' => Some(Key::L),
            'm' => Some(Key::M), 'n' => Some(Key::N), 'o' => Some(Key::O),
            'p' => Some(Key::P), 'q' => Some(Key::Q), 'r' => Some(Key::R),
            's' => Some(Key::S), 't' => Some(Key::T), 'u' => Some(Key::U),
            'v' => Some(Key::V), 'w' => Some(Key::W), 'x' => Some(Key::X),
            'y' => Some(Key::Y), 'z' => Some(Key::Z),
            'A' => Some(Key::A), 'B' => Some(Key::B), 'C' => Some(Key::C),
            'D' => Some(Key::D), 'E' => Some(Key::E), 'F' => Some(Key::F),
            'G' => Some(Key::G), 'H' => Some(Key::H), 'I' => Some(Key::I),
            'J' => Some(Key::J), 'K' => Some(Key::K), 'L' => Some(Key::L),
            'M' => Some(Key::M), 'N' => Some(Key::N), 'O' => Some(Key::O),
            'P' => Some(Key::P), 'Q' => Some(Key::Q), 'R' => Some(Key::R),
            'S' => Some(Key::S), 'T' => Some(Key::T), 'U' => Some(Key::U),
            'V' => Some(Key::V), 'W' => Some(Key::W), 'X' => Some(Key::X),
            'Y' => Some(Key::Y), 'Z' => Some(Key::Z),
            '0' => Some(Key::Zero), '1' => Some(Key::One), '2' => Some(Key::Two),
            '3' => Some(Key::Three), '4' => Some(Key::Four), '5' => Some(Key::Five),
            '6' => Some(Key::Six), '7' => Some(Key::Seven), '8' => Some(Key::Eight),
            '9' => Some(Key::Nine),
            ' ' => Some(Key::Space),
            '\t' => Some(Key::Tab),
            '\r' | '\n' => Some(Key::Enter),
            _ => None,
        }
    }

    pub fn character(self) -> Option<char> {
        match self {
            Key::A => Some('a'),
            Key::B => Some('b'),
            Key::C => Some('c'),
            Key::D => Some('d'),
            Key::E => Some('e'),
            Key::F => Some('f'),
            Key::G => Some('g'),
            Key::H => Some('h'),
            Key::I => Some('i'),
            Key::J => Some('j'),
            Key::K => Some('k'),
            Key::L => Some('l'),
            Key::M => Some('m'),
            Key::N => Some('n'),
            Key::O => Some('o'),
            Key::P => Some('p'),
            Key::Q => Some('q'),
            Key::R => Some('r'),
            Key::S => Some('s'),
            Key::T => Some('t'),
            Key::U => Some('u'),
            Key::V => Some('v'),
            Key::W => Some('w'),
            Key::X => Some('x'),
            Key::Y => Some('y'),
            Key::Z => Some('z'),
            Key::Zero => Some('0'),
            Key::One => Some('1'),
            Key::Two => Some('2'),
            Key::Three => Some('3'),
            Key::Four => Some('4'),
            Key::Five => Some('5'),
            Key::Six => Some('6'),
            Key::Seven => Some('7'),
            Key::Eight => Some('8'),
            Key::Nine => Some('9'),
            Key::Space => Some(' '),
            _ => None,
        }
    }
}

impl From<u8> for Key {
    fn from(v: u8) -> Self {
        match v {
            0 => Key::A,
            1 => Key::B,
            2 => Key::C,
            3 => Key::D,
            4 => Key::E,
            5 => Key::F,
            6 => Key::G,
            7 => Key::H,
            8 => Key::I,
            9 => Key::J,
            10 => Key::K,
            11 => Key::L,
            12 => Key::M,
            13 => Key::N,
            14 => Key::O,
            15 => Key::P,
            16 => Key::Q,
            17 => Key::R,
            18 => Key::S,
            19 => Key::T,
            20 => Key::U,
            21 => Key::V,
            22 => Key::W,
            23 => Key::X,
            24 => Key::Y,
            25 => Key::Z,
            26 => Key::Zero,
            27 => Key::One,
            28 => Key::Two,
            29 => Key::Three,
            30 => Key::Four,
            31 => Key::Five,
            32 => Key::Six,
            33 => Key::Seven,
            34 => Key::Eight,
            35 => Key::Nine,
            _ => Key::Unknown,
        }
    }
}

/// Kinds of keyboard events.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyKind {
    Down,
    Up,
    Typed,
}

/// A keyboard event.
#[derive(Clone, Copy, Debug)]
pub struct KeyEvent {
    pub kind: KeyKind,
    pub key: Key,
    pub character: Option<char>,
}

/// Kinds of pointer events.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PointerKind {
    Moved,
    Pressed,
    Released,
    Clicked,
    Entered,
    Left,
}

/// A pointer (mouse/touch) event.
#[derive(Clone, Copy, Debug)]
pub struct PointerEvent {
    pub kind: PointerKind,
    pub position: Vec2,
    pub button: u32,
}

/// Tracks the state of input devices across frames.
#[derive(Clone, Debug, Default)]
pub struct Input {
    /// Currently held keys.
    pub keys_pressed: HashSet<Key>,
    /// Keys pressed this frame (rising edge).
    pub keys_just_pressed: HashSet<Key>,
    /// Keys released this frame (falling edge).
    pub keys_just_released: HashSet<Key>,
    /// Current pointer position.
    pub pointer_position: Vec2,
    /// Pointer delta since last frame.
    pub pointer_delta: Vec2,
    /// Currently held mouse buttons.
    pub buttons_pressed: HashSet<u32>,
    /// Buttons pressed this frame.
    pub buttons_just_pressed: HashSet<u32>,
    /// Buttons released this frame.
    pub buttons_just_released: HashSet<u32>,
    /// Scroll delta this frame.
    pub scroll: Vec2,
    /// Analog vector (e.g. virtual joystick / gamepad stick) in
    /// `[-1, 1]` per axis, screen-space (y down positive). Set by the
    /// platform layer or a UI analog-stick widget; read via
    /// [`move_vector`](Self::move_vector) together with the keys.
    pub analog: Vec2,
}

impl Input {
    pub fn new() -> Self {
        Self::default()
    }

    /// Begins a new frame: clear edge-triggered state.
    pub fn begin_frame(&mut self) {
        self.keys_just_pressed.clear();
        self.keys_just_released.clear();
        self.buttons_just_pressed.clear();
        self.buttons_just_released.clear();
        self.pointer_delta = Vec2::ZERO;
        self.scroll = Vec2::ZERO;
    }

    /// Returns true if `key` is currently held down.
    pub fn key(&self, key: Key) -> bool {
        self.keys_pressed.contains(&key)
    }

    /// Returns true if `key` was pressed this frame.
    pub fn key_down(&self, key: Key) -> bool {
        self.keys_just_pressed.contains(&key)
    }

    /// Returns true if `key` was released this frame.
    pub fn key_up(&self, key: Key) -> bool {
        self.keys_just_released.contains(&key)
    }

    /// Returns true if mouse button `button` is held down.
    pub fn button(&self, button: u32) -> bool {
        self.buttons_pressed.contains(&button)
    }

    /// Returns true if mouse button `button` was pressed this frame.
    pub fn button_down(&self, button: u32) -> bool {
        self.buttons_just_pressed.contains(&button)
    }

    /// Processes a key event from the platform layer.
    pub fn key_event(&mut self, event: KeyEvent) {
        match event.kind {
            KeyKind::Down => {
                self.keys_pressed.insert(event.key);
                self.keys_just_pressed.insert(event.key);
            }
            KeyKind::Up => {
                self.keys_pressed.remove(&event.key);
                self.keys_just_released.insert(event.key);
            }
            KeyKind::Typed => {}
        }
    }

    /// Processes a pointer event from the platform layer.
    pub fn pointer_event(&mut self, event: PointerEvent) {
        let prev = self.pointer_position;
        self.pointer_position = event.position;
        self.pointer_delta = event.position - prev;
        match event.kind {
            PointerKind::Pressed => {
                self.buttons_pressed.insert(event.button);
                self.buttons_just_pressed.insert(event.button);
            }
            PointerKind::Released => {
                self.buttons_pressed.remove(&event.button);
                self.buttons_just_released.insert(event.button);
            }
            _ => {}
        }
    }

    pub fn set_scroll(&mut self, delta: Vec2) {
        self.scroll = delta;
    }

    /// Sets the analog vector, clamped to the unit circle.
    pub fn set_analog(&mut self, value: Vec2) {
        let len = value.length();
        self.analog = if len > 1.0 { value / len } else { value };
    }

    /// Combined movement vector in `[-1, 1]` per axis (length ≤ 1):
    /// WASD/arrow keys plus the analog stick. This is the value 2D games
    /// should drive movement from — keyboard on desktop, stick on touch.
    pub fn move_vector(&self) -> Vec2 {
        let mut v = self.analog;
        if self.key(Key::Left) || self.key(Key::A) {
            v.x -= 1.0;
        }
        if self.key(Key::Right) || self.key(Key::D) {
            v.x += 1.0;
        }
        if self.key(Key::Up) || self.key(Key::W) {
            v.y -= 1.0;
        }
        if self.key(Key::Down) || self.key(Key::S) {
            v.y += 1.0;
        }
        let len = v.length();
        if len > 1.0 {
            v / len
        } else {
            v
        }
    }
}

/// A simple action mapping for games (input -> named actions).
#[derive(Clone, Debug, Default)]
pub struct ActionMap {
    actions: HashMap<String, Vec<Key>>,
}

impl ActionMap {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn bind(&mut self, action: &str, key: Key) {
        self.actions.entry(action.to_string()).or_default().push(key);
    }

    pub fn pressed(&self, input: &Input, action: &str) -> bool {
        self.actions
            .get(action)
            .map(|keys| keys.iter().any(|k| input.key_down(*k)))
            .unwrap_or(false)
    }

    pub fn held(&self, input: &Input, action: &str) -> bool {
        self.actions
            .get(action)
            .map(|keys| keys.iter().any(|k| input.key(*k)))
            .unwrap_or(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input::{KeyEvent, KeyKind};

    #[test]
    fn key_edges() {
        let mut input = Input::new();
        input.key_event(KeyEvent {
            kind: KeyKind::Down,
            key: Key::Space,
            character: Some(' '),
        });
        assert!(input.key_down(Key::Space));
        assert!(input.key(Key::Space));
        input.begin_frame();
        assert!(!input.key_down(Key::Space), "edge cleared on new frame");
        assert!(input.key(Key::Space), "key still held");

        input.key_event(KeyEvent {
            kind: KeyKind::Up,
            key: Key::Space,
            character: Some(' '),
        });
        assert!(input.key_up(Key::Space));
        assert!(!input.key(Key::Space));
    }

    #[test]
    fn action_map() {
        let mut amap = ActionMap::new();
        amap.bind("jump", Key::Space);
        let mut input = Input::new();
        input.key_event(KeyEvent {
            kind: KeyKind::Down,
            key: Key::Space,
            character: Some(' '),
        });
        assert!(amap.pressed(&input, "jump"));
        assert!(amap.held(&input, "jump"));
    }

    #[test]
    fn move_vector_merges_keys_and_analog() {
        let mut input = Input::new();
        assert_eq!(input.move_vector(), Vec2::ZERO);

        input.key_event(KeyEvent { kind: KeyKind::Down, key: Key::Right, character: None });
        input.key_event(KeyEvent { kind: KeyKind::Down, key: Key::Down, character: None });
        let v = input.move_vector();
        assert!((v.length() - 1.0).abs() < 1e-6, "diagonal normalized: {v:?}");
        assert!(v.x > 0.0 && v.y > 0.0);

        // Analog is clamped to the unit circle on the way in.
        input.set_analog(Vec2::new(3.0, 4.0));
        assert!((input.analog.length() - 1.0).abs() < 1e-6);
    }

    #[test]
    fn key_character() {
        assert_eq!(Key::A.character(), Some('a'));
        assert_eq!(Key::Space.character(), Some(' '));
        assert_eq!(Key::from_char('Z'), Some(Key::Z));
        assert_eq!(Key::from_char('5'), Some(Key::Five));
    }
}
