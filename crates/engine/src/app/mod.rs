pub mod builder;
mod events;


use std::process::ExitCode;

pub use builder::AppBuilder;
use engine_core::scheduler::Scheduler;
use engine_platform::window::PlatformWindow;
use engine_platform::FrameResult;
use engine_render::{DrawList, Renderer, TextureId};
use engine_util::IdVec;

use crate::extract::extract;
use crate::gpu_assets::{GpuAssets, LoadedModel, build_gpu_assets, upload_text_atlas};
use crate::prelude::*;

pub struct App {
    title: String,
    window: Option<PlatformWindow>,
    renderer: Option<Renderer>,
    draw_list: DrawList,
    last_cursor_options: CursorOptions,

    scheduler: Scheduler,
    world: World,

    gpu_assets: GpuAssets,
    app_exit_cursor: usize,
}

impl App {
    pub fn builder() -> AppBuilder {
        AppBuilder::new()
    }
}

impl App {
    pub(crate) fn setup(&mut self, window: PlatformWindow) {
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
        engine_ui::install(&mut self.world, &mut self.scheduler);

        self.scheduler.run(ScheduleId::First, &mut self.world);
        self.scheduler.run(ScheduleId::Startup, &mut self.world);
    }

    pub(crate) fn tick(&mut self, input: &Input) -> FrameResult {
        *self.world.resource_mut::<Input>() = *input;

        let Some(renderer) = self.renderer.as_mut() else {
            return FrameResult::Continue;
        };

        self.scheduler.run(ScheduleId::First, &mut self.world);

        build_gpu_assets(&self.world, renderer, &mut self.gpu_assets);
        upload_text_atlas(&self.world, renderer, &mut self.gpu_assets);

        self.scheduler.run(ScheduleId::PreUpdate, &mut self.world);

        let delta = self.world.resource::<Time>().delta();
        let steps = self.world.resource_mut::<FixedTime>().accumulate(delta);

        for _ in 0..steps {
            self.scheduler.run(ScheduleId::FixedUpdate, &mut self.world)
        }

        self.scheduler.run(ScheduleId::Update, &mut self.world);
        self.scheduler.run(ScheduleId::PostUpdate, &mut self.world);
        self.scheduler.run(ScheduleId::Last, &mut self.world);

        extract(&self.world, &self.gpu_assets, &mut self.draw_list);

        match renderer.render(&self.draw_list) {
            Ok(_) => {}
            Err(e) => {
                log::error!("{e}");
                return FrameResult::Exit(ExitCode::FAILURE)
            }
        }

        let (draw_calls, mesh_instances, ui_instances) = renderer.stats();
        *self.world.resource_mut::<RenderStats>() = RenderStats {
            draw_calls,
            mesh_instances,
            ui_instances,
        };

        let cursor_options = *self.world.resource::<CursorOptions>();
        if cursor_options != self.last_cursor_options {
            if let Some(window) = self.window.as_ref() {
                window.set_cursor_locked(cursor_options.locked);
                self.last_cursor_options = cursor_options;
            }
        }

        let messages = self.world.resource::<Messages<AppExit>>();
        let exit = messages.read_from(self.app_exit_cursor).last().copied();
        self.app_exit_cursor = messages.count();
        
        if let Some(exit) = exit {
            return FrameResult::Exit(match exit {
                AppExit::Success => ExitCode::SUCCESS,
                AppExit::Error(code) => ExitCode::from(code),
            });
        }

        FrameResult::Continue
    }

    pub(crate) fn resize(&mut self, width: u32, height: u32) {
        self.world.resource_mut::<Window>().set_size(Vec2::new(width as f32, height as f32));

        if let Some(r) = self.renderer.as_mut() {
            r.resize(width, height);
        }
    }
}
