use engine_core::prelude::*;
use engine_ecs::prelude::*;
use engine_render::DrawList;
use engine_render::ids::TextureId;
use engine_render::instance::mesh::MeshInstance;
use engine_render::instance::ui::UiInstance;
use engine_ui::prelude::*;

use crate::gpu_assets::GpuAssets;

pub(crate) fn extract(world: &World, gpu: &GpuAssets, draw_list: &mut DrawList) {
    draw_list.clear();

    extract_ui(world, draw_list);

    if extract_camera(world, draw_list) {
        extract_meshes(world, gpu, draw_list);
    }
}

fn extract_camera(world: &World, draw_list: &mut DrawList) -> bool {
    let size = world.resource::<Window>().size();
    if size.x <= 0.0 || size.y <= 0.0 {
        return false;
    }

    let mut cameras = world.query::<With<(&Camera, &GlobalTransform), &MainCamera>>();
    let Some((camera, global)) = cameras.iter().next() else {
        return false;
    };

    draw_list.view_proj = camera.view_projection(global, size.x / size.y);
    true
}

fn extract_meshes(world: &World, gpu: &GpuAssets, draw_list: &mut DrawList) {
    let mut query = world.query::<(&GlobalTransform, &ModelRef, Option<&MaterialOverride>)>();

    for (transform, model_ref, material_override) in query.iter() {
        let Some(loaded) = gpu.models.get(&model_ref.0) else {
            continue;
        };

        let model = transform.to_matrix();
        let override_texture =
            material_override.and_then(|o| gpu.textures.get(&o.texture).copied());

        for &(mesh, image) in &loaded.parts {
            let texture = override_texture
                .or_else(|| image.and_then(|h| gpu.textures.get(&h).copied()))
                .unwrap_or(TextureId::MISSING);

            draw_list.meshes.push(MeshInstance {
                mesh,
                texture,
                model,
            });
        }
    }
}

fn extract_ui(world: &World, draw_list: &mut DrawList) {
    let mut query = world.query::<(&ComputedUiNode, &BackgroundColor)>();

    let mut nodes: Vec<(u32, UiInstance)> = query
        .iter()
        .map(|(computed, background)| {
            let rect = computed.rect();
            (
                computed.stack_index(),
                UiInstance {
                    position: rect.position.to_array(),
                    size: rect.size.to_array(),
                    color: background.0.to_linear(),
                },
            )
        })
        .collect();

    nodes.sort_unstable_by_key(|&(index, _)| index);
    draw_list
        .ui
        .extend(nodes.into_iter().map(|(_, instance)| instance));
}
