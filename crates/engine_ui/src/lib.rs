pub mod style;
pub mod components;

pub mod prelude {
    pub use crate::components::*;
    pub use crate::style::*;
}

mod install;
mod systems;
mod layout;

#[cfg(test)]
mod tests;

pub use install::install;