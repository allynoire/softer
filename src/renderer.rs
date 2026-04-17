use core::{f32, panic};
use std::{collections::VecDeque, ops::{Div, Mul}, time::Instant};

use cgmath::{ElementWise, InnerSpace, Matrix4, Rad, SquareMatrix, Transform, Vector4, VectorSpace, perspective, vec2, vec3};

use crate::{Vec2, Vec2i, Vec3};


#[derive(Clone, Copy)]
pub struct Color(u32);


impl Color {
    pub fn rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self(u32::from_le_bytes([r, g, b, a]))
    }
    pub fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self::rgba(r, g, b, u8::MAX)
    }
    pub fn as_u32(&self) -> u32 {
        self.0
    }
    pub fn from_vec3(color: Vec3) -> Self {
        let r = (color.x.clamp(0., 1.) * 255.) as u8;
        let g = (color.y.clamp(0., 1.) * 255.) as u8;
        let b = (color.z.clamp(0., 1.) * 255.) as u8;
        Self::rgb(r, g, b)
    }
}

pub struct Renderer {
    start_instant: Instant,
    pub time: f32,
    pub delta: f32,
}


pub struct RenderContext<'a> {
    /// Width of the screen buffer
    width: i32,

    /// Height of the screen buffer
    height: i32,

    // Viewport
    x: f32, y: f32, w: f32, h: f32,

    near: f32, far: f32,
    
    /// Model matrix stack
    matrix_stack: VecDeque<Matrix4<f32>>,

    /// View transform matrix
    camera: Matrix4<f32>,

    /// Projection matrux
    projection: Matrix4<f32>,
    depth_test_enabled: bool,
    z_buffer: &'a mut[f32],
    screen_buffer: &'a mut [u32]
}

impl Renderer {
    pub fn new() -> Self {
        Self {
            start_instant: Instant::now(), 
            time: 0.,
            delta: 0.
        }
    }

    pub fn update(&mut self) {
        let time = (Instant::now() - self.start_instant).as_secs_f32();
        self.delta = time - self.time;
        self.time = time;
    }

    pub fn render(
        &self, 
        width: i32,
        height: i32,
        screen_buffer: &mut [u32],
        drawcalls: fn(&Renderer, &mut RenderContext) -> ()
    ) {
        let mut depth_buffer = vec![1.; (width * height) as usize];
        let i = Matrix4::identity();
        let mut ctx = RenderContext 
        { 
            x: 0.,
            y: height as f32,
            w: width as f32,
            h: -height as f32,
            near: 0.,
            far: 1.,
            width, 
            height,
            screen_buffer,
            depth_test_enabled: false,
            camera: i,
            projection: i,
            matrix_stack: VecDeque::from([i]),
            z_buffer: &mut depth_buffer
        };

        drawcalls(&self, &mut ctx);
    }
}

impl<'a> RenderContext<'a> {
    
    #[inline]
    pub fn plot(&mut self, x: i32, y: i32, color: u32) {
        self.screen_buffer[(x + y * self.width) as usize] = color;
    }

    pub fn with_projection(&mut self, projection: &Matrix4<f32>) {
        self.projection.clone_from(projection);
        self.near = projection.transform_vector(vec3(0., 0., -1.)).z;
        self.far = projection.transform_vector(vec3(0., 0., 1.)).z;
        println!("near: {}, far: {}", self.near, self.far);
    }

    pub fn perspective<A: Into<Rad<f32>>>(
        &mut self,
        fovy: A,
        aspect: f32,
        near: f32,
        far: f32
    ) { 
        self.projection = perspective(fovy, aspect, near, far);
        self.near = near;
        self.far = far;
        
    }

    pub fn camera(&mut self, camera: &Matrix4<f32>) {
        self.camera.clone_from(camera);
    }

    pub fn push_matrix(&mut self, matrix: &Matrix4<f32>) {
        let m = self.matrix_stack.front().unwrap();
        self.matrix_stack.push_front(matrix * m);
    }

    pub fn depth_test(&mut self, enabled: bool) {
        self.depth_test_enabled = enabled;
    }

    pub fn pop_matrix(&mut self) {
        if self.matrix_stack.len() > 1 {
            self.matrix_stack.pop_front();
        }
    }

    pub fn fill_with_garbage(&mut self) {

        for y in 0..self.height {
            for x in 0..self.width {
                let color = Color::rgb(
                    (x * 255 / self.width) as u8,
                    (y * 255 / self.height) as u8,
                    255
                );
                self.plot(x, y, color.as_u32());
            }
        }
    }

