use glam::Vec2;

use crate::components::UiRect;
use crate::udim::UDim2;

#[derive(Debug, Clone, Copy, Default)]
pub struct UiNode {
    pub position: UDim2,
    pub size: UDim2,
    pub anchor_point: Vec2,
}

impl UiNode {
    pub fn resolve_rect(&self, parent: UiRect) -> UiRect {
        let size = self.size.resolve(parent.size);
        let position =
            parent.position + self.position.resolve(parent.size) - self.anchor_point * size;
        UiRect::new(position, size)
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct ComputedUiNode {
    rect: UiRect,
    stack_index: u32,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct UiRoot {
    pub order: i32,
}

impl ComputedUiNode {
    pub fn rect(&self) -> UiRect {
        self.rect
    }

    pub fn stack_index(&self) -> u32 {
        self.stack_index
    }

    pub(crate) fn set(&mut self, rect: UiRect, stack_index: u32) {
        self.rect = rect;
        self.stack_index = stack_index;
    }
}
