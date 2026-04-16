#![deny(clippy::all)]
// #![forbid(unsafe_code)]

use core::slice;
use std::f32::consts::PI;
use std::ops::Sub;
use std::sync::Arc;
use pixels::{Pixels, SurfaceTexture};
use softer::renderer::Color;
use winit::window::{Window, WindowAttributes};
use winit::event::{StartCause, WindowEvent};
use winit::application::ApplicationHandler;
use winit::event_loop::{EventLoop, ActiveEventLoop};

const WIDTH: i32 = 340;
const HEIGHT: i32 = 200;

fn main() {
    let event_loop = EventLoop::new().unwrap();
    event_loop.run_app(&mut App::new())
        .expect("oh oh the event loop broke");
}

struct App {
    state: AppState
}

struct AppContext {
    window: Arc<Window>,
    pixels: Pixels<'static>,
    renderer: softer::renderer::Renderer
}

enum AppState {
    Initial,
    Running(AppContext)
}

impl App {

    fn new() -> Self {
        Self { state: AppState::Initial }
    }

}

impl AppContext {

    fn new(window: Window) -> Self {
        let window = Arc::new(window);
        let pixels = {
            let window_size = window.inner_size();
            let surface_texture = SurfaceTexture::new(window_size.width, window_size.height, Arc::clone(&window));
            Pixels::new(WIDTH as u32, HEIGHT as u32, surface_texture).unwrap()
        };
        let renderer = softer::renderer::Renderer::new();

        Self {
            window, pixels, renderer
        }
    }

}


impl ApplicationHandler for App {

    fn new_events(&mut self, event_loop: &ActiveEventLoop, cause: StartCause) {
        if let StartCause::Init = cause {

            let window_attributes = WindowAttributes::default()
                .with_title("⊹˖ softr")
                .with_window_icon(None);

            let window = event_loop.create_window(window_attributes)
                .expect("failed to create window");

            self.state = AppState::Running(AppContext::new(window))
        }
    }

    fn window_event(
        &mut self,
        event_loop: &winit::event_loop::ActiveEventLoop,
        _window_id: winit::window::WindowId,
        event: WindowEvent,
    ) {
        match event {
            WindowEvent::CloseRequested => {
                event_loop.exit();
            }
            WindowEvent::RedrawRequested => {

                if let AppState::Running(ctx) = &mut self.state {
                    
                    let frame = ctx.pixels.frame_mut();
                    let buffer = unsafe {
                        slice::from_raw_parts_mut(
                            frame.as_mut_ptr() as *mut u32,
                            frame.len() / 4
                        )
                    };

                    ctx.renderer.update();
                    ctx.renderer.render(WIDTH, HEIGHT, buffer, |r, ctx| {
                        ctx.fill_with_garbage();
                        let length = WIDTH.min(HEIGHT).sub(2) as f32 / 2.;
                        let angle: f32 = PI * 2. * r.time * 0.05;
                        
                        let start = vec2(ctx.width / 2, ctx.height / 2);
                        let end = start + vec2(
                            (angle.cos() * length) as i32, 
                            (angle.sin() * length) as i32
                        );
                        ctx.draw_line(start, end, Color::rgb(255, 0, 0));
                    });

                    ctx.pixels.render().unwrap();
                    ctx.window.request_redraw();
                }

            },
            WindowEvent::Resized(size) => {
                if let AppState::Running(ctx) = &mut self.state {
                    ctx.pixels.resize_surface(size.width, size.height)
                        .unwrap();
                }
            }
            _ => {}
        }
    }
    
    fn resumed(&mut self, _event_loop: &ActiveEventLoop) {
    }
}
