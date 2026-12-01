use std::ops::{Add, Neg, Sub};

use glam::Vec2;

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct UDim {
    pub scale: f32,
    pub offset: f32,
}

impl UDim {
    pub const ZERO: Self = Self::new(0.0, 0.0);
    pub const FULL: Self = Self::new(1.0, 0.0);

    pub const fn new(scale: f32, offset: f32) -> Self {
        Self { scale, offset }
    }

    pub const fn from_scale(scale: f32) -> Self {
        Self::new(scale, 0.0)
    }

    pub const fn from_offset(offset: f32) -> Self {
        Self::new(0.0, offset)
    }

    pub fn resolve(self, parent_length: f32) -> f32 {
        self.scale * parent_length + self.offset
    }

    pub fn lerp(self, other: Self, t: f32) -> Self {
        Self::new(
            self.scale + (other.scale - self.scale) * t,
            self.offset + (other.offset - self.offset) * t,
        )
    }
}

impl Add for UDim {
    type Output = Self;

    fn add(self, rhs: Self) -> Self {
        Self::new(self.scale + rhs.scale, self.offset + rhs.offset)
    }
}

impl Sub for UDim {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self {
        Self::new(self.scale - rhs.scale, self.offset - rhs.offset)
    }
}

impl Neg for UDim {
    type Output = Self;

    fn neg(self) -> Self {
        Self::new(-self.scale, -self.offset)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct UDim2 {
    pub x: UDim,
    pub y: UDim,
}

impl UDim2 {
    pub const ZERO: Self = Self::from_udims(UDim::ZERO, UDim::ZERO);
    pub const FULL: Self = Self::from_udims(UDim::FULL, UDim::FULL);
    pub const CENTER: Self = Self::from_scale(0.5, 0.5);

    pub const fn new(x_scale: f32, x_offset: f32, y_scale: f32, y_offset: f32) -> Self {
        Self::from_udims(UDim::new(x_scale, x_offset), UDim::new(y_scale, y_offset))
    }

    pub const fn from_udims(x: UDim, y: UDim) -> Self {
        Self { x, y }
    }

    pub const fn from_scale(x: f32, y: f32) -> Self {
        Self::new(x, 0.0, y, 0.0)
    }

    pub const fn from_offset(x: f32, y: f32) -> Self {
        Self::new(0.0, x, 0.0, y)
    }

    pub fn scale(self) -> Vec2 {
        Vec2::new(self.x.scale, self.y.scale)
    }

    pub fn offset(self) -> Vec2 {
        Vec2::new(self.x.offset, self.y.offset)
    }

    pub fn resolve(self, parent_size: Vec2) -> Vec2 {
        Vec2::new(self.x.resolve(parent_size.x), self.y.resolve(parent_size.y))
    }

    pub fn lerp(self, other: Self, t: f32) -> Self {
        Self::from_udims(self.x.lerp(other.x, t), self.y.lerp(other.y, t))
    }
}

impl Add for UDim2 {
    type Output = Self;

    fn add(self, rhs: Self) -> Self {
        Self::from_udims(self.x + rhs.x, self.y + rhs.y)
    }
}

impl Sub for UDim2 {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self {
        Self::from_udims(self.x - rhs.x, self.y - rhs.y)
    }
}

impl Neg for UDim2 {
    type Output = Self;

    fn neg(self) -> Self {
        Self::from_udims(-self.x, -self.y)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn udim_resolves_scale_and_offset() {
        assert_eq!(UDim::new(0.5, 10.0).resolve(200.0), 110.0);
        assert_eq!(UDim::from_scale(1.0).resolve(300.0), 300.0);
        assert_eq!(UDim::from_offset(-20.0).resolve(300.0), -20.0);
        assert_eq!(UDim::new(1.0, -40.0).resolve(300.0), 260.0);
    }

    #[test]
    fn udim2_resolves_per_axis() {
        let parent = Vec2::new(800.0, 600.0);
        assert_eq!(UDim2::FULL.resolve(parent), parent);
        assert_eq!(UDim2::ZERO.resolve(parent), Vec2::ZERO);
        assert_eq!(UDim2::CENTER.resolve(parent), Vec2::new(400.0, 300.0));
        assert_eq!(
            UDim2::new(0.5, -10.0, 0.0, 20.0).resolve(parent),
            Vec2::new(390.0, 20.0)
        );
    }

    #[test]
    fn constructors_match_roblox() {
        assert_eq!(
            UDim2::from_scale(0.25, 0.75),
            UDim2::new(0.25, 0.0, 0.75, 0.0)
        );
        assert_eq!(UDim2::from_offset(5.0, 6.0), UDim2::new(0.0, 5.0, 0.0, 6.0));
        assert_eq!(UDim2::from_offset(5.0, 6.0).offset(), Vec2::new(5.0, 6.0));
        assert_eq!(UDim2::from_scale(0.25, 0.75).scale(), Vec2::new(0.25, 0.75));
    }

    #[test]
    fn arithmetic_is_componentwise() {
        let a = UDim2::new(0.5, 10.0, 0.25, 4.0);
        let b = UDim2::new(0.25, 5.0, 0.25, -4.0);
        assert_eq!(a + b, UDim2::new(0.75, 15.0, 0.5, 0.0));
        assert_eq!(a - b, UDim2::new(0.25, 5.0, 0.0, 8.0));
        assert_eq!(-a, UDim2::new(-0.5, -10.0, -0.25, -4.0));
    }

    #[test]
    fn lerp_halfway() {
        let a = UDim2::ZERO;
        let b = UDim2::new(1.0, 100.0, 0.5, 50.0);
        assert_eq!(a.lerp(b, 0.5), UDim2::new(0.5, 50.0, 0.25, 25.0));
    }
}
