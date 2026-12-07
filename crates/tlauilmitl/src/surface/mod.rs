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

impl Surface for Object {
    fn intersect(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<Hit> {
        todo!()
    }
}

impl Surface for Sphere {
    fn intersect(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<Hit> {
        todo!()
    }
}

impl Surface for Plane {
    fn intersect(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<Hit> {
        todo!()
    }
}
