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
    fn from_json(value: &tlajtol_json::JsonValue, path: &JsonPath) -> Result<Self, DecodeError> {
        let center: Vec3 = Vec3::from_json(
            value
                .get("centro")
                .ok_or_else(|| DecodeError::MissingField {
                    path: path.clone(),
                    field: "centro",
                })?,
            path,
        )?;

        let radius = value
            .get("radio")
            .ok_or_else(|| DecodeError::MissingField {
                path: path.clone(),
                field: "radio",
            })?
            .as_f64()
            .ok_or(DecodeError::WrongType {
                path: path.clone(),
                expected: "number",
                found: value.type_name(),
            })?;

        if radius <= 0.0 {
            return Err(DecodeError::InvalidValue {
                path: path.key("radio"),
                message: "Value should be > 0.".to_string(),
            });
        }

        let color = Color::from_json(
            value
                .get("color")
                .ok_or_else(|| DecodeError::MissingField {
                    path: path.clone(),
                    field: "color",
                })?,
            path,
        )?;

        Ok(Sphere {
            center,
            radius,
            color,
        })
    }
}

impl FromJson for Plane {
    fn from_json(value: &tlajtol_json::JsonValue, path: &JsonPath) -> Result<Self, DecodeError> {
        let point: Vec3 = Vec3::from_json(
            value
                .get("punto")
                .ok_or_else(|| DecodeError::MissingField {
                    path: path.clone(),
                    field: "punto",
                })?,
            path,
        )?;

        let normal: Vec3 = Vec3::from_json(
            value
                .get("normal")
                .ok_or_else(|| DecodeError::MissingField {
                    path: path.clone(),
                    field: "normal",
                })?,
            path,
        )?;

        if normal.is_zero() {
            return Err(DecodeError::InvalidValue {
                path: path.clone(),
                message: "normal must not be zero".to_string(),
            });
        }

        let color = Color::from_json(
            value
                .get("color")
                .ok_or_else(|| DecodeError::MissingField {
                    path: path.clone(),
                    field: "color",
                })?,
            path,
        )?;

        Ok(Plane {
            point,
            normal,
            color,
        })
    }
}
