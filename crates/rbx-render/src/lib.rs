//! Software renderer for RustStudio viewport.
//!
//! Minimal 3D rendering: camera math, AABB rasterization, framebuffer.

pub type Vec3 = [f32; 3];

#[derive(Clone, Copy, Debug)]
pub struct Camera {
    pub position: Vec3,
    pub target: Vec3,
    pub fov: f32,
    pub aspect: f32,
    pub near: f32,
    pub far: f32,
}

impl Camera {
    pub fn new() -> Self {
        Camera {
            position: [0.0, 10.0, 20.0],
            target: [0.0, 0.0, 0.0],
            fov: 70.0,
            aspect: 16.0 / 9.0,
            near: 0.1,
            far: 1000.0,
        }
    }

    pub fn forward(&self) -> Vec3 {
        let dx = self.target[0] - self.position[0];
        let dy = self.target[1] - self.position[1];
        let dz = self.target[2] - self.position[2];
        let len = (dx * dx + dy * dy + dz * dz).sqrt();
        if len > 0.0 {
            [dx / len, dy / len, dz / len]
        } else {
            [0.0, 0.0, 1.0]
        }
    }

    pub fn orbit(&mut self, delta_x: f32, delta_y: f32, distance: f32) {
        let forward = self.forward();
        let right = [forward[2], 0.0, -forward[0]];
        let up = [0.0, 1.0, 0.0];

        self.position[0] += right[0] * delta_x + up[0] * delta_y;
        self.position[1] += right[1] * delta_x + up[1] * delta_y;
        self.position[2] += right[2] * delta_x + up[2] * delta_y;
    }
}

pub struct FrameBuffer {
    pub width: usize,
    pub height: usize,
    pub pixels: Vec<u8>, // RGBA
}

impl FrameBuffer {
    pub fn new(width: usize, height: usize) -> Self {
        FrameBuffer {
            width,
            height,
            pixels: vec![0u8; width * height * 4],
        }
    }

    pub fn clear(&mut self, r: u8, g: u8, b: u8) {
        for y in 0..self.height {
            for x in 0..self.width {
                let idx = (y * self.width + x) * 4;
                self.pixels[idx] = r;
                self.pixels[idx + 1] = g;
                self.pixels[idx + 2] = b;
                self.pixels[idx + 3] = 255;
            }
        }
    }

    pub fn set_pixel(&mut self, x: usize, y: usize, r: u8, g: u8, b: u8) {
        if x < self.width && y < self.height {
            let idx = (y * self.width + x) * 4;
            self.pixels[idx] = r;
            self.pixels[idx + 1] = g;
            self.pixels[idx + 2] = b;
            self.pixels[idx + 3] = 255;
        }
    }

    pub fn draw_box(&mut self, x: i32, y: i32, w: i32, h: i32, r: u8, g: u8, b: u8) {
        for dy in 0..h {
            for dx in 0..w {
                let px = x + dx;
                let py = y + dy;
                if px >= 0 && px < self.width as i32 && py >= 0 && py < self.height as i32 {
                    self.set_pixel(px as usize, py as usize, r, g, b);
                }
            }
        }
    }
}

pub fn render_scene(
    camera: &Camera,
    framebuffer: &mut FrameBuffer,
) {
    framebuffer.clear(32, 32, 48); // Dark blue background
    
    // Draw grid
    for i in 0..20 {
        framebuffer.draw_box(i * 50, 50, 1, 300, 50, 50, 50);
        framebuffer.draw_box(50, i * 50, 300, 1, 50, 50, 50);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_camera_new() {
        let cam = Camera::new();
        assert_eq!(cam.fov, 70.0);
    }

    #[test]
    fn test_framebuffer_new() {
        let fb = FrameBuffer::new(800, 600);
        assert_eq!(fb.width, 800);
        assert_eq!(fb.pixels.len(), 800 * 600 * 4);
    }

    #[test]
    fn test_framebuffer_clear() {
        let mut fb = FrameBuffer::new(10, 10);
        fb.clear(100, 150, 200);
        assert_eq!(fb.pixels[0], 100);
        assert_eq!(fb.pixels[1], 150);
        assert_eq!(fb.pixels[2], 200);
    }
}
