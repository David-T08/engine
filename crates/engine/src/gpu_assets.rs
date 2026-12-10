use std::collections::HashMap;

use engine_assets::{AssetServer, ColorSpace, Handle, Image, Model};
use engine_ecs::world::World;
use engine_render::Renderer;
use engine_render::ids::{MeshId, TextureId};
use engine_render::samplers::SamplerKind;
use engine_text::TextSystem;

pub(crate) struct LoadedModel {
    pub parts: Vec<(MeshId, Option<Handle<Image>>)>,
}

#[derive(Default)]
pub(crate) struct GpuAssets {
    pub textures: HashMap<Handle<Image>, TextureId>,
    pub models: HashMap<Handle<Model>, LoadedModel>,
    pub atlas_texture: Option<TextureId>,
}

pub(crate) fn build_gpu_assets(world: &World, renderer: &mut Renderer, gpu: &mut GpuAssets) {
    let mut assets = world.resource_mut::<AssetServer>();
    upload_images(&mut assets, renderer, gpu);
    upload_models(&mut assets, renderer, gpu);
}

pub(crate) fn upload_text_atlas(world: &World, renderer: &mut Renderer, gpu: &mut GpuAssets) {
    let mut text_system = world.resource_mut::<TextSystem>();
    let atlas = text_system.atlas_mut();
    let size = atlas.size();

    let id = *gpu.atlas_texture.get_or_insert_with(|| {
        let id = renderer.create_texture(size, size, ColorSpace::Srgb, SamplerKind::Linear);
        renderer.set_ui_texture(id);
        id
    });

    let Some((min, max)) = atlas.take_dirty() else {
        return;
    };

    let offset = ((min.y * size + min.x) * 4) as u64;
    renderer.update_texture(id, min, max - min, atlas.pixels(), offset, size * 4);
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
