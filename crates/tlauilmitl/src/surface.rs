// TODO: decide how to model surfaces:
// - enum over simple surface types
// - trait

use crate::color::Color;
use crate::scene::{FromJson, JsonPath, SceneError};
use crate::vec3::Vec3;

pub struct Surface;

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

impl FromJson for Sphere {
    fn from_json(value: &tlajtol_json::JsonValue, path: &JsonPath) -> Result<Self, SceneError> {
        todo!()
    }
}

impl FromJson for Plane {
    fn from_json(value: &tlajtol_json::JsonValue, path: &JsonPath) -> Result<Self, SceneError> {
        todo!()
    }
}
