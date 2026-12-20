//! UI events: mouse and keyboard input dispatched to widgets.

use lanela_math::Vec2;

/// A pointer (mouse/touch) event.
#[derive(Clone, Copy, Debug)]
pub struct PointerEvent {
    pub kind: PointerKind,
    pub position: Vec2,
    pub button: u32,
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

/// A keyboard event.
#[derive(Clone, Copy, Debug)]
pub struct KeyEvent {
    pub kind: KeyKind,
    pub key: Key,
    pub character: Option<char>,
}

/// Kinds of keyboard events.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyKind {
    Down,
    Up,
    Typed,
}

/// A keyboard key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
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
            'a'..='z' => Some(Key::from(c as u8 - b'a' + Key::A as u8)),
            'A'..='Z' => Some(Key::from(c as u8 - b'A' + Key::A as u8)),
            '0'..='9' => Some(Key::from(c as u8 - b'0' + Key::Zero as u8)),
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

/// A high-level UI event produced by the canvas for a specific widget id.
#[derive(Clone, Debug)]
pub enum UiEvent {
    /// Fired when a button is clicked.
    ButtonPressed { id: u64 },
    /// Fired when a toggle is toggled.
    Toggled { id: u64, active: bool },
    /// Fired when text in a text input changes.
    TextChanged { id: u64, text: String },
    /// Fired when a slider value changes.
    SliderChanged { id: u64, value: f32 },
}
