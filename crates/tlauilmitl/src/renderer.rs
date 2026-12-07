use crate::color::Color;
use crate::image::Framebuffer;
use crate::ray::{Hit, Ray};
use crate::scene::Scene;

pub fn render(scene: &Scene) -> Framebuffer {
    todo!()
}

fn closest_hit(scene: &Scene, ray: &Ray) -> Option<Hit> {
    todo!()
}

fn shade(scene: &Scene, hit: &Hit) -> Color {
    todo!()
}

#[cfg(test)]
mod tests {
    use crate::camera::Camera;
    use crate::color::Color;
    use crate::image::Image;
    use crate::light::Light;
    use crate::renderer::render;
    use crate::scene::Scene;
    use crate::surface::{Object, Sphere};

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

        let framebuffer = render(&scene);

        assert_eq!(framebuffer.width, 1);
        assert_eq!(framebuffer.height, 1);
        assert_eq!(framebuffer.get(0, 0), gray(0.375));
    }

    // Forces the miss branch: background fill.
    #[test]
    fn test_renders_background_when_nothing_hit() {
        let scene = scene(vec![], vec![], 0.25);

        let framebuffer = render(&scene);

        assert_eq!(framebuffer.get(0, 0), gray(0.75));
    }

    // Forces the Lambert max(0, N.L) rejection.
    #[test]
    fn test_light_behind_surface_contributes_zero() {
        // Light beyond the sphere: N.L = -1 -> 0. Ambient only: 0.5 * 0.25.
        let scene = scene(
            vec![sphere(gray(0.5))],
            vec![light([0., 0., -5.], 0.5)],
            0.25,
        );

        let framebuffer = render(&scene);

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

        let framebuffer = render(&scene);

        assert_eq!(framebuffer.get(0, 0), gray(1.0));
    }
}
