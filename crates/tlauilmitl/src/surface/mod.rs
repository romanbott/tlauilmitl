mod from_json;
mod tests;

use crate::Ray;
use crate::color::Color;
use crate::ray::Hit;
use crate::vec3::Vec3;

/// A surface is anything that can answer:
/// Given this `Ray`, does it produce a `Hit`?
pub trait Surface {
    /// Closest hit with `t_min <= t <= t_max`, if any.
    fn intersect(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<Hit>;
}

#[derive(Clone, Debug, PartialEq)]
pub enum Object {
    Sphere(Sphere),
    Plane(Plane),
    Triangle(Triangle),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Sphere {
    pub center: Vec3,
    pub radius: f64,
    pub color: Color,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Plane {
    pub point: Vec3,
    pub normal: Vec3,
    pub color: Color,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Triangle {
    pub a: Vec3,
    pub b: Vec3,
    pub c: Vec3,
    pub color: Color,
}

impl Surface for Object {
    fn intersect(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<Hit> {
        match self {
            Object::Sphere(sphere) => sphere.intersect(ray, t_min, t_max),
            Object::Plane(plane) => plane.intersect(ray, t_min, t_max),
            Object::Triangle(triangle) => triangle.intersect(ray, t_min, t_max),
        }
    }
}

fn in_bounds(t: f64, t_min: f64, t_max: f64) -> bool {
    t_min <= t && t <= t_max
}

impl Surface for Sphere {
    fn intersect(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<Hit> {
        // (c- l*d - o)**2 = r**2
        // c**2 + l**2d**2 + o**2 -2cld -2co 2ldo = r**2
        // d**2 l**2 + (-2d c + 2 d o) l + (c**2 + o**2 - 2oc - r**2)= 0
        // a = d**2
        // b = 2(o-c)*d
        // c = (c-o)**2 - r**2

        let oc = ray.origin - self.center;
        let a = ray.direction.dot(ray.direction);
        let half_b = ray.direction.dot(oc);
        let c = oc.dot(oc) - self.radius * self.radius;
        let discriminant = half_b * half_b - a * c;

        if discriminant < 0.0 {
            return None;
        }

        let sqrt_disc = discriminant.sqrt();
        let t_near = (-half_b - sqrt_disc) / a;
        let t_far = (-half_b + sqrt_disc) / a;

        // Near root first.
        // Only fall back to the far root if necesary
        // For example origin inside the sphere.
        let t = if in_bounds(t_near, t_min, t_max) {
            t_near
        } else if in_bounds(t_far, t_min, t_max) {
            t_far
        } else {
            return None;
        };

        let point = ray.origin + ray.direction * t;

        // Unit by construction: |point - center| == radius (decode guarantees radius > 0).
        let mut normal = (point - self.center) * (1.0 / self.radius);

        // Normals always face back toward the ray origin.
        if normal.dot(ray.direction) > 0.0 {
            normal = -normal;
        }

        Some(Hit {
            t,
            point,
            normal,
            color: self.color,
        })
    }
}

impl Surface for Plane {
    fn intersect(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<Hit> {
        let plane_normal = self.normal.normalized().unwrap();
        let dot = plane_normal.dot(ray.direction);

        if dot == 0.0 {
            return None; // Plane parallel to ray.
        }

        let time_to_hit = plane_normal.dot(self.point - ray.origin) / dot;

        if time_to_hit < t_min || time_to_hit > t_max {
            return None;
        }

        let point = ray.origin + ray.direction * time_to_hit;
        let normal = if plane_normal.dot(ray.direction) > 0.0 {
            -plane_normal
        } else {
            plane_normal
        };

        Some(Hit {
            t: time_to_hit,
            point,
            normal,
            color: self.color,
        })
    }
}

impl Surface for Triangle {
    fn intersect(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<Hit> {
        // Möller–Trumbore: barycentric u, v and distance t in one pass.
        // ray_origin + t*dir  =  a + u*T1 + v*T2
        // where T1 and T2 are the two basis directions of the triangle
        // T1 = b - a
        // T2 = c - a
        //
        // Rearrange as:
        // -t*dir + u*T1 + v*T2 = ray_origin - a
        // which is a linear 3 x 3 system on -t, u and v
        // solve via Cramer's rule

        // T1
        let edge1 = self.b - self.a;
        // T2
        let edge2 = self.c - self.a;

        let pvec = ray.direction.cross(edge2);

        // Main determinant for Cramer
        let det = edge1.dot(pvec);

        // Parallel to the triangle's plane
        if det == 0.0 {
            return None;
        }

        let inv_det = 1.0 / det;

        // The rhs of the linear system
        let target_vector = ray.origin - self.a;

        // Cramer
        // u is the T1 coordinate of the hitpoint
        // Must be in [0,1] to be inside the triangle
        let u = target_vector.dot(pvec) * inv_det;
        if u < 0.0 || u > 1.0 {
            return None;
        }

        let qvec = target_vector.cross(edge1);

        // Cramer
        // v is the T2 coordinate of the hitpoint
        // Must be in [0,1] to be inside the triangle
        // and u + v must be less than or equal to 1
        let v = ray.direction.dot(qvec) * inv_det;
        if v < 0.0 || u + v > 1.0 {
            return None;
        }

        let t = edge2.dot(qvec) * inv_det;
        if t < t_min || t > t_max {
            return None;
        }

        let normal = edge1.cross(edge2).normalized()?;
        let normal = if normal.dot(ray.direction) > 0.0 {
            -normal
        } else {
            normal
        };

        Some(Hit {
            t,
            point: ray.origin + ray.direction * t,
            normal,
            color: self.color,
        })
    }
}
