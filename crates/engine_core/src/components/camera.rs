use glam::Mat4;
use glam::camera::rh::proj::directx;

use crate::components::GlobalTransform;

pub struct MainCamera;

pub struct Camera {
    pub fovy: f32,
    pub znear: f32,
    pub zfar: f32,
}

impl Default for Camera {
    fn default() -> Self {
        Self {
            fovy: 45.0,
            znear: 0.1,
            zfar: 100.0,
        }
    }
}

impl Camera {
    pub fn projection(&self, aspect: f32) -> Mat4 {
        directx::perspective(self.fovy.to_radians(), aspect, self.znear, self.zfar)
    }

    pub fn view_projection(&self, global: &GlobalTransform, aspect: f32) -> Mat4 {
        self.projection(aspect) * global.to_matrix().inverse()
    }
}
