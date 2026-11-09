use engine_ecs::prelude::*;

use crate::prelude::*;

pub fn propagate_transforms(world: &mut World) {
    let roots: Vec<(Entity, Transform)> = world
        .query::<(Entity, &Transform)>()
        .without::<&ChildOf>()
        .iter()
        .map(|(e, t)| (e, *t))
        .collect();

    for (entity, local) in roots {
        let global = GlobalTransform::from_local_transform(local);
        propagate(world, entity, global);
    }
}

fn propagate(world: &World, entity: Entity, global: GlobalTransform) {
    if let Some(mut g) = world.get::<&mut GlobalTransform>(entity) {
        *g = global;
    }

    let children = match world.get::<&Children>(entity) {
        Some(c) => c.to_vec(),
        None => return,
    };

    for child in children {
        let Some(local) = world.get::<&Transform>(child).map(|t| *t) else {
            continue;
        };
        propagate(world, child, GlobalTransform::from_parent(&global, local));
    }
}
