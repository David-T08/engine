pub mod system;
pub mod schedule;
pub mod world;
pub mod query;
pub mod resource;
pub mod local;
pub mod message;
pub mod access;

pub mod prelude {
    pub use crate::query::Query;
    pub use crate::resource::{Res, ResMut};
    pub use crate::system::commands::Commands;
    pub use crate::schedule::Schedule;
    pub use crate::system::IntoSystem;
    pub use crate::world::World;
    pub use crate::local::Local;
    pub use crate::message::{Message, MessageWriter, MessageReader, Messages};
    pub use hecs::{Entity, With, Without, DynamicBundle, Bundle};
}