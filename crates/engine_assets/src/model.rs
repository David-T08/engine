use crate::material::RawMaterial;
use crate::{Material, Mesh};

#[derive(Default, Debug)]
pub struct Model {
    pub meshes: Vec<Mesh>,
    pub materials: Vec<Material>,
}

impl Model {
    pub fn from_mesh(mesh: Mesh) -> Self {
        Self {
            meshes: vec![mesh],
            materials: Vec::new(),
        }
    }
}

pub(crate) struct RawModel {
    pub meshes: Vec<Mesh>,
    pub materials: Vec<RawMaterial>,
}
