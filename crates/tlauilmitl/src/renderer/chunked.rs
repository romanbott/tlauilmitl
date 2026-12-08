use std::thread;

use crate::image::Framebuffer;
use crate::{Color, Image, Scene};

use super::{Renderer, trace_pixel};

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
        let Image { width, height } = scene.image;
        let mut buff = Framebuffer::new(width, height);

        thread::scope(|scope| {
            let mut rest: &mut [Color] = &mut buff.pixels;

            for range in row_ranges(height, self.workers) {
                let rows = range.len();
                let (chunk, tail) = rest.split_at_mut(rows * width);
                rest = tail;

                if rows == 0 {
                    continue;
                }

                scope.spawn(move || render_rows(scene, chunk, range.start, width));
            }
        });

        buff
    }
}

/// Writes one worker's contiguous block, row by row.
/// This is the actual workload for each thread
fn render_rows(scene: &Scene, chunk: &mut [Color], start_y: usize, width: usize) {
    for (offset, row) in chunk.chunks_mut(width).enumerate() {
        let y = start_y + offset;

        for (x, pixel) in row.iter_mut().enumerate() {
            *pixel = trace_pixel(scene, x, y);
        }
    }
}

/// Splits `0..height` into `workers` contiguous ranges.
/// The first `height % workers` ranges get one extra row.
pub fn row_ranges(height: usize, workers: usize) -> Vec<std::ops::Range<usize>> {
    let workers = workers.max(1);

    let base_work = height / workers;

    let extra = height % workers;

    let mut ranges = Vec::with_capacity(workers);

    let mut range_start = 0;
    for index in 0..workers {
        let range_len = if index < extra {
            base_work + 1
        } else {
            base_work
        };

        ranges.push(range_start..range_start + range_len);
        range_start += range_len
    }

    ranges
}
