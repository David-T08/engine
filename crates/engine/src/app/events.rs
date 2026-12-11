use engine_platform::{Application, FrameResult};
use engine_platform::window::PlatformWindow;

use crate::prelude::*;

impl Application for App {
    fn init(&mut self, window: PlatformWindow) {
        self.setup(window);
    }

    fn frame(&mut self, input: &Input) -> FrameResult {
        self.tick(input)
    }

    fn resize(&mut self, width: u32, height: u32) {
        self.resize(width, height);
    }

    fn scale_factor_changed(&mut self, new: f32) {
        let mut window = self.world.resource_mut::<Window>();
        window.set_scale_factor(new);
    }

    fn close_requested(&mut self) {
        self.world.resource_mut::<Messages<WindowCloseRequested>>().write(WindowCloseRequested {});
    }
}
