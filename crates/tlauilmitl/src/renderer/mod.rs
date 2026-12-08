use crate::Vec3;
use crate::color::Color;
use crate::image::Framebuffer;
use crate::ray::{Hit, Ray};
use crate::scene::Scene;
use crate::surface::Surface;

mod chunked;
mod queued;
mod seq;
#[cfg(test)]
mod tests;

pub use chunked::ChunkedRenderer;
pub use queued::QueuedRenderer;
pub use seq::SequentialRenderer;

pub trait Renderer {
    fn render(&self, scene: &Scene) -> Framebuffer;
}

fn trace_pixel(scene: &Scene, x: usize, y: usize) -> Color {
    let ray = scene
        .camera
        .ray_at(scene.image.width, scene.image.height, x, y);
    match closest_hit(scene, &ray) {
        Some(hit) => shade(scene, &hit).clamped(),
        None => scene.background,
    }
}

fn closest_hit(scene: &Scene, ray: &Ray) -> Option<Hit> {
    let mut closest: Option<Hit> = None;
    let mut t_max = f64::INFINITY;

    for object in &scene.objects {
        if let Some(hit) = object.intersect(ray, 0.0, t_max) {
            closest = Some(hit);
            t_max = hit.t;
        }
    }

    closest
}

const SHADOW_OFFSET: f64 = 1e-6;

fn shade(scene: &Scene, hit: &Hit) -> Color {
    let mut color = hit.color * scene.ambient_light;

    for light in &scene.lights {
        let to_light = light.position - hit.point;

        if let Some(direction) = to_light.normalized() {
            let diffuse = direction.dot(hit.normal).max(0.0);

            if diffuse == 0.0 {
                continue;
            }

            if unobstructed(scene, hit, direction, to_light.norm()) {
                color = color + hit.color * (light.intensity * diffuse);
            }
        }
    }

    color
}

fn unobstructed(scene: &Scene, hit: &Hit, direction: Vec3, distance: f64) -> bool {
    // Move the hit point slightly along the normal so the shadow ray does not
    // immediately re-intersect the surface it starts on.
    let origin = hit.point + hit.normal * SHADOW_OFFSET;

    let shadow_ray = Ray { origin, direction };

    for object in &scene.objects {
        if object.intersect(&shadow_ray, 0.0, distance).is_some() {
            return false;
        }
    }
    true
}

/// Splits `0..height` into `workers` contiguous ranges; the first
/// `height % workers` ranges get one extra row.
fn row_ranges(height: usize, workers: usize) -> Vec<std::ops::Range<usize>> {
    todo!()
}
