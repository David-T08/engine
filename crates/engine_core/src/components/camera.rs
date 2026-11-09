use glam::camera::rh::proj::directx;
use glam::camera::rh::view;
use glam::{Mat4, Vec3};

use crate::components::GlobalTransform;

pub struct MainCamera;

pub struct Camera {
    pub aspect: f32,
    pub fovy: f32,
    pub znear: f32,
    pub zfar: f32,
}

impl Default for Camera {
    fn default() -> Self {
        Self {
            aspect: 1.0,
            fovy: 45.0,
            znear: 0.1,
            zfar: 100.0,
        }
    }
}

impl Camera {
    pub fn projection(&self) -> Mat4 {
        directx::perspective(self.fovy.to_radians(), self.aspect, self.znear, self.zfar)
    }

    pub fn view_projection(&self, global: &GlobalTransform) -> Mat4 {
        self.projection() * global.to_matrix().inverse()
    }
}
