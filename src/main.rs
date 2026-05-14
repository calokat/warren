pub mod scene;
pub mod triangle;
pub mod vertex;

use std::f32::consts::PI;
use std::num::NonZeroU32;
use std::path::Path;
use std::rc::Rc;

use glam::{Mat4, Vec2, Vec2Swizzles, Vec3, Vec3Swizzles};
use softbuffer::{Context, Surface};
use winit::application::ApplicationHandler;
use winit::dpi::PhysicalSize;
use winit::event::{StartCause, WindowEvent};
use winit::event_loop::{ActiveEventLoop, EventLoop, OwnedDisplayHandle};
use winit::keyboard::Key;
use winit::platform::modifier_supplement::KeyEventExtModifierSupplement;
use winit::window::{Window, WindowId};

use crate::scene::Scene;
use crate::triangle::Triangle;
use crate::vertex::Vertex;

#[derive(Clone, Copy, Debug)]
pub struct Color {
    r: u32,
    g: u32,
    b: u32,
}

#[derive(Debug, Clone, Copy)]
enum RenderMode {
    Lines,
    Triangles,
}

#[derive(Clone, Copy)]
struct AABB {
    min: Vec2,
    max: Vec2,
}

impl AABB {
    pub fn from_triangle(a: Vec2, b: Vec2, c: Vec2) -> Self {
        let min_x = a.x.min(b.x.min(c.x));
        let min_y = a.y.min(b.y.min(c.y));

        let max_x = a.x.max(b.x.max(c.x));
        let max_y = a.y.max(b.y.max(c.y));

        Self {
            min: Vec2 { x: min_x, y: min_y },
            max: Vec2 { x: max_x, y: max_y },
        }
    }
}

fn main() {
    let event_loop = EventLoop::new().unwrap();
    let context = Context::new(event_loop.owned_display_handle()).unwrap();
    let mut app = App {
        context,
        state: AppState::Initial,
        scene: Scene::new(Path::new("assets/knight.glb")),
        render_mode: RenderMode::Triangles,
    };
    event_loop.run_app(&mut app).unwrap();
}

#[derive(Debug)]
struct App {
    context: Context<OwnedDisplayHandle>,
    state: AppState,
    scene: Scene,
    render_mode: RenderMode,
}

#[derive(Debug)]
enum AppState {
    Initial,
    Suspended {
        window: Rc<Window>,
    },
    Running {
        window: Rc<Window>,
        surface: Surface<OwnedDisplayHandle, Rc<Window>>,
    },
}

impl ApplicationHandler for App {
    fn new_events(&mut self, event_loop: &ActiveEventLoop, cause: StartCause) {
        if let StartCause::Init = cause {
            // Create window on startup.
            let window_attrs = Window::default_attributes();
            let window = event_loop
                .create_window(window_attrs)
                .expect("failed creating window");
            self.state = AppState::Suspended {
                window: Rc::new(window),
            };
        }
    }

    fn resumed(&mut self, _event_loop: &ActiveEventLoop) {
        // Create or re-create the surface.
        let AppState::Suspended { window } = &mut self.state else {
            unreachable!("got resumed event while not suspended");
        };
        let mut surface =
            Surface::new(&self.context, window.clone()).expect("failed creating surface");

        // TODO: https://github.com/rust-windowing/softbuffer/issues/106
        let size = window.inner_size();
        if let (Some(width), Some(height)) =
            (NonZeroU32::new(size.width), NonZeroU32::new(size.height))
        {
            // Resize surface
            surface.resize(width, height).unwrap();
        }

        self.state = AppState::Running {
            surface,
            window: window.clone(),
        };
    }

