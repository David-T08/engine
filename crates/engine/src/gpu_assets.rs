use std::collections::HashMap;

use engine_assets::{AssetServer, Handle, Image, Model};
use engine_ecs::world::World;
use engine_render::Renderer;
use engine_render::ids::{MeshId, TextureId};

pub(crate) struct LoadedModel {
    pub parts: Vec<(MeshId, Option<Handle<Image>>)>,
}

#[derive(Default)]
pub(crate) struct GpuAssets {
    pub textures: HashMap<Handle<Image>, TextureId>,
    pub models: HashMap<Handle<Model>, LoadedModel>,
}

pub(crate) fn build_gpu_assets(world: &World, renderer: &mut Renderer, gpu: &mut GpuAssets) {
    let mut assets = world.resource_mut::<AssetServer>();
    upload_images(&mut assets, renderer, gpu);
    upload_models(&mut assets, renderer, gpu);
}

fn upload_images(assets: &mut AssetServer, renderer: &mut Renderer, gpu: &mut GpuAssets) {
    for handle in assets.images.take_newly_loaded() {
        let Some(image) = assets.images.get(handle) else {
            continue;
        };
        gpu.textures.insert(handle, renderer.upload_texture(image));
    }
}

fn upload_models(assets: &mut AssetServer, renderer: &mut Renderer, gpu: &mut GpuAssets) {
    for handle in assets.models.take_newly_loaded() {
        let Some(model) = assets.models.get(handle) else {
            continue;
        };

        let parts = model
            .meshes
            .iter()
            .map(|mesh| {
                let mesh_id = renderer.upload_mesh(mesh);
                let image = mesh
                    .material
                    .and_then(|index| model.materials.get(index))
                    .and_then(|material| material.diffuse_texture);
                (mesh_id, image)
            })
            .collect();

        gpu.models.insert(handle, LoadedModel { parts });
    }
}
