use crate::material::RawMaterial;
use crate::{Material, Mesh};

#[derive(Default, Debug)]
pub struct Model {
    pub meshes: Vec<Mesh>,
    pub materials: Vec<Material>,
}

pub(crate) struct RawModel {
    pub meshes: Vec<Mesh>,
    pub materials: Vec<RawMaterial>,
}
