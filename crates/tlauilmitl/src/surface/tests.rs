use super::{Object, Plane, Sphere, Surface, Triangle};
use crate::color::Color;
use crate::ray::{Hit, Ray};
use crate::vec3::Vec3;

const INF: f64 = f64::INFINITY;

fn sphere(center: [f64; 3], radius: f64) -> Sphere {
    Sphere {
        center: center.into(),
        radius,
        color: Color::WHITE,
    }
}

fn plane(normal: [f64; 3]) -> Plane {
    Plane {
        point: [0., 0., 0.].into(),
        normal: normal.into(),
        color: Color::WHITE,
    }
}

fn triangle() -> Triangle {
    Triangle {
        a: Vec3::ZERO,
        b: 2.0 * Vec3::E1,
        c: 2.0 * Vec3::E2,
        color: Color::WHITE,
    }
}

// color: WHITE
// default: a=(0,0,0), b=(2,0,0), c=(0,2,0) → normal (0,0,1) exactly (area 2, norm 4)

fn ray(origin: [f64; 3], direction: [f64; 3]) -> Ray {
    Ray {
        origin: origin.into(),
        direction: direction.into(),
    }
}

fn hit_of(hit: &Option<Hit>) -> (f64, [f64; 3], [f64; 3]) {
    let hit = hit.as_ref().expect("ray should hit");

    (
        hit.t,
        [hit.point.x, hit.point.y, hit.point.z],
        [hit.normal.x, hit.normal.y, hit.normal.z],
    )
}

#[test]
fn test_sphere_hit_in_front() {
    let s = sphere([0., 0., 0.], 2.);

    let hit = s.intersect(&ray([5., 0., 0.], [-1., 0., 0.]), 0., INF);

    assert_eq!(hit_of(&hit), (3., [2., 0., 0.], [1., 0., 0.]));
}

#[test]
fn test_sphere_misses_when_passing_by() {
    let s = sphere([0., 0., 0.], 2.);

    assert_eq!(
        s.intersect(&ray([0., 3., 0.], [-1., 0., 0.]), 0., INF),
        None
    );
}

#[test]
fn test_sphere_from_inside_hits_exit_point() {
    let s = sphere([0., 0., 0.], 2.);

    let hit = s.intersect(&ray([0., 0., 0.], [1., 0., 0.]), 0., INF);

    assert_eq!(hit_of(&hit), (2., [2., 0., 0.], [-1., 0., 0.]));
}

#[test]
fn test_sphere_grazing_counts_as_hit() {
    let s = sphere([0., 0., 0.], 1.);

    let hit = s.intersect(&ray([2., 1., 0.], [-1., 0., 0.]), 0., INF);

    assert_eq!(hit_of(&hit), (2., [0., 1., 0.], [0., 1., 0.]));
}

#[test]
fn test_sphere_respects_t_bounds_inclusively() {
    let s = sphere([0., 0., 0.], 2.);
    let r = ray([5., 0., 0.], [-1., 0., 0.]);

    assert!(s.intersect(&r, 3., INF).is_some());
    assert!(s.intersect(&r, 0., 3.).is_some());
    assert_eq!(hit_of(&s.intersect(&r, 4., INF)).0, 7.);
    assert!(s.intersect(&r, 8., INF).is_none());
}

#[test]
fn test_sphere_supports_non_unit_directions() {
    let s = sphere([0., 0., 0.], 2.);

    let hit = s.intersect(&ray([5., 0., 0.], [-2., 0., 0.]), 0., INF);

    assert_eq!(hit_of(&hit), (1.5, [2., 0., 0.], [1., 0., 0.]));
}

#[test]
fn test_plane_hit_from_above() {
    let p = plane([0., 1., 0.]);

    let hit = p.intersect(&ray([0., 5., 0.], [0., -1., 0.]), 0., INF);

    assert_eq!(hit_of(&hit), (5., [0., 0., 0.], [0., 1., 0.]));
}

#[test]
fn test_plane_parallel_ray_misses() {
    let p = plane([0., 1., 0.]);

    assert_eq!(p.intersect(&ray([0., 5., 0.], [1., 0., 0.]), 0., INF), None);
}

