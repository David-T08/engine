pub mod components;
pub mod resources;
pub mod scheduler;
pub mod color;

pub mod prelude {
    pub use crate::components::*;
    pub use crate::resources::*;
    pub use crate::scheduler::ScheduleId;
    pub use crate::color::Color;
}

mod install;
mod systems;

pub use install::install;
