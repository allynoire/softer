#![deny(clippy::all)]
#![forbid(unsafe_code)]

use std::sync::Arc;
use pixels::{Pixels, SurfaceTexture};
use winit::window::{Window, WindowAttributes};
use winit::event::{StartCause, WindowEvent};
use winit::application::ApplicationHandler;
use winit::event_loop::{EventLoop, ActiveEventLoop};

const WIDTH: u32 = 32;
const HEIGHT: u32 = 32;

fn main() {
    let event_loop = EventLoop::new().unwrap();
    let mut app = App::new(WIDTH, HEIGHT);
    event_loop.run_app(&mut app)
        .expect("oh oh the render loop broke");
}

struct App {
    width: u32,
    height: u32,
    state: AppState
}

enum AppState {
    Initial,
    Running {
        window: Arc<Window>,
        pixels: Pixels<'static>
    }
}

impl App {

    fn new(width: u32, height: u32) -> Self {
        Self {
            width, height, state: AppState::Initial
        }
    }

    fn init(&mut self, window: Window) {
        let window = Arc::new(window);
        let pixels = {
            let window_size = window.inner_size();
            let surface_texture = SurfaceTexture::new(window_size.width, window_size.height, Arc::clone(&window));
            Pixels::new(self.width, self.height, surface_texture).unwrap()
        };
        self.state = AppState::Running { window: window, pixels }
    }
}

impl ApplicationHandler for App {

    fn new_events(&mut self, event_loop: &ActiveEventLoop, cause: StartCause) {
        if let StartCause::Init = cause {

            let window_attributes = WindowAttributes::default()
                .with_title("⊹˖ softr")
                .with_window_icon(None);
                // .with_fullscreen(Some(Fullscreen::Borderless(None)));

            let window = event_loop.create_window(window_attributes)
                .expect("failed to create window");

            self.init(window);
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
                let AppState::Running { window, pixels } = &mut self.state else 
                {
                    unreachable!("why aren't we running huh?");
                };

                // println!("redrawing");
                let frame = pixels.frame_mut();
                for y in 0..HEIGHT {
                    for x in 0..WIDTH {
                        let i = ((x + y * WIDTH) * 4) as usize;
                        frame[i] = (x * 255u32 / WIDTH) as u8;
                        frame[i+1] = (y * 255u32 / HEIGHT) as u8;
                        frame[i+2] = 255;
                        frame[i+3] = 255;
                    }
                }
                pixels.render().unwrap();
                window.request_redraw();
            },
            WindowEvent::Resized(size) => {
                let AppState::Running { pixels, .. } = &mut self.state else {
                    unreachable!("why aren't we running huh?");
                };
                
                pixels.resize_surface(size.width, size.height).unwrap();
            }
            _ => {}
        }
    }
    
    fn resumed(&mut self, _event_loop: &ActiveEventLoop) {
    }
}



