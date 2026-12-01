use engine_core::resources::Window;
use engine_ecs::prelude::*;
use glam::Vec2;

use crate::prelude::*;

pub(crate) fn compute_ui_layout(world: &mut World) {
    let (screen, scale) = {
        let window = world.resource::<Window>();
        let scale = window.scale_factor();
        
        (UiRect::new(Vec2::ZERO, window.size() / scale), scale)
    };

    let mut roots: Vec<(Entity, UiRoot)> = world
        .query::<(Entity, &UiRoot)>()
        .iter()
        .map(|(entity, root)| (entity, *root))
        .collect();

    roots.sort_unstable_by_key(|&(entity, root)| (root.order, entity));

    let mut stack_index = 0;
    for (root, _) in roots {
        walk_children(world, root, screen, scale, &mut stack_index);
    }
}

fn walk_children(world: &World, parent: Entity, parent_rect: UiRect, scale: f32, stack_index: &mut u32) {
    let children = match world.get::<&Children>(parent) {
        Some(children) => children.to_vec(),
        None => return,
    };

    for child in children {
        let Some(rect) = world
            .get::<&UiNode>(child)
            .map(|node| UiRect::new(
                parent_rect.position + node.position, 
                node.size
            ))
        else {
            continue;
        };

        if let Some(mut computed) = world.get::<&mut ComputedUiNode>(child) {
            computed.set(to_physical(rect, scale), *stack_index);
        }
        *stack_index += 1;

        walk_children(world, child, rect, scale, stack_index);
    }
}

fn to_physical(rect: UiRect, scale: f32) -> UiRect {
    let min = (rect.min() * scale).round();
    let max = (rect.max() * scale).round();
    UiRect::from_min_max(min, max)
}