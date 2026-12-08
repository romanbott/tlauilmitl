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

/// Splits `0..height` into `workers` contiguous ranges.
/// The first `height % workers` ranges get one extra row.
fn row_ranges(height: usize, workers: usize) -> Vec<std::ops::Range<usize>> {
    todo!()
}
