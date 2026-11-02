use engine_assets::{Handle, Image, Model};

pub struct ModelRef(pub Handle<Model>);

pub struct MaterialOverride {
    pub texture: Handle<Image>,
}
