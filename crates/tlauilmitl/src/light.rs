use crate::decode::{DecodeError, FromJson, JsonPath};
use crate::vec3::Vec3;

#[derive(Clone, Debug, PartialEq)]
pub struct Light {
    pub position: Vec3,
    pub intensity: f64,
}

impl FromJson for Light {
    fn from_json(value: &tlajtol_json::JsonValue, path: &JsonPath) -> Result<Self, DecodeError> {
        let position: Vec3 = Vec3::from_json(
            value
                .get("posicion")
                .ok_or_else(|| DecodeError::MissingField {
                    path: path.clone(),
                    field: "posicion",
                })?,
            path,
        )?;

        let intensity = value
            .get("intensidad")
            .ok_or_else(|| DecodeError::MissingField {
                path: path.clone(),
                field: "intensidad",
            })?
            .as_f64()
            .ok_or(DecodeError::WrongType {
                path: path.clone(),
                expected: "number",
                found: value.type_name(),
            })?;

        if intensity < 0.0 {
            return Err(DecodeError::InvalidValue {
                path: path.key("intensidad"),
                message: "Value should be gte 0.".to_string(),
            });
        }

        Ok(Light {
            position,
            intensity,
        })
    }
}