#[test]
fn test_plane_behind_origin_is_rejected() {
    let p = plane([0., 1., 0.]);

    assert_eq!(p.intersect(&ray([0., 5., 0.], [0., 1., 0.]), 0., INF), None);
}

#[test]
fn test_plane_hit_from_below_flips_normal() {
    let p = plane([0., 1., 0.]);

    let hit = p.intersect(&ray([0., -5., 0.], [0., 1., 0.]), 0., INF);

    assert_eq!(hit_of(&hit), (5., [0., 0., 0.], [0., -1., 0.]));
}

#[test]
fn test_plane_normal_is_normalized_at_hit_time() {
    let p = plane([0., 2., 0.]);

    let hit = p.intersect(&ray([0., 5., 0.], [0., -1., 0.]), 0., INF);

    assert_eq!(hit_of(&hit), (5.0, [0., 0., 0.], [0., 1., 0.]));
}

#[test]
fn test_plane_supports_non_unit_directions() {
    let p = plane([0., 1., 0.]);

    // dir (-0.75, -1, 0), length 1.25: t = 4 exactly, lands on (0, 0, 0).
    let hit = p.intersect(&ray([3., 4., 0.], [-0.75, -1., 0.]), 0., INF);

    assert_eq!(hit_of(&hit), (4., [0., 0., 0.], [0., 1., 0.]));
}

#[test]
fn test_object_dispatches_to_variant_surface() {
    let objects = [
        Object::Sphere(sphere([0., 0., 0.], 2.)),
        Object::Plane(plane([0., 1., 0.])),
    ];

    for object in &objects {
        assert!(
            object
                .intersect(&ray([0., 5., 0.], [0., -1., 0.]), 0., INF)
                .is_some()
        );
    }
}

#[test]
fn test_ray_lying_in_plane_misses() {
    // Degenerate: origin on the plane, direction inside it.
    // denom == 0 -> conservatively no hit.
    let p = plane([0., 1., 0.]);

    assert_eq!(p.intersect(&ray([0., 0., 0.], [1., 0., 0.]), 0., INF), None);
}

#[test]
fn test_triangle_hit_inside() {
    let hit = triangle().intersect(&ray([0.5, 0.5, 5.], [0., 0., -1.]), 0., INF);
    assert_eq!(hit_of(&hit), (5., [0.5, 0.5, 0.], [0., 0., 1.]));
}

#[test]
fn test_triangle_misses_outside() {
    assert_eq!(
        triangle().intersect(&ray([3., 3., 5.], [0., 0., -1.]), 0., INF),
        None
    );
}

#[test]
fn test_triangle_parallel_ray_misses() {
    assert_eq!(
        triangle().intersect(&ray([0.5, 0.5, 0.], [1., 0., 0.]), 0., INF),
        None
    );
}

#[test]
fn test_triangle_behind_origin_is_rejected() {
    assert_eq!(
        triangle().intersect(&ray([0.5, 0.5, -5.], [0., 0., -1.]), 0., INF),
        None
    );
}

#[test]
fn test_triangle_hit_from_below_flips_normal() {
    let hit = triangle().intersect(&ray([0.5, 0.5, -5.], [0., 0., 1.]), 0., INF);
    assert_eq!(hit_of(&hit), (5., [0.5, 0.5, 0.], [0., 0., -1.]));
}

#[test]
fn test_triangle_supports_non_unit_directions() {
    let hit = triangle().intersect(&ray([0.5, 0.5, 5.], [0., 0., -2.]), 0., INF);
    assert_eq!(hit_of(&hit), (2.5, [0.5, 0.5, 0.], [0., 0., 1.]));
}

#[test]
fn test_triangle_respects_t_bounds_inclusively() {
    let r = ray([0.5, 0.5, 5.], [0., 0., -1.]);
    assert!(triangle().intersect(&r, 5., INF).is_some());
    assert!(triangle().intersect(&r, 0., 5.).is_some());
    assert!(triangle().intersect(&r, 0., 4.5).is_none());
    assert!(triangle().intersect(&r, 6., INF).is_none());
}
