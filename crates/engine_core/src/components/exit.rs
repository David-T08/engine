#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum AppExit {
    Success,
    Error(u8)
}

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub struct WindowCloseRequested {}