use glam::Vec2;

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct UiRect {
    pub position: Vec2,
    pub size: Vec2,
}

impl UiRect {
    pub const ZERO: Self = Self {
        position: Vec2::ZERO,
        size: Vec2::ZERO,
    };

    pub fn new(position: Vec2, size: Vec2) -> Self {
        Self { position, size }
    }

    pub fn from_min_max(min: Vec2, max: Vec2) -> Self {
        Self {
            position: min,
            size: max - min,
        }
    }

    pub fn min(&self) -> Vec2 {
        self.position
    }

    pub fn max(&self) -> Vec2 {
        self.position + self.size
    }

    pub fn center(&self) -> Vec2 {
        self.position + self.size * 0.5
    }

    pub fn contains(&self, point: Vec2) -> bool {
        let max = self.max();
        point.x >= self.position.x
            && point.y >= self.position.y
            && point.x < max.x
            && point.y < max.y
    }

    pub fn offset(&self, by: Vec2) -> Self {
        Self {
            position: self.position + by,
            size: self.size,
        }
    }

    pub fn intersect(&self, other: &UiRect) -> UiRect {
        let min = self.min().max(other.min());
        let max = self.max().min(other.max()).max(min);
        UiRect::from_min_max(min, max)
    }

    pub fn is_empty(&self) -> bool {
        self.size.x <= 0.0 || self.size.y <= 0.0
    }
}
