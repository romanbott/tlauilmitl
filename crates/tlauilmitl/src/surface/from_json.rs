use tlajtol_json::JsonValue;

use crate::decode::JsonObject;

use crate::{DecodeError, FromJson, JsonPath, Vec3};

use super::{Object, Plane, Sphere, Triangle};

impl FromJson for Sphere {
    fn from_json(value: &JsonValue, path: &JsonPath) -> Result<Self, DecodeError> {
        let json_object = JsonObject::new(value, path)?;

        Ok(Self {
            center: json_object.parse("centro")?,
            radius: json_object.positive_number("radio")?,
            color: json_object.parse("color")?,
        })
    }
}

impl FromJson for Plane {
    fn from_json(value: &JsonValue, path: &JsonPath) -> Result<Self, DecodeError> {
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

impl FromJson for Triangle {
    fn from_json(value: &JsonValue, path: &JsonPath) -> Result<Self, DecodeError> {
        let object = JsonObject::new(value, path)?;

        let vertices: Vec<Vec3> = object.array("vertices")?;
        if vertices.len() != 3 {
            return Err(DecodeError::InvalidValue {
                path: object.field_path("vertices"),
                message: format!("expected 3 vertices, found {}", vertices.len()),
            });
        }

        let [a, b, c] = [vertices[0], vertices[1], vertices[2]];

        if (b - a).cross(c - a).is_zero() {
            return Err(DecodeError::InvalidValue {
                path: object.field_path("vertices"),
                message: "must not be degenerate (collinear vertices)".to_string(),
            });
        }

        Ok(Self {
            a,
            b,
            c,
            color: object.parse("color")?,
        })
    }
}

impl FromJson for Object {
    fn from_json(value: &JsonValue, path: &JsonPath) -> Result<Self, DecodeError> {
        let object = JsonObject::new(value, path)?;
        match object.string("tipo")? {
            "esfera" => Ok(Self::Sphere(Sphere::from_json(value, path)?)),
            "plano" => Ok(Self::Plane(Plane::from_json(value, path)?)),
            "triangulo" => Ok(Self::Triangle(Triangle::from_json(value, path)?)),
            other => Err(DecodeError::InvalidValue {
                path: object.field_path("tipo"),
                message: format!(
                    "unknown object type {other:?}, expected 'esfera', 'plano' or 'triangulo'"
                ),
            }),
        }
    }
}
