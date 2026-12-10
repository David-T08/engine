use engine_ecs::prelude::Entity;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum Interaction {
    #[default]
    None,
    Hovered,
    Pressed,
}

pub struct Button;

pub struct ButtonClicked(pub Entity);
