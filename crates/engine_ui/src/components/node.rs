use glam::Vec2;

use crate::components::UiRect;

#[derive(Debug, Clone, Copy, Default)]
pub struct UiNode {
    pub position: Vec2,
    pub size: Vec2,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct ComputedUiNode {
    rect: UiRect,
    stack_index: u32,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct UiRoot {
    pub order: i32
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