use strum::EnumCount;

pub type KeyArray = [bool; KeyCode::COUNT];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EnumCount)]
pub enum KeyCode {
    A,
    B,
    C,
    D,
    E,
    F,
    G,
    H,
    I,
    J,
    K,
    L,
    M,
    N,
    O,
    P,
    Q,
    R,
    S,
    T,
    U,
    V,
    W,
    X,
    Y,
    Z,
    F1,
    F2,
    F3,
    F4,
    F5,
    F6,
    F7,
    F8,
    F9,
    F10,
    F11,
    F12,

    One,
    Two,
    Three,
    Four,
    Five,
    Six,
    Seven,
    Eight,
    Nine,
    Zero,
    Minus,
    Equals,

    LeftAlt,
    RightAlt,
    LeftCtrl,
    RightCtrl,
    LeftShift,
    RightShift,
    Super,

    Left,
    Right,
    Up,
    Down,
    Backspace,
    Enter,
    Tab,
    Space,
    Escape,
}

#[derive(Debug, Clone, Copy)]
pub struct Input {
    current: KeyArray,
    previous: KeyArray,
}

impl Default for Input {
    fn default() -> Self {
        Self::new()
    }
}

impl Input {
    pub fn new() -> Self {
        Self {
            current: [false; KeyCode::COUNT],
            previous: [false; KeyCode::COUNT],
        }
    }

    #[inline]
    pub fn held(&self, key: KeyCode) -> bool {
        self.current[key as usize]
    }

    #[inline]
    pub fn pressed(&self, key: KeyCode) -> bool {
        self.held(key) && !self.previous[key as usize]
    }

    #[inline]
    pub fn released(&self, key: KeyCode) -> bool {
        !self.held(key) && self.previous[key as usize]
    }

    #[doc(hidden)]
    pub fn clear(&mut self) {
        self.current = [false; KeyCode::COUNT];
    }

    #[doc(hidden)]
    pub fn key_down(&mut self, key: KeyCode) {
        self.current[key as usize] = true
    }

    #[doc(hidden)]
    pub fn key_up(&mut self, key: KeyCode) {
        self.current[key as usize] = false
    }

    #[doc(hidden)]
    pub fn next_frame(&mut self) {
        self.previous = self.current
    }
}
