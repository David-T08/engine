pub mod color;
pub mod components;
pub mod resources;
pub mod scheduler;

pub mod prelude {
    pub use crate::color::Color;
    pub use crate::components::*;
    pub use crate::resources::*;
    pub use crate::scheduler::ScheduleId;
}

mod install;
mod systems;

pub use install::{install, register_message};