    pub fn draw_line(&mut self, start: Vec2i, end: Vec2i, color: Color) {
   
        let d = end - start;

        let dx = d.x.abs();
        let sx = d.x.signum();
        let dy = -d.y.abs();
        let sy = d.y.signum();
        
        let mut err = dx + dy;
        let mut x = start.x;
        let mut y = start.y;

        loop {
            self.plot(x, y, color.as_u32());
            let e = 2 * err;
            if e >= dy {
                if x == end.x { break; }
                err += dy;
                x += sx;
            }
            if e <= dx {
                if y == end.y { break; }
                err += dx;
                y += sy;
            }
        }
    }

    fn viewport_transform(&self, p: Vec3) -> Option<Vec2> {
        if p.x.abs() >= 1. || p.y.abs() >= 1. || p.z.abs() >= 1. { 
            return None; 
        }
        return Some(vec2(
            ((p.x + 1.) * self.w * 0.5 + self.x).floor(),
            ((p.y + 1.) * self.h * 0.5 + self.y).floor(),
        ))
    }

    pub fn model_view_projection(&self) -> Matrix4<f32> {
        self.projection * self.camera * self.matrix_stack.front().unwrap()
    }

    pub fn transform(&self, v: Vec3, mvp: &Matrix4<f32>) -> Vec3 {
        let p = mvp * v.extend(1.0);
        p.div(p.w).truncate() // perspective division
    }

    fn z_culling(&mut self, x: i32, y: i32, z: f32) -> bool {
        if self.depth_test_enabled {
            let d = &mut self.z_buffer[(x + y * self.width) as usize];

            let f = self.far;
            let n = self.near;

            let z = f.div(f - n) + z.recip() * (-f * n).div(f - n); 

            if *d < z { return true; }
            
            *d = z;
        }

        return false;
    }

    pub fn clear(&mut self, color: Color) {
        self.screen_buffer.fill(color.as_u32());
    }

    
    fn rasterize_line(&mut self, p1: Vec3, p2: Vec3, color: Color) {

        if 
            let Some(r1) = self.viewport_transform(p1) &&
            let Some(r2) = self.viewport_transform(p2)
        {

            let x1 = r1.x as i32;
            let y1 = r1.y as i32;
            let x2 = r2.x as i32;
            let y2 = r2.y as i32;
            
            let dx = (x2 - x1).abs();
            let sx = (x2 - x1).signum();
            let dy = -(y2 - y1).abs();
            let sy = (y2 - y1).signum();
            
            let mut err = dx + dy;
            let mut x = x1;
            let mut y = y1;

            loop {
                let tx = x - x1;
                let ty = y - y1;
                let t = (tx*tx + ty*ty) as f32 / (dx*dx + dy*dy) as f32;

                let p = p1.lerp(p2, t);

                if !self.z_culling(x, y, p.z) {
                    self.plot(x, y, color.as_u32());
                }

                let e = 2 * err;
                if e >= dy {
                    if x == x2 { break; }
                    err += dy;
                    x += sx;
                }
                if e <= dx {
                    if y == y2 { break; }
                    err += dx;
                    y += sy;
                }
            }

        }
    }

    fn rasterize_point(&mut self, p: Vec3, point_size: Vec2, color: Color) {

        let scale = vec2(self.w.recip(), self.h.recip());
        let p1 = p - point_size.mul_element_wise(scale).extend(0.);
        let p2 = p + point_size.mul_element_wise(scale).extend(0.);

        if 
            let Some(r1) = self.viewport_transform(p1) &&
            let Some(r2) = self.viewport_transform(p2)
        {
            let min_x = r1.x.min(r2.x) as i32;
            let max_x = r1.x.max(r2.x) as i32;
            let min_y = r1.y.min(r2.y) as i32;
            let max_y = r1.y.max(r2.y) as i32;

            for y in min_y..max_y {
                for x in min_x..max_x {
                    self.plot(x, y, color.as_u32())
                }
            }

        }

    }

    fn rasterize_triangle(&mut self, p1: Vec3, p2: Vec3, p3: Vec3, color: Color) {
        
        let n = (p2 - p1).cross(p3 - p1).normalize();

        // backface culling
        if n.z > 0. {
            return;
        }

        // TODO: implement clipping to stay in viewport or check bounds.
        // for now discard triangles the are now fully contained.
        if  
            let Some(mut r1) = self.viewport_transform(p1) &&
            let Some(mut r2) = self.viewport_transform(p2) &&
            let Some(mut r3) = self.viewport_transform(p3)
        {
            

            // TODO: implement actual triangle drawing algorithm?
            let min_x = r1.x.min(r2.x).min(r3.x) as i32;
            let max_x = r1.x.max(r2.x).max(r3.x) as i32;
            let min_y = r1.y.min(r2.y).min(r3.y) as i32;
            let max_y = r1.y.max(r2.y).max(r3.y) as i32;

            r1.add_assign_element_wise(0.5);
            r2.add_assign_element_wise(0.5);
            r3.add_assign_element_wise(0.5);

            for y in min_y..max_y { 
                for x in min_x..max_x {

                    let r = vec2(x as f32 + 0.5, y as f32 + 0.5);
                    if let Some(t) = barycentric(r1, r2, r3, r) {
                        let p = p1 * t.x + p2 * t.y + p3 * t.z;

                        if !self.z_culling(x, y, p.z) {
                            let color = vec3(-n.z, -n.z, -n.z);
                            self.plot(x, y, Color::from_vec3(color).as_u32());
                        }
                    }
                } 
            }
        }
    }

    pub fn draw_depth_buffer(&mut self) {
        assert_eq!(self.screen_buffer.len(), self.z_buffer.len());

        for (i, z) in self.z_buffer.iter().enumerate() {
            let v = (255. * z) as u8;
            self.screen_buffer[i] = Color::rgb(v, v, v).as_u32();

        }
    }

    pub fn draw_mesh(&mut self, mesh: & Mesh, color: Color) {
        let mvp = self.model_view_projection();

        for [i,j,k] in mesh.faces() {
            let p1 = self.transform(mesh.vertices[*i], &mvp);
            let p2 = self.transform(mesh.vertices[*j], &mvp);
            let p3 = self.transform(mesh.vertices[*k], &mvp);
            self.rasterize_triangle(p1, p2, p3, color);
        }
    }

    pub fn draw_wireframe(&mut self, mesh: &Mesh, color: Color) {
        let mvp = self.model_view_projection();

        for indices in mesh.faces() {
            let v2 = mesh.vertices[indices[2]];
            let mut p1 = self.transform(v2, &mvp);

            for i in indices {

                let vi = mesh.vertices[*i];
                let p2 = self.transform(vi, &mvp);

                self.rasterize_line(p1, p2, color);
                
                p1 = p2;
            }
        }
    }

    pub fn draw_vertices(&mut self, mesh: &Mesh, point_size: Vec2, color: Color) {
        let mvp = self.model_view_projection();
        for v in mesh.vertices() {
            let p = self.transform(*v, &mvp);
            self.rasterize_point(p, point_size, color);
        }
    }
}

pub struct Mesh {
    vertices: Vec<Vec3>,
    faces: Vec<[usize; 3]>
}

impl Mesh {

    pub fn vertices(&self) -> &[Vec3] {
        &self.vertices
    }

    pub fn faces(&self) -> &[[usize; 3]] {
        &self.faces
    }

    pub fn cube() -> Self {
        let mut vertices: Vec<Vec3> = Vec::with_capacity(8); 
        for z in 0..=1 {
            for y in 0..=1 {
                for x in 0..=1 {
                    vertices.push(vec3(
                        (x as f32) - 0.5, 
                        (y as f32) - 0.5, 
                        (z as f32) - 0.5
                    ))
                }
            }
        }
        let faces: Vec<[usize; 3]> = Vec::from([
            [0, 1, 3], [0, 3, 2], // front
            [4, 7, 5], [4, 6, 7], // back
            [0, 6, 4], [0, 2, 6], // left
            [1, 5, 7], [1, 7, 3], // right
            [2, 3, 7], [2, 7, 6], // top
            [0, 5, 1], [0, 4, 5], // bottom
        ]);
        return Self { vertices, faces }
    }
}

pub fn barycentric(r1: Vec2, r2: Vec2, r3: Vec2, r: Vec2) -> Option<Vec3> {

    let det = (r1 - r3).perp_dot(r2 - r3);

    let t1 = (r - r3).perp_dot(r2 - r3) / det;
    if t1 < 0. { return None }

    let t2 = (r - r3).perp_dot(r3 - r1) / det;
    if t2 < 0. { return None }

    let t3 = (r - r1).perp_dot(r1 - r2) / det;
    if t3 < 0. { return None }

    return Some(vec3(t1, t2, t3));
}