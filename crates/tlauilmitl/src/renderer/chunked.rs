use crate::Scene;
use crate::image::Framebuffer;

use super::Renderer;

pub struct ChunkedRenderer {
    pub workers: usize,
}

impl ChunkedRenderer {
    pub fn new(workers: usize) -> Self {
        Self { workers }
    }
}

impl Renderer for ChunkedRenderer {
    fn render(&self, scene: &Scene) -> Framebuffer {
        todo!()
    }
}
