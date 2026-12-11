use std::process::ExitCode;

use engine_core::prelude::Input;
use glam::Vec2;
use winit::application::ApplicationHandler;
use winit::event::{DeviceEvent, DeviceId, ElementState, WindowEvent};
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::window::{Window, WindowId};

use crate::window::PlatformWindow;

pub mod input;
pub mod window;

pub trait Application {
    fn init(&mut self, window: PlatformWindow);
    fn resize(&mut self, width: u32, height: u32);
    fn frame(&mut self, input: &Input) -> FrameResult;
    fn scale_factor_changed(&mut self, new: f32);
    fn close_requested(&mut self);
}

pub enum FrameResult {
    Continue,
    Exit(ExitCode),
}

struct PlatformApp<T: Application> {
    app: T,
    window: Option<PlatformWindow>,
    input: Input,

    exit_code: Option<ExitCode>,
}

impl<T: Application> ApplicationHandler for PlatformApp<T> {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }

        println!("resumed");
        let window = PlatformWindow::new(
            event_loop
                .create_window(Window::default_attributes())
                .expect("failed to create window"),
        );

        self.app.init(window.clone());
        window.request_redraw();
        self.window = Some(window);
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::Resized(size) => {
                self.app.resize(size.width, size.height);
            }

            WindowEvent::ScaleFactorChanged {
                scale_factor,
                inner_size_writer: _,
            } => {
                self.app.scale_factor_changed(scale_factor as f32);
            }

            WindowEvent::Focused(false) => self.input.clear(),

            WindowEvent::KeyboardInput {
                event,
                is_synthetic,
                ..
            } => {
                let pressed = event.state.is_pressed();

                if is_synthetic && pressed {
                    return;
                }

                if let Some(key) = input::translate_key(event.physical_key) {
                    if pressed {
                        self.input.key_down(key);
                    } else {
                        self.input.key_up(key);
                    }
                }
            }

            WindowEvent::CursorMoved { position, .. } => {
                self.input.set_cursor_position(Some(glam::Vec2::new(
                    position.x as f32,
                    position.y as f32,
                )));
            }
            WindowEvent::CursorLeft { .. } => {
                self.input.set_cursor_position(None);
            }
            WindowEvent::MouseInput { state, button, .. } => {
                if let Some(button) = input::translate_mouse_button(button) {
                    match state {
                        ElementState::Pressed => self.input.mouse_down(button),
                        ElementState::Released => self.input.mouse_up(button),
                    }
                }
            }

            WindowEvent::RedrawRequested => {
                let result = self.app.frame(&self.input);
                self.input.next_frame();
                
                if let FrameResult::Exit(e) = result {
                    self.exit_code = Some(e);
                    event_loop.exit();
                    
                    return
                }
                
                if let Some(window) = &self.window {
                    window.request_redraw();
                }
            }

            WindowEvent::CloseRequested => {
                log::info!("winit requested close");
                self.app.close_requested();
            }

            _ => {}
        }
    }

    fn device_event(&mut self, _: &ActiveEventLoop, _: DeviceId, event: DeviceEvent) {
        if let DeviceEvent::MouseMotion { delta } = event {
            self.input
                .add_mouse_delta(Vec2::new(delta.0 as f32, delta.1 as f32));
        }
    }
}

pub fn run<T: Application>(app: T) -> ExitCode {
    let event_loop = EventLoop::new().expect("failed to create event loop");

    let mut platform = PlatformApp {
        app,
        window: None,
        input: Input::new(),

        exit_code: None,
    };

    event_loop.run_app(&mut platform).expect("event loop error");
    platform.exit_code.unwrap_or(ExitCode::SUCCESS)
}
