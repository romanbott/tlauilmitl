use crate::decode::JsonObject;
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
        let object = JsonObject::new(value, path)?;

        let position = object.parse("posicion")?;
        let look_at = object.parse("mira_a")?;
        let fov_degrees = object.non_negative_number("fov")?;

        if position == look_at {
            return Err(DecodeError::InvalidValue {
                path: path.key("mira_a"),
                message: "must differ from 'posicion'".to_string(),
            });
        }

        if fov_degrees > 180.0 || fov_degrees <= 0.0 {
            return Err(DecodeError::InvalidValue {
                path: path.key("fov"),
                message: "must be between 0 and 180".to_string(),
            });
        }

        Ok(Self {
            position,
            look_at,
            fov_degrees,
        })
    }
}
