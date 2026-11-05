pub mod system;
pub mod schedule;
pub mod world;
pub mod query;
pub mod resource;

pub mod prelude {
    pub use crate::query::Query;
    pub use crate::resource::{Res, ResMut};
    pub use crate::system::commands::Commands;
    pub use crate::schedule::Schedule;
    pub use crate::system::IntoSystem;
    pub use crate::world::World;
    pub use hecs::Entity;
    pub use hecs::With;
    pub use hecs::Without;
}