use std::io::Write;
use std::process::exit;
use std::sync::OnceLock;
use std::time::Instant;

static START: OnceLock<Instant> = OnceLock::new();

use engine_core::scheduler::ScheduleId::First;
use engine_core::scheduler::Scheduler;
use engine_ecs::resource::Resource;
use engine_platform::Application;
use engine_platform::window::PlatformWindow;
use engine_render::instance::mesh::MeshInstance;
use engine_render::instance::ui::UiInstance;
use engine_render::{DrawList, Renderer, TextureId};
use engine_util::IdVec;
use prelude::*;

use crate::gpu_assets::LoadedModel;
mod gpu_assets;

pub mod prelude {
    pub use engine_assets::prelude::*;
    pub use engine_core::prelude::*;
    pub use engine_ecs::prelude::*;
    pub use glam::{Quat, Vec2, Vec3};

    pub use crate::App;
}

pub struct App {
    title: String,
    window: Option<PlatformWindow>,
    renderer: Option<Renderer>,
    draw_list: DrawList,

    models: IdVec<Handle<Model>, LoadedModel>,
    textures: IdVec<Handle<Image>, TextureId>,
    scheduler: Scheduler,
    world: World,
}

impl App {
    pub fn builder() -> AppBuilder {
        AppBuilder {
            title: "Engine".into(),
            scheduler: Scheduler::new(),
            world: World::new(),
        }
    }
}

pub struct AppBuilder {
    title: String,
    scheduler: Scheduler,
    world: World,
}

impl AppBuilder {
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    pub fn add_system<M, S>(mut self, id: ScheduleId, system: S) -> Self
    where
        S: IntoSystem<M>,
        S::System: 'static,
    {
        self.scheduler.add_system(id, system);
        self
    }

    pub fn startup<M, S>(self, system: S) -> Self
    where
        S: IntoSystem<M>,
        S::System: 'static,
    {
        self.add_system(ScheduleId::Startup, system)
    }

    pub fn update<M, S>(self, system: S) -> Self
    where
        S: IntoSystem<M>,
        S::System: 'static,
    {
        self.add_system(ScheduleId::Update, system)
    }

    pub fn fixed_update<M, S>(self, system: S) -> Self
    where
        S: IntoSystem<M>,
        S::System: 'static,
    {
        self.add_system(ScheduleId::FixedUpdate, system)
    }

    pub fn init_resource<R: Resource>(mut self, res: R) -> Self {
        self.world.insert_resource(res);
        self
    }

    pub fn add_message<M: Message>(mut self) -> Self {
        self.world.insert_resource(Messages::<M>::default());
        self.scheduler
            .add_system(First, engine_ecs::message::update_messages::<M>);
        self
    }

    pub fn run(self) {
        let app = App {
            world: self.world,
            title: self.title,
            window: None,
            renderer: None,
            draw_list: DrawList::new(),

            textures: IdVec::new(),
            models: IdVec::new(),
            scheduler: self.scheduler,
        };

        init_logging();

        engine_platform::run(app)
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

        engine_core::install(&mut self.world, &mut self.scheduler);

        self.scheduler.run(ScheduleId::First, &mut self.world);
        self.scheduler.run(ScheduleId::Startup, &mut self.world);
    }

    fn frame(&mut self, input: &Input) {
        *self.world.resource_mut::<Input>() = *input;

        self.scheduler.run(ScheduleId::First, &mut self.world);
        self.build_gpu_assets();

        self.scheduler.run(ScheduleId::PreUpdate, &mut self.world);

        let delta = self.world.resource::<Time>().delta();
        let steps = self.world.resource_mut::<FixedTime>().accumulate(delta);

        for _ in 0..steps {
            self.scheduler.run(ScheduleId::FixedUpdate, &mut self.world)
        }

        self.scheduler.run(ScheduleId::Update, &mut self.world);
        self.scheduler.run(ScheduleId::PostUpdate, &mut self.world);
        self.scheduler.run(ScheduleId::Last, &mut self.world);

        self.extract();

        let Some(renderer) = self.renderer.as_mut() else {
            return;
        };

        match renderer.render(&self.draw_list) {
            Ok(_) => {}
            Err(e) => {
                log::error!("{e}");
                exit(1)
            }
        }
    }

    fn resize(&mut self, width: u32, height: u32) {
        if let Some(r) = self.renderer.as_mut() {
            for camera in self.world.query::<With<&mut Camera, &MainCamera>>().iter() {
                camera.aspect = width as f32 / height as f32;
            }

            r.resize(width, height);
        }
    }
}

impl App {
    fn build_gpu_assets(&mut self) {
        let Some(renderer) = self.renderer.as_mut() else {
            return;
        };

        let mut assets = self.world.resource_mut::<AssetServer>();

        for handle in assets.images.take_newly_loaded() {
            let Some(image) = assets.images.get(handle) else {
                continue;
            };
            let texture_id = renderer.upload_texture(image);
            self.textures.insert(handle, texture_id);
        }

        for handle in assets.models.take_newly_loaded() {
            let Some(model) = assets.models.get(handle) else {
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

    fn extract(&mut self) {
        self.draw_list.clear();

        self.draw_list.ui.push(UiInstance {
            position: [50.0, 50.0],
            size: [200.0, 100.0],
            color: [1.0, 0.0, 0.0, 0.5],
        });

        let mut cameras = self
            .world
            .query::<With<(&mut Camera, &GlobalTransform), &MainCamera>>();

        let Some((camera, global)) = cameras.iter().next() else {
            return;
        };

        let Some(window) = self.window.as_ref() else {
            return;
        };

        let (width, height) = window.size();

        camera.aspect = width as f32 / height as f32;
        self.draw_list.view_proj = camera.view_projection(global);

        for (transform, model_ref, material_override) in self
            .world
            .query::<(&GlobalTransform, &ModelRef, Option<&MaterialOverride>)>()
            .iter()
        {
            let Some(loaded) = self.models.get(model_ref.0) else {
                continue;
            };

            let model = transform.to_matrix();
            let override_texture =
                material_override.and_then(|o| self.textures.get(o.texture).copied());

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