    fn suspended(&mut self, _event_loop: &ActiveEventLoop) {
        // Drop the surface.
        let AppState::Running { surface, window: _ } = &mut self.state else {
            unreachable!("got resumed event while not running");
        };
        let window = surface.window().clone();
        self.state = AppState::Suspended { window };
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        window_id: WindowId,
        event: WindowEvent,
    ) {
        let AppState::Running { surface, window } = &mut self.state else {
            unreachable!("got window event while suspended");
        };

        if surface.window().id() != window_id {
            return;
        }

        match event {
            WindowEvent::Resized(size) => {
                if let (Some(width), Some(height)) =
                    (NonZeroU32::new(size.width), NonZeroU32::new(size.height))
                {
                    // Resize surface
                    surface.resize(width, height).unwrap();
                }
            }
            WindowEvent::RedrawRequested => {
                let dims = window.inner_size();
                let mut depth_buffer: Vec<f32> =
                    vec![f32::INFINITY; (dims.width * dims.height) as usize];

                surface.buffer_mut().unwrap().iter_mut().for_each(|u| {
                    *u = 0;
                });
                let proj = Mat4::perspective_rh(
                    PI / 4.0,
                    dims.width as f32 / dims.height as f32,
                    1.0,
                    25.0,
                );
                for tri in self.scene.triangles().iter() {
                    let tri = *tri
                        * Mat4::from_rotation_y(PI)
                        * Mat4::from_rotation_x(PI / 4.0)
                        * glam::Mat4::from_translation(Vec3::new(0.0, -1.0, -2.0));
                    let tri = tri.project(proj);
                    match self.render_mode {
                        RenderMode::Lines => {
                            Self::line(surface, window, tri.a, tri.b, &mut depth_buffer);
                            Self::line(surface, window, tri.b, tri.c, &mut depth_buffer);
                            Self::line(surface, window, tri.a, tri.c, &mut depth_buffer);
                        }
                        RenderMode::Triangles => {
                            Self::triangle(
                                surface,
                                window,
                                tri,
                                Color { r: 255, g: 0, b: 0 },
                                &mut depth_buffer,
                            );
                        }
                    };
                }
                // Send the buffer to the compositor.
                surface.buffer_mut().unwrap().present().unwrap();
            }
            WindowEvent::CloseRequested => {
                event_loop.exit();
            }
            WindowEvent::KeyboardInput {
                device_id: _device_id,
                event,
                is_synthetic: _is_synthetic,
            } => {
                if event.key_without_modifiers().as_ref() == Key::Character("x") && !event.repeat {
                    self.render_mode = match self.render_mode {
                        RenderMode::Lines => RenderMode::Triangles,
                        RenderMode::Triangles => RenderMode::Lines,
                    };
                    window.request_redraw();
                }
            }
            _ => {}
        }
    }
}

fn signed_triangle_area(a: Vec2, b: Vec2, c: Vec2) -> f32 {
    return 0.5
        * ((b.y - a.y) * (b.x + a.x) + (c.y - b.y) * (c.x + b.x) + (a.y - c.y) * (a.x + c.x));
}

fn ndc_to_physical(p: &Vec3, dims: PhysicalSize<u32>) -> Vec2 {
    Vec2::new(
        (p.x + 1.0) * 0.5 * dims.width as f32,
        (1.0 - p.y) * 0.5 * dims.height as f32,
    )
}

impl App {
    fn line(
        surface: &mut Surface<OwnedDisplayHandle, Rc<Window>>,
        window: &mut Rc<Window>,
        begin: Vertex,
        end: Vertex,
        depth_buffer: &mut Vec<f32>,
    ) {
        let dims = window.inner_size();
        let (screen_begin, screen_end) = (
            ndc_to_physical(&begin.position, dims),
            ndc_to_physical(&end.position, dims),
        );
        let steep =
            (end.position.x - begin.position.x).abs() < (end.position.y - begin.position.y).abs();
        let (begin, end) = if steep {
            (
                Vertex {
                    position: screen_begin.yx().extend(begin.position.z),
                    ..begin
                },
                Vertex {
                    position: screen_end.yx().extend(end.position.z),
                    ..end
                },
            )
        } else {
            (
                Vertex {
                    position: screen_begin.extend(begin.position.z),
                    ..begin
                },
                Vertex {
                    position: screen_end.extend(end.position.z),
                    ..end
                },
            )
        };
        let (begin, end) = if begin.position.x < end.position.x {
            (begin, end)
        } else {
            (end, begin)
        };
        let mut drawer = begin;
        while drawer.position.x < end.position.x {
            let t = (drawer.position.x - begin.position.x) / (end.position.x - begin.position.x);
            drawer.position.y = begin.position.y + (t * (end.position.y - begin.position.y));
            let lerped = begin.lerp(&end, t);
            let lerped = if steep {
                Vertex {
                    position: lerped.position.yxz(),
                    ..lerped
                }
            } else {
                lerped
            };
            let idx = lerped.position.x as usize + dims.width as usize * lerped.position.y as usize;
            if idx < depth_buffer.len() && lerped.position.z < depth_buffer[idx] {
                depth_buffer[idx] = lerped.position.z;
                Self::put_color(surface, window, lerped, begin.color);
            }
            drawer.position.x += 1.0;
        }
    }

