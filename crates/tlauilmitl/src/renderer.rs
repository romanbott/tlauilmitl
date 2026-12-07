use crate::color::Color;
use crate::image::Framebuffer;
use crate::ray::{Hit, Ray};
use crate::scene::Scene;
use crate::surface::Surface;
use crate::{Image, Vec3};

pub trait Renderer {
    fn render(&self, scene: &Scene) -> Framebuffer;
}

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

pub struct QueuedRenderer {
    pub workers: usize,
}

impl QueuedRenderer {
    fn new(workers: usize) -> Self {
        Self { workers }
    }
}

impl Renderer for QueuedRenderer {
    fn render(&self, scene: &Scene) -> Framebuffer {
        todo!()
    }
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

#[cfg(test)]
mod tests {
    use crate::camera::Camera;
    use crate::color::Color;
    use crate::image::Image;
    use crate::light::Light;
    use crate::parse_scene;
    use crate::renderer::{ChunkedRenderer, QueuedRenderer, Renderer, SequentialRenderer};
    use crate::scene::Scene;
    use crate::surface::{Object, Plane, Sphere};

    const SAMPLE_SCENE: &str = r#"
    {
        "imagen": { "ancho": 4, "alto": 3 },
        "camara": {
            "posicion": [0, 1, 3],
            "mira_a": [0, 0, -3],
            "fov": 60
        },
        "fondo": [0.6, 0.8, 1.0],
        "luz_ambiental": 0.1,
        "luces": [
            { "posicion": [5, 5, 0], "intensidad": 1.0 }
        ],
        "objetos": [
            {
                "tipo": "esfera",
                "centro": [0, 0, -3],
                "radio": 1,
                "color": [0.9, 0.3, 0.2]
            },
            {
                "tipo": "plano",
                "punto": [0, -1, 0],
                "normal": [0, 1, 0],
                "color": [0.8, 0.8, 0.8]
            }
        ]
    }
    "#;

    fn gray(v: f64) -> Color {
        Color { r: v, g: v, b: v }
    }

    fn scene(objects: Vec<Object>, lights: Vec<Light>, ambient: f64) -> Scene {
        Scene {
            image: Image {
                width: 1,
                height: 1,
            },
            camera: Camera::new([0., 0., 5.].into(), [0., 0., 0.].into(), 60.),
            background: gray(0.75),
            ambient_light: ambient,
            lights,
            objects,
        }
    }

    fn sphere(color: Color) -> Object {
        Object::Sphere(Sphere {
            center: [0., 0., 0.].into(),
            radius: 1.0,
            color,
        })
    }

    fn light(position: [f64; 3], intensity: f64) -> Light {
        Light {
            position: position.into(),
            intensity,
        }
    }

    // Forces the entire pipeline
    #[test]
    fn test_renders_single_lit_pixel() {
        // N.L = 1 exactly: 0.5 * (0.25 + 0.5 * 1.0) = 0.375.
        let scene = scene(
            vec![sphere(gray(0.5))],
            vec![light([0., 0., 6.], 0.5)],
            0.25,
        );

        let framebuffer = SequentialRenderer.render(&scene);

        assert_eq!(framebuffer.width, 1);
        assert_eq!(framebuffer.height, 1);
        assert_eq!(framebuffer.get(0, 0), gray(0.375));
    }

    // Forces the miss branch: background fill.
    #[test]
    fn test_renders_background_when_nothing_hit() {
        let scene = scene(vec![], vec![], 0.25);

        let framebuffer = SequentialRenderer.render(&scene);

        assert_eq!(framebuffer.get(0, 0), gray(0.75));
    }

    // Forces the Lambert max(0, N.L) rejection.
    #[test]
    fn test_light_behind_surface_contributes_zero() {
        // Light beyond the sphere: N.L = -1, clamped to 0 by Lambert.
        // Ambient only: 0.5 * 0.25 = 0.125.
        let scene = scene(
            vec![sphere(gray(0.5))],
            vec![light([0., 0., -5.], 0.5)],
            0.25,
        );

        let framebuffer = SequentialRenderer.render(&scene);

        assert_eq!(framebuffer.get(0, 0), gray(0.125));
    }

    // Forces the spec's [0, 1] clamp on the final color.
    #[test]
    fn test_components_are_clamped() {
        // 1.0 * 0.75 + 1.0 * 0.5 = 1.25 -> clamped to 1.0.
        let scene = scene(
            vec![sphere(gray(1.0))],
            vec![light([0., 0., 6.], 0.5)],
            0.75,
        );

        let framebuffer = SequentialRenderer.render(&scene);

        assert_eq!(framebuffer.get(0, 0), gray(1.0));
    }

    #[test]
    fn test_framebuffer_matches_scene_dimensions() {
        let scene = Scene {
            image: Image {
                width: 3,
                height: 2,
            },
            camera: Camera::new([0., 0., 5.].into(), [0., 0., 0.].into(), 60.),
            background: gray(0.75),
            ambient_light: 0.25,
            lights: vec![],
            objects: vec![],
        };

        let framebuffer = SequentialRenderer.render(&scene);

        assert_eq!(framebuffer.width, 3);
        assert_eq!(framebuffer.height, 2);
        for y in 0..2 {
            for x in 0..3 {
                assert_eq!(framebuffer.get(x, y), gray(0.75));
            }
        }
    }

    #[test]
    fn test_oblique_light_contributes_its_angle() {
        let scene = scene(vec![sphere(gray(1.0))], vec![light([0., 3., 5.], 0.5)], 0.0);

        let framebuffer = SequentialRenderer.render(&scene);

        assert_eq!(framebuffer.get(0, 0), gray(0.4));
    }

    #[test]
    fn test_shadowed_point_receives_no_diffuse() {
        let blocker = Object::Sphere(Sphere {
            center: [0., 1.5, 3.].into(),
            radius: 0.5,
            color: gray(0.9),
        });

        let scene = scene(
            vec![sphere(gray(0.5)), blocker],
            vec![light([0., 3., 5.], 0.5)],
            0.25,
        );

        let framebuffer = SequentialRenderer.render(&scene);

        assert_eq!(framebuffer.get(0, 0), gray(0.125));
    }

    #[test]
    fn test_sequential_vs_chunked() {
        let scene = parse_scene(SAMPLE_SCENE).expect("sample scene should parse");

        let seq_fb = SequentialRenderer.render(&scene);
        let chunked_fb = ChunkedRenderer::new(4).render(&scene);

        assert_eq!(seq_fb, chunked_fb);
    }

    #[test]
    fn test_sequential_vs_queued() {
        let scene = parse_scene(SAMPLE_SCENE).expect("sample scene should parse");

        let seq_fb = SequentialRenderer.render(&scene);
        let queued_fb = QueuedRenderer::new(4).render(&scene);

        assert_eq!(seq_fb, queued_fb);
    }
}
