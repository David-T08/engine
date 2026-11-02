use std::collections::HashMap;
use std::io::Write;
use std::process::exit;
use std::sync::OnceLock;
use std::time::Instant;

static START: OnceLock<Instant> = OnceLock::new();

use engine_assets::{Handle, Image, Model};
use engine_platform::Application;
use engine_platform::window::PlatformWindow;
use engine_render::instance::mesh::MeshInstance;
use engine_render::{DrawList, Renderer, TextureId};
use engine_util::IdVec;
use prelude::*;

use crate::gpu_assets::LoadedModel;
mod gpu_assets;

pub mod prelude {
    pub use engine_core::camera::Camera;
    pub use engine_core::components::*;
    pub use engine_core::context::Context;
    pub use engine_core::input::{Input, KeyCode};
    pub use glam::{Quat, Vec2, Vec3};

    pub use crate::App;
}

pub struct App {
    title: String,
    window: Option<PlatformWindow>,
    renderer: Option<Renderer>,
    draw_list: DrawList,

    context: Context,
    cam_controller: CameraController,

    models: IdVec<Handle<Model>, LoadedModel>,
    textures: IdVec<Handle<Image>, TextureId>,
}

impl App {
    pub fn builder() -> AppBuilder {
        AppBuilder {
            title: "Engine".into(),
        }
    }
}

pub struct AppBuilder {
    title: String,
}

impl AppBuilder {
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    pub fn run(self) {
        let app = App {
            context: Context::new(),
            title: self.title,
            window: None,
            renderer: None,

            cam_controller: CameraController::new(0.002),
            draw_list: DrawList::new(),

            textures: IdVec::new(),
            models: IdVec::new(),
        };

        init_logging();

        engine_platform::run(app)
    }
}

struct CameraController {
    speed: f32,
    is_forward_pressed: bool,
    is_backward_pressed: bool,
    is_left_pressed: bool,
    is_right_pressed: bool,
}

impl CameraController {
    fn new(speed: f32) -> Self {
        Self {
            speed,
            is_forward_pressed: false,
            is_backward_pressed: false,
            is_left_pressed: false,
            is_right_pressed: false,
        }
    }

    fn handle_key(&mut self, code: KeyCode, is_pressed: bool) -> bool {
        match code {
            KeyCode::W | KeyCode::Up => {
                self.is_forward_pressed = is_pressed;
                true
            }
            KeyCode::A | KeyCode::Left => {
                self.is_left_pressed = is_pressed;
                true
            }
            KeyCode::S | KeyCode::Down => {
                self.is_backward_pressed = is_pressed;
                true
            }
            KeyCode::D | KeyCode::Right => {
                self.is_right_pressed = is_pressed;
                true
            }
            _ => false,
        }
    }

    fn update_camera(&self, camera: &mut Camera) {
        let forward = camera.target - camera.eye;
        let forward_norm = forward.normalize();
        let forward_mag = forward.length();

        if self.is_forward_pressed && forward_mag > self.speed {
            camera.eye += forward_norm * self.speed;
        }
        if self.is_backward_pressed {
            camera.eye -= forward_norm * self.speed;
        }

        let right = forward_norm.cross(camera.up);

        let forward = camera.target - camera.eye;
        let forward_mag = forward.length();

        if self.is_right_pressed {
            camera.eye = camera.target - (forward + right * self.speed).normalize() * forward_mag;
        }
        if self.is_left_pressed {
            camera.eye = camera.target - (forward - right * self.speed).normalize() * forward_mag;
        }
    }
}

