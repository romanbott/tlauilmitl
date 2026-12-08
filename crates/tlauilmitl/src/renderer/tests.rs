use crate::camera::Camera;
use crate::color::Color;
use crate::image::Image;
use crate::light::Light;
use crate::parse_scene;
use crate::renderer::chunked::row_ranges;
use crate::renderer::{
    Renderer, chunked::ChunkedRenderer, queued::QueuedRenderer, seq::SequentialRenderer,
};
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

/// Non-square, with a sphere, a plane and a light so the shadow path runs.
fn comparison_scene() -> Scene {
    Scene {
        image: Image {
            width: 6,
            height: 4,
        },
        camera: Camera::new([0., 0., 5.].into(), [0., 0., 0.].into(), 60.),
        background: gray(0.75),
        ambient_light: 0.25,
        lights: vec![light([0., 3., 5.], 0.5)],
        objects: vec![
            sphere(gray(0.5)),
            Object::Plane(Plane {
                point: [0., -2., 0.].into(),
                normal: [0., 1., 0.].into(),
                color: gray(0.8),
            }),
        ],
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
fn test_row_ranges_partition_exactly() {
    let ranges = row_ranges(10, 4);

    let lengths: Vec<usize> = ranges.iter().map(|range| range.len()).collect();

    assert_eq!(lengths, vec![3, 3, 2, 2]);
    assert_eq!(ranges[0].start, 0);
    assert_eq!(ranges[3].end, 10);
    for pair in ranges.windows(2) {
        assert_eq!(pair[0].end, pair[1].start); // contiguous, disjoint
    }
}

#[test]
fn test_row_ranges_more_workers_than_rows() {
    let ranges = row_ranges(4, 8);

    assert_eq!(ranges.iter().map(|range| range.len()).sum::<usize>(), 4);
}

#[test]
fn test_row_ranges_zero_workers_acts_like_one() {
    assert_eq!(row_ranges(5, 0), vec![0..5]);
}

#[test]
fn test_chunked_matches_sequential_on_sample_scene() {
    let scene = parse_scene(SAMPLE_SCENE).expect("sample scene should parse");
    let sequential = SequentialRenderer.render(&scene);

    for workers in [1, 2, 3, 4, 8, 16] {
        let chunked = ChunkedRenderer::new(workers).render(&scene);

        assert_eq!(
            chunked, sequential,
            "chunked mismatch with {workers} workers"
        );
    }
}

#[test]
fn test_chunked_matches_sequential_with_shadows_at_angle() {
    let scene = comparison_scene();
    let sequential = SequentialRenderer.render(&scene);

    for workers in [0, 1, 2, 3, 4, 8, 16] {
        let chunked = ChunkedRenderer::new(workers).render(&scene);

        assert_eq!(
            chunked, sequential,
            "chunked mismatch with {workers} workers"
        );
    }
}

#[test]
fn test_queued_matches_sequential_on_sample_scene() {
    let scene = parse_scene(SAMPLE_SCENE).expect("sample scene should parse");
    let sequential = SequentialRenderer.render(&scene);

    for workers in [1, 2, 3, 4, 8, 16] {
        let chunked = QueuedRenderer::new(workers).render(&scene);

        assert_eq!(
            chunked, sequential,
            "queued mismatch with {workers} workers"
        );
    }
}

#[test]
fn test_queued_matches_sequential_with_shadows_at_angle() {
    let scene = comparison_scene();
    let sequential = SequentialRenderer.render(&scene);

    for workers in [0, 1, 2, 3, 4, 8, 16] {
        let chunked = QueuedRenderer::new(workers).render(&scene);

        assert_eq!(
            chunked, sequential,
            "queued mismatch with {workers} workers"
        );
    }
}
