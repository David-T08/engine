#[derive(Debug, Clone, Copy)]
pub struct ExitOnCloseRequested(pub bool);

impl Default for ExitOnCloseRequested {
    fn default() -> Self {
        Self(true)
    }
}