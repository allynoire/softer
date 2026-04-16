use std::time::Instant;

use cgmath::Vector2;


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
}

pub struct Renderer {
    start_instant: Instant,
    pub time: f32,
    pub delta: f32,
}

pub struct RenderContext<'a> {
    pub width: i32,
    pub height: i32,
    buffer: &'a mut [u32]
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
        buffer: &mut [u32],
        drawcalls: fn(&Renderer, &mut RenderContext) -> ()
    ) {
        let mut ctx = RenderContext { width, height, buffer };
        drawcalls(&self, &mut ctx);
    }
}

impl<'a> RenderContext<'a> {
    
    #[inline]
    pub fn plot(&mut self, x: i32, y: i32, color: u32) {
        self.buffer[(x + y * self.width) as usize] = color;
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

    pub fn draw_line(
        &mut self, 
        start: Vector2<i32>, 
        end: Vector2<i32>, 
        color: Color
    ) {
   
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
}