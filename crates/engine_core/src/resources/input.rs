use glam::Vec2;
use strum::EnumCount;

pub type KeyArray = [bool; KeyCode::COUNT];
pub type MouseArray = [bool; MouseButton::COUNT];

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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EnumCount)]
pub enum MouseButton {
    Left,
    Right,
    Middle,
    Back,
    Forward,
}

#[derive(Debug, Clone, Copy)]
pub struct Input {
    current: KeyArray,
    previous: KeyArray,

    mouse_delta: Vec2,
    mouse_current: MouseArray,
    mouse_previous: MouseArray,
    cursor: Option<Vec2>,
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

            mouse_delta: Vec2::ZERO,
            mouse_current: [false; MouseButton::COUNT],
            mouse_previous: [false; MouseButton::COUNT],
            
            cursor: None,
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

    pub fn mouse_delta(&self) -> Vec2 {
        self.mouse_delta
    }

    #[doc(hidden)]
    pub fn add_mouse_delta(&mut self, delta: Vec2) {
        self.mouse_delta += delta;
    }
    
    #[inline]
    pub fn mouse_held(&self, button: MouseButton) -> bool {
        self.mouse_current[button as usize]
    }

    #[inline]
    pub fn mouse_pressed(&self, button: MouseButton) -> bool {
        self.mouse_held(button) && !self.mouse_previous[button as usize]
    }

    #[inline]
    pub fn mouse_released(&self, button: MouseButton) -> bool {
        !self.mouse_held(button) && self.mouse_previous[button as usize]
    }

    #[inline]
    pub fn cursor_position(&self) -> Option<Vec2> {
        self.cursor
    }

    pub fn mouse_delta(&self) -> Vec2 {
        self.mouse_delta
    }

    #[doc(hidden)]
    pub fn add_mouse_delta(&mut self, delta: Vec2) {
        self.mouse_delta += delta;
    }

    #[doc(hidden)]
    pub fn clear(&mut self) {
        self.current = [false; KeyCode::COUNT];
        self.mouse_current = [false; MouseButton::COUNT];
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
        self.previous = self.current;
        self.mouse_previous = self.mouse_current;
        self.mouse_delta = Vec2::ZERO;
    }

    #[doc(hidden)]
    pub fn mouse_down(&mut self, button: MouseButton) {
        self.mouse_current[button as usize] = true
    }

    #[doc(hidden)]
    pub fn mouse_up(&mut self, button: MouseButton) {
        self.mouse_current[button as usize] = false
    }

    #[doc(hidden)]
    pub fn set_cursor_position(&mut self, position: Option<Vec2>) {
        self.cursor = position
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mouse_press_hold_release_cycle() {
        let mut input = Input::new();

        input.mouse_down(MouseButton::Left);
        assert!(input.mouse_pressed(MouseButton::Left));
        assert!(input.mouse_held(MouseButton::Left));

        input.next_frame();
        assert!(!input.mouse_pressed(MouseButton::Left));
        assert!(input.mouse_held(MouseButton::Left));

        input.mouse_up(MouseButton::Left);
        assert!(input.mouse_released(MouseButton::Left));

        input.next_frame();
        assert!(!input.mouse_released(MouseButton::Left));
        assert!(!input.mouse_held(MouseButton::Right));
    }

    #[test]
    fn cursor_starts_unknown_and_survives_next_frame() {
        let mut input = Input::new();
        assert_eq!(input.cursor_position(), None);

        input.set_cursor_position(Some(Vec2::new(10.0, 20.0)));
        input.next_frame();
        assert_eq!(input.cursor_position(), Some(Vec2::new(10.0, 20.0)));

        input.set_cursor_position(None);
        assert_eq!(input.cursor_position(), None);
    }

    #[test]
    fn clear_releases_mouse_buttons() {
        let mut input = Input::new();
        input.mouse_down(MouseButton::Middle);
        input.next_frame();
        input.clear();
        assert!(input.mouse_released(MouseButton::Middle));
    }
}
