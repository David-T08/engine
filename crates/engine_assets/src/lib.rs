pub mod error;
pub mod handle;
pub mod image;
pub mod material;
pub mod mesh;
pub mod model;
pub mod primitives;
pub mod server;

pub mod prelude {
    pub use crate::error::{AssetError, AssetResult};
    pub use crate::handle::Handle;
    pub use crate::image::{ColorSpace, Filter, Image, Wrap};
    pub use crate::material::Material;
    pub use crate::mesh::Mesh;
    pub use crate::model::Model;
    pub use crate::primitives;
    pub use crate::server::{AssetServer, AssetStore};
}

pub(crate) use material::RawMaterial;
pub(crate) use model::RawModel;
pub use prelude::*;
