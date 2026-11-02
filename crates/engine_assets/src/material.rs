use std::path::PathBuf;

use crate::{Handle, Image};

#[derive(Debug)]
pub struct Material {
    pub name: String,
    pub diffuse_texture: Option<Handle<Image>>,
}

pub(crate) struct RawMaterial {
    pub name: String,
    pub diffuse_path: Option<PathBuf>,
}
