// TODO: add intersections and the `Surface` trait once scene parsing is complete.

use crate::color::Color;
use crate::decode::{DecodeError, FromJson, JsonPath};
use crate::vec3::Vec3;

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
    fn from_json(_value: &tlajtol_json::JsonValue, _path: &JsonPath) -> Result<Self, DecodeError> {
        todo!()
    }
}

impl FromJson for Plane {
    fn from_json(_value: &tlajtol_json::JsonValue, _path: &JsonPath) -> Result<Self, DecodeError> {
        todo!()
    }
}
