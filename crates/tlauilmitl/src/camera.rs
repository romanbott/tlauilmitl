use crate::vec3::Vec3;
use crate::{DecodeError, FromJson};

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
        let position: Vec3 = Vec3::from_json(
            value
                .get("posicion")
                .ok_or_else(|| DecodeError::MissingField {
                    path: path.clone(),
                    field: "posicion",
                })?,
            path,
        )?;

        let look_at: Vec3 = Vec3::from_json(
            value
                .get("mira_a")
                .ok_or_else(|| DecodeError::MissingField {
                    path: path.clone(),
                    field: "mira_a",
                })?,
            path,
        )?;

        let fov_degrees = value
            .get("fov")
            .ok_or_else(|| DecodeError::MissingField {
                path: path.clone(),
                field: "fov",
            })?
            .as_f64()
            .ok_or(DecodeError::WrongType {
                path: path.clone(),
                expected: "number",
                found: value.type_name(),
            })?;

        Ok(Camera {
            position,
            look_at,
            fov_degrees,
        })
    }
}
