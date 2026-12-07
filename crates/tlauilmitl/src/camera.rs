use crate::vec3::Vec3;
use crate::{DecodeError, FromJson};

#[derive(Debug)]
pub struct Camera {
    pub position: Vec3,
    pub look_at: Vec3,
    pub fov_degrees: f64,
}

impl FromJson for Camera {
    fn from_json(
        value: &tlajtol_json::JsonValue,
        path: &crate::JsonPath,
    ) -> Result<Self, crate::DecodeError> {
        if value.as_object().is_none() {
            return Err(DecodeError::WrongType {
                path: path.clone(),
                expected: "object",
                found: value.type_name(),
            });
        }

        let position = Vec3::from_json(
            value
                .get("posicion")
                .ok_or_else(|| DecodeError::MissingField {
                    path: path.clone(),
                    field: "posicion",
                })?,
            &path.key("posicion"),
        )?;

        let look_at = Vec3::from_json(
            value
                .get("mira_a")
                .ok_or_else(|| DecodeError::MissingField {
                    path: path.clone(),
                    field: "mira_a",
                })?,
            &path.key("mira_a"),
        )?;

        let fov_value = value.get("fov").ok_or_else(|| DecodeError::MissingField {
            path: path.clone(),
            field: "fov",
        })?;

        let fov_degrees = fov_value.as_f64().ok_or_else(|| DecodeError::WrongType {
            path: path.key("fov"),
            expected: "number",
            found: fov_value.type_name(),
        })?;

        if !fov_degrees.is_finite() {
            return Err(DecodeError::InvalidValue {
                path: path.key("fov"),
                message: "must be a finite number".to_string(),
            });
        }

        if fov_degrees <= 0.0 || fov_degrees >= 180.0 {
            return Err(DecodeError::InvalidValue {
                path: path.key("fov"),
                message: "must be between 0 and 180 degrees".to_string(),
            });
        }

        if position == look_at {
            return Err(DecodeError::InvalidValue {
                path: path.key("mira_a"),
                message: "must differ from 'posicion'".to_string(),
            });
        }

        Ok(Self {
            position,
            look_at,
            fov_degrees,
        })
    }
}
