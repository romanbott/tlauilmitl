use crate::Scene;
use crate::image::Framebuffer;

use super::Renderer;

pub struct QueuedRenderer {
    pub workers: usize,
}

impl QueuedRenderer {
    pub fn new(workers: usize) -> Self {
        Self { workers }
    }
}
impl Renderer for QueuedRenderer {
    fn render(&self, scene: &Scene) -> Framebuffer {
        todo!()
    }
}
