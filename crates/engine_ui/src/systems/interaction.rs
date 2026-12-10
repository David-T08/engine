use engine_core::prelude::*;
use engine_ecs::prelude::*;

use crate::prelude::*;

pub fn pick(
    input: Res<Input>,
    cursor_options: Res<CursorOptions>,
    mut nodes: Query<(Entity, &ComputedUiNode, &mut Interaction)>,
    mut pressed_on: Local<Option<Entity>>,
    mut clicks: MessageWriter<ButtonClicked>,
) {
    let cursor = if cursor_options.locked {
        None
    } else {
        input.cursor_position()
    };

    let mut best: Option<(u32, Entity)> = None;
    if let Some(cursor) = cursor {
        for (entity, node, _) in nodes.iter() {
            let rect = node.rect();
            if rect.is_empty() || !rect.contains(cursor) {
                continue;
            }
            if best.is_none_or(|(index, _)| node.stack_index() > index) {
                best = Some((node.stack_index(), entity));
            }
        }
    }
    let hovered = best.map(|(_, entity)| entity);

    if cursor.is_none() {
        *pressed_on = None;
    } else if input.mouse_pressed(MouseButton::Left) {
        *pressed_on = hovered;
    }

    let holding = input.mouse_held(MouseButton::Left);

    for (entity, _, interaction) in nodes.iter() {
        let new = if Some(entity) != hovered {
            Interaction::None
        } else if holding && *pressed_on == Some(entity) {
            Interaction::Pressed
        } else {
            Interaction::Hovered
        };

        if *interaction != new {
            *interaction = new;
        }
    }

    if input.mouse_released(MouseButton::Left) {
        if let Some(entity) = pressed_on.take() {
            if hovered == Some(entity) {
                clicks.write(ButtonClicked(entity));
            }
        }
    }
}
