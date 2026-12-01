use std::io::Write;
use std::sync::OnceLock;
use std::time::Instant;

use engine_core::scheduler::ScheduleId::First;
use engine_core::scheduler::Scheduler;
use engine_ecs::resource::Resource;
use engine_render::DrawList;
use engine_util::IdVec;

use crate::gpu_assets::GpuAssets;
use crate::prelude::*;


static START: OnceLock<Instant> = OnceLock::new();

pub struct AppBuilder {
    title: String,
    scheduler: Scheduler,
    world: World,
}

impl AppBuilder {
    pub fn new() -> Self {
        Self {
            title: "Engine".into(),
            scheduler: Scheduler::new(),
            world: World::new()
        }
    }
    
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
            last_cursor_options: CursorOptions::default(),

            textures: IdVec::new(),
            models: IdVec::new(),
            scheduler: self.scheduler,
            gpu_assets: GpuAssets::default()
        };

        init_logging();

        engine_platform::run(app)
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
