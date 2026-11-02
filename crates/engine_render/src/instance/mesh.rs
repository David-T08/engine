use glam::Mat4;

use crate::ids::*;
use crate::instance::InstanceRaw;

pub struct MeshInstance {
    pub mesh: MeshId,
    pub texture: TextureId,
    pub model: Mat4,
}

impl MeshInstance {
    pub(crate) fn to_raw(&self) -> InstanceRaw {
        InstanceRaw {
            model: self.model.to_cols_array_2d(),
        }
    }
}
