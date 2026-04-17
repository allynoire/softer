#![deny(clippy::all)]
// #![forbid(unsafe_code)]

use core::slice;
use std::sync::Arc;
use cgmath::{Deg, Matrix4, Rad, perspective, point3, vec2, vec3};
use pixels::{Pixels, SurfaceTexture};
use softer::renderer::{Color, Mesh};
use winit::platform::windows::{IconExtWindows, WindowAttributesExtWindows};
use winit::window::{Icon, Window, WindowAttributes};
use winit::event::{StartCause, WindowEvent};
use winit::application::ApplicationHandler;
use winit::event_loop::{EventLoop, ActiveEventLoop};

const WIDTH: i32 = 170;
const HEIGHT: i32 = 100;
const TITLE: &str = "𑣲₍ softer ՞. .՞𐦯";
const ICON: &[u8] = include_bytes!("../icon.raw");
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
            
            let icon = Icon::from_rgba(Vec::from(ICON), 32, 32).ok();
            let window_attributes = WindowAttributes::default()
                .with_title(TITLE)
                .with_window_icon(None)
                .with_window_icon(icon.clone())
                .with_taskbar_icon(icon);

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
                        let aspect = (WIDTH as f32) / (HEIGHT as f32);

                        let camera = Matrix4::look_at_rh(
                            point3(0., 1., 2.), 
                            point3(0., 0., 0.), 
                            vec3(0., 1., 0.)
                        );

                        let rotation = Rad(r.time);
                        let bob = r.time.sin() * 0.2;

                        // set matricies
                        ctx.perspective(Deg(60.), aspect, 0.1, 1000.);
                        ctx.camera(&camera);

                        ctx.depth_test(true);
                 
                        let mesh: Mesh = Mesh::cube();
                            
                        ctx.clear(Color::rgb(0, 0, 0));


                        ctx.push_matrix(&(
                            Matrix4::from_translation(vec3(0.30, bob, 0.)) *
                            Matrix4::from_angle_y(rotation)
                        ));
                        ctx.draw_mesh(&mesh, Color::rgb(246, 9, 9));
                        ctx.pop_matrix();
                        ctx.push_matrix(&(
                            Matrix4::from_translation(vec3(-0.30, -bob, 0.2)) *
                            Matrix4::from_angle_y(-rotation)
                        ));
                        ctx.draw_mesh(&mesh, Color::rgb(9, 88, 246));
                        // ctx.depth_test(false);
                        ctx.draw_wireframe(&mesh, Color::rgb(0, 255, 0));
                        ctx.draw_vertices(&mesh, vec2(3., 3.), Color::rgb(255, 0, 255));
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
