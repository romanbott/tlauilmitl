use crate::image::Framebuffer;
use crate::{Image, Scene};

use super::{Renderer, trace_pixel};

pub struct SequentialRenderer;

impl Renderer for SequentialRenderer {
    fn render(&self, scene: &Scene) -> Framebuffer {
        let Image { width, height } = scene.image;
        let mut buff = Framebuffer::new(width, height);

        for y in 0..height {
            for x in 0..width {
                buff.set(x, y, trace_pixel(scene, x, y));
            }
        }

        buff
    }
}