impl Application for App {
    fn init(&mut self, window: PlatformWindow) {
        window.set_title(&self.title);

        let (width, height) = window.size();
        let renderer = match Renderer::new(window.clone(), width, height) {
            Ok(r) => r,
            Err(err) => {
                log::error!("failed to create renderer: {err}");
                return;
            }
        };

        self.renderer = Some(renderer);
        self.window = Some(window);

        let suzanne = self.context.assets.load_model("assets/suzanne.obj");
        let homer = self.context.assets.load_model("assets/homer.obj");
        let spot = self
            .context
            .assets
            .load_model("assets/spot/spot_triangulated.obj");

        let _homer_scale = 2.5;
        let _homer_center = Vec3::new(0.499, 0.576, 0.492);

        let rotation = Quat::from_rotation_y(std::f32::consts::PI);
        let center = Vec3::new(0.0, 0.108, 0.190);

        self.context.world.spawn((
            Transform {
                position: -(rotation * center),
                rotation,
                scale: Vec3::ONE,
            },
            ModelRef(spot),
        ));

        // self.context.world.spawn((
        //     Transform {
        //         position: -_homer_center * _homer_scale,
        //         rotation: Quat::IDENTITY,
        //         scale: Vec3::ONE,
        //     },
        //     ModelRef(homer)
        // ));

        // for x in -1..=1 {
        //     for y in -1..=1 {
        //         self.context.world.spawn((
        //             Transform::with_position(Vec3::new(
        //                 2.494 + (2.494 * x as f32),
        //                 -1.252 + (-1.252 * y as f32),
        //                 -4.104
        //             )),
        //             ModelRef(suzanne)
        //         ));
        //     }
        // }

        dbg!(suzanne);
    }

    fn frame(&mut self, input: &Input) {
        self.context.input = *input;

        self.context.assets.process_pending();
        self.build_gpu_assets();

        for key in [KeyCode::A, KeyCode::W, KeyCode::S, KeyCode::D] {
            self.cam_controller
                .handle_key(key, self.context.input.held(key));
        }

        self.cam_controller.update_camera(&mut self.context.camera);
        self.draw_list.view_proj = self.context.camera.build_view_projection_matrix();
        self.draw_list.clear();

        if let Some(renderer) = self.renderer.as_mut() {
            if self.context.input.pressed(KeyCode::F1) {
                renderer.toggle_wireframe();
            };

            for (transform, model_ref, material_override) in
                self.context
                    .world
                    .query_mut::<(&Transform, &ModelRef, Option<&MaterialOverride>)>()
            {
                let Some(loaded) = self.models.get(model_ref.0) else {
                    continue;
                };

                let override_texture =
                    material_override.and_then(|o| self.textures.get(o.texture).copied());

                let model = transform.to_matrix();
                for &(mesh, image) in &loaded.parts {
                    let texture = override_texture
                        .or_else(|| image.and_then(|h| self.textures.get(h).copied()))
                        .unwrap_or(TextureId::MISSING);

                    self.draw_list.meshes.push(MeshInstance {
                        mesh,
                        texture,
                        model,
                    });
                }
            }

            match renderer.render(&self.draw_list) {
                Ok(_) => {}
                Err(e) => {
                    log::error!("{e}");
                    exit(1)
                }
            }
        }
    }

    fn resize(&mut self, width: u32, height: u32) {
        if let Some(r) = self.renderer.as_mut() {
            self.context.camera.aspect = width as f32 / height as f32;
            r.resize(width, height);
        }
    }
}

impl App {
    fn build_gpu_assets(&mut self) {
        let Some(renderer) = self.renderer.as_mut() else {
            return;
        };

        for handle in self.context.assets.images.take_newly_loaded() {
            let Some(image) = self.context.assets.images.get(handle) else {
                continue;
            };
            let texture_id = renderer.upload_texture(image);
            self.textures.insert(handle, texture_id);
        }

        for handle in self.context.assets.models.take_newly_loaded() {
            let Some(model) = self.context.assets.models.get(handle) else {
                continue;
            };

            let parts = model
                .meshes
                .iter()
                .map(|mesh| {
                    let mesh_id = renderer.upload_mesh(mesh);

                    let image = mesh
                        .material
                        .and_then(|index| model.materials.get(index))
                        .and_then(|material| material.diffuse_texture);

                    (mesh_id, image)
                })
                .collect();

            self.models.insert(handle, LoadedModel { parts });
        }
    }
}

pub fn init_logging() {
    let start = *START.get_or_init(Instant::now);

    let _ = env_logger::Builder::from_env(
        env_logger::Env::default().default_filter_or("info,wgpu_core=warn,wgpu_hal=warn,naga=warn"),
    )
    .format(move |buf, record| {
        let elapsed = start.elapsed();
        let minutes = elapsed.as_secs() / 60;
        let seconds = elapsed.as_secs() % 60;
        let millis = elapsed.subsec_millis();

        let style = buf.default_level_style(record.level());

        writeln!(
            buf,
            "{minutes:02}:{seconds:02}.{millis:03} {style}{:<5}{style:#} {}: {}",
            record.level(),
            record.target(),
            record.args()
        )
    })
    .try_init();
}
