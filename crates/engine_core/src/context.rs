use engine_assets::server::AssetServer;
use engine_ecs::prelude::*;

use crate::camera::Camera;
use crate::input::Input;

pub struct Context {
    pub world: World,
    pub input: Input,

    pub assets: AssetServer,
    pub camera: Camera,
}

impl Context {
    pub fn new() -> Self {
        Self {
            input: Input::default(),
            world: World::new(),

            camera: Camera {
                eye: (0.0, 0.0, 5.0).into(),
                target: (0.0, 0.0, 0.0).into(),

                up: glam::Vec3::Y,
                aspect: 0.0,

                fovy: 45.0,
                znear: 0.1,
                zfar: 100.0,
            },
            assets: AssetServer::default(),
        }
    }
}
