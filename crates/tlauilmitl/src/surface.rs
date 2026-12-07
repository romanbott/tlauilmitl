// TODO: add intersections and the `Surface` trait once scene parsing is complete.

use tlajtol_json::JsonValue;

use crate::color::Color;
use crate::decode::{DecodeError, FromJson, JsonObject, JsonPath};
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
    fn from_json(value: &tlajtol_json::JsonValue, path: &JsonPath) -> Result<Self, DecodeError> {
        let json_object = JsonObject::new(value, path)?;

        Ok(Self {
            center: json_object.parse("centro")?,
            radius: json_object.positive_number("radio")?,
            color: json_object.parse("color")?,
        })
    }
}

impl FromJson for Plane {
    fn from_json(value: &tlajtol_json::JsonValue, path: &JsonPath) -> Result<Self, DecodeError> {
        let object = JsonObject::new(value, path)?;

        let plane = Self {
            point: object.parse("punto")?,
            normal: object.parse("normal")?,
            color: object.parse("color")?,
        };

        if plane.normal.is_zero() {
            return Err(DecodeError::InvalidValue {
                path: object.field_path("normal"),
                message: "must not be the zero vector".to_string(),
            });
        }

        Ok(plane)
    }
}

impl FromJson for Object {
    fn from_json(value: &JsonValue, path: &JsonPath) -> Result<Self, DecodeError> {
        let object = JsonObject::new(value, path)?;
        match object.string("tipo")? {
            "esfera" => Ok(Self::Sphere(Sphere::from_json(value, path)?)),
            "plano" => Ok(Self::Plane(Plane::from_json(value, path)?)),
            other => Err(DecodeError::InvalidValue {
                path: object.field_path("tipo"),
                message: format!("unknown object type {other:?}, expected 'esfera' or 'plano'"),
            }),
        }
    }
}
