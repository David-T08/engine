pub mod access;
pub mod hierarchy;
pub mod local;
pub mod message;
pub mod query;
pub mod required;
pub mod resource;
pub mod schedule;
pub mod system;
pub mod world;

pub mod prelude {
    pub use hecs::{Bundle, DynamicBundle, Entity, With, Without};

    pub use crate::hierarchy::{ChildOf, Children};
    pub use crate::local::Local;
    pub use crate::message::{Message, MessageReader, MessageWriter, Messages};
    pub use crate::query::Query;
    pub use crate::resource::{Res, ResMut};
    pub use crate::schedule::Schedule;
    pub use crate::system::IntoSystem;
    pub use crate::system::commands::Commands;
    pub use crate::world::World;
}
