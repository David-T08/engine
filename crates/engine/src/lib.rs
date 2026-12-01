mod extract;
mod gpu_assets;

pub mod app;
pub use app::App;

pub mod prelude {
    pub use engine_assets::prelude::*;
    pub use engine_core::prelude::*;
    pub use engine_ecs::prelude::*;
    pub use engine_ui::prelude::*;
    pub use glam::{Quat, Vec2, Vec3};

    pub use crate::app::{App, AppBuilder};
}
