use std::fmt::Debug;
use std::path::Path;

use tobj;

use crate::{AssetResult, RawMaterial, RawModel};

#[derive(Debug)]
pub struct Mesh {
    pub positions: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    pub uvs: Vec<[f32; 2]>,
    pub indices: Vec<u32>,
    pub material: Option<usize>,
}

pub(crate) fn load_obj(path: &Path) -> AssetResult<RawModel> {
    log::debug!("loading model {}", path.display());
    let (models, materials) = tobj::load_obj(path, &tobj::GPU_LOAD_OPTIONS)?;

    let materials = materials.unwrap_or_else(|err| {
        log::warn!("failed to load materials: {err}");
        Vec::new()
    });

    let dir = path.parent().unwrap_or(Path::new(""));

    let materials = materials
        .into_iter()
        .map(|m| {
            log::debug!(
                "found material: {} @ {:?}",
                m.name,
                m.diffuse_texture.as_ref().map(|t| dir.join(t))
            );
            RawMaterial {
                name: m.name,
                diffuse_path: m.diffuse_texture.map(|t| dir.join(t)),
            }
        })
        .collect();

    let meshes = models
        .into_iter()
        .map(|model| {
            let m = model.mesh;
            Mesh {
                positions: m
                    .positions
                    .chunks_exact(3)
                    .map(|p| [p[0], p[1], p[2]])
                    .collect(),
                normals: m
                    .normals
                    .chunks_exact(3)
                    .map(|n| [n[0], n[1], n[2]])
                    .collect(),
                uvs: m
                    .texcoords
                    .chunks_exact(2)
                    .map(|t| [t[0], 1.0 - t[1]])
                    .collect(),
                indices: m.indices,
                material: m.material_id,
            }
        })
        .collect();

    Ok(RawModel { meshes, materials })
}
