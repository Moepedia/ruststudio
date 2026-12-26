//! RGBA CPU framebuffer plus binary PPM export.

use std::io;
use std::path::Path;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FrameBuffer {
    pub width: usize,
    pub height: usize,
    /// RGBA8, row-major, top-left origin.
    pub pixels: Vec<u8>,
}

impl FrameBuffer {
    pub fn new(width: usize, height: usize, clear: [u8; 3]) -> Self {
        let width = width.max(1);
        let height = height.max(1);
        let mut fb = FrameBuffer { width, height, pixels: vec![0; width * height * 4] };
        fb.clear(clear);
        fb
    }

    pub fn clear(&mut self, rgb: [u8; 3]) {
        for px in self.pixels.chunks_exact_mut(4) {
            px[0] = rgb[0];
            px[1] = rgb[1];
            px[2] = rgb[2];
            px[3] = 255;
        }
    }

    #[inline]
    pub fn set_pixel(&mut self, x: usize, y: usize, rgb: [u8; 3]) {
        if x < self.width && y < self.height {
            let i = (y * self.width + x) * 4;
            self.pixels[i] = rgb[0];
            self.pixels[i + 1] = rgb[1];
            self.pixels[i + 2] = rgb[2];
            self.pixels[i + 3] = 255;
        }
    }

    pub fn get_pixel(&self, x: usize, y: usize) -> Option<[u8; 4]> {
        if x >= self.width || y >= self.height {
            return None;
        }
        let i = (y * self.width + x) * 4;
        Some([self.pixels[i], self.pixels[i + 1], self.pixels[i + 2], self.pixels[i + 3]])
    }

    pub fn pixel_count_with(&self, pred: impl Fn([u8; 4]) -> bool) -> usize {
        self.pixels.chunks_exact(4).filter(|p| pred([p[0], p[1], p[2], p[3]])).count()
    }

    /// Encode the framebuffer as a binary PPM (P6) byte stream.
    pub fn to_ppm(&self) -> Vec<u8> {
        let header = format!("P6\n{} {}\n255\n", self.width, self.height);
        let mut out = Vec::with_capacity(header.len() + self.width * self.height * 3);
        out.extend_from_slice(header.as_bytes());
        for px in self.pixels.chunks_exact(4) {
            out.push(px[0]);
            out.push(px[1]);
            out.push(px[2]);
        }
        out
    }

    /// Write a binary PPM (P6) file.
    pub fn write_ppm(&self, path: impl AsRef<Path>) -> io::Result<()> {
        std::fs::write(path, self.to_ppm())
    }
}
