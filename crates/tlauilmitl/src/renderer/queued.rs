use std::collections::VecDeque;
use std::sync::Mutex;
use std::thread;

use crate::image::Framebuffer;
use crate::{Color, Image, Scene};

use super::{Renderer, trace_pixel};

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
        let Image { width, height } = scene.image;
        let mut buff = Framebuffer::new(width, height);

        // A queue of rows, guarded by a mutex.
        // Each thread locks and grabs next row, releases lock.
        // Only then the thread actually process the row.
        let jobs = Mutex::new(
            buff.pixels
                .chunks_mut(width)
                .enumerate()
                .collect::<VecDeque<(usize, &mut [Color])>>(),
        );

        thread::scope(|scope| {
            for _ in 0..self.workers.max(1) {
                scope.spawn(|| {
                    loop {
                        // Lock mutex only to grab next row.
                        // Drop immediately so mutex unlocks.
                        let Some((y, row)) = jobs.lock().unwrap().pop_front() else {
                            break;
                        };

                        // This section runs without holding the lock.
                        for (x, pixel) in row.iter_mut().enumerate() {
                            *pixel = trace_pixel(scene, x, y);
                        }
                    }
                });
            }
        });

        // Explicitely drop `jobs` so we can return `buff`.
        // At this point `jobs` should be empty.
        drop(jobs);

        buff
    }
}
