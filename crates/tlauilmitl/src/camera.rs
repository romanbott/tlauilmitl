use crate::FromJson;
use crate::vec3::Vec3;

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
        todo!()
    }
}
