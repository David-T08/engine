use engine_assets::{Handle, Image};
use engine_render::ids::MeshId;

pub(crate) struct LoadedModel {
    pub parts: Vec<(MeshId, Option<Handle<Image>>)>,
}