    fn triangle(
        surface: &mut Surface<OwnedDisplayHandle, Rc<Window>>,
        window: &mut Rc<Window>,
        tri: Triangle,
        color: Color,
        depth_buffer: &mut Vec<f32>,
    ) {
        let dims = window.inner_size();
        let (a, b, c) = (
            ndc_to_physical(&tri.a.position, dims),
            ndc_to_physical(&tri.b.position, dims),
            ndc_to_physical(&tri.c.position, dims),
        );

        let aabb = AABB::from_triangle(a, b, c);
        let total_area = signed_triangle_area(a, b, c);
        if total_area > 0.0 {
            return;
        }
        let mut x = aabb.min.x.floor();
        while x <= aabb.max.x {
            let mut y = aabb.min.y.floor();
            while y <= aabb.max.y {
                let p = Vec2 { x, y };
                let alpha = signed_triangle_area(p, b, c) / total_area;
                let beta = signed_triangle_area(p, c, a) / total_area;
                let gamma = signed_triangle_area(p, a, b) / total_area;
                if alpha >= 0.0 && beta >= 0.0 && gamma >= 0.0 {
                    let depth = alpha * tri.a.position.z
                        + beta * tri.b.position.z
                        + gamma * tri.c.position.z;
                    let x_u: usize = unsafe { x.round().to_int_unchecked() };
                    let y_u: usize = unsafe { y.round().to_int_unchecked() };
                    if x >= 0.0
                        && y >= 0.0
                        && x_u < dims.width as usize
                        && y_u < dims.height as usize
                        && depth < depth_buffer[x_u + (dims.width as usize * y_u)]
                    {
                        if x_u < dims.width as usize && y_u < dims.height as usize {
                            depth_buffer[x_u + (dims.width as usize * y_u)] = depth;
                            let sample = Vertex {
                                position: Vec3::new(x, y, depth),
                                ..tri.sample(alpha, beta, gamma)
                            };
                            Self::put_color(surface, window, sample, color);
                        }
                    }
                }
                y += 1.0;
            }
            x += 1.0;
        }
    }

    fn put_color(
        surface: &mut Surface<OwnedDisplayHandle, Rc<Window>>,
        window: &mut Rc<Window>,
        sample: Vertex,
        color: Color,
    ) {
        let mut buffer = surface.buffer_mut().unwrap();
        let pos_x: usize = unsafe { sample.position.x.round().to_int_unchecked() };
        let pos_y: usize = unsafe { sample.position.y.round().to_int_unchecked() };
        let size = window.inner_size();
        if pos_x >= size.width as usize || pos_y >= size.height as usize {
            return;
        }
        let light_vector = Vec3::new(0.0, 0.0, -1.0);
        let cosine = sample.normal.dot(light_vector).abs();
        let specular_reflection = light_vector.reflect(sample.normal).normalize();
        let specular_highlight = specular_reflection
            .dot(-sample.position.normalize())
            .abs()
            .powf(16.0)
            * 128.0;
        buffer[pos_x + (size.width as usize * pos_y)] =
            (255.0f32.min(color.r as f32 * cosine + specular_highlight) as u32) << 16
                | (255.0f32.min(color.g as f32 * cosine + specular_highlight) as u32 + 36) << 8
                | (255.0f32.min(color.b as f32 * cosine + specular_highlight) as u32 + 28);
    }
}
