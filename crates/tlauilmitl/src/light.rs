use crate::scene::FromJson;
use crate::vec3::Vec3;

pub struct Light {
    pub position: Vec3,
    pub intensity: f64,
}

impl FromJson for Light {
    fn from_json(
        value: &tlajtol_json::JsonValue,
        path: &crate::scene::JsonPath,
    ) -> Result<Self, crate::scene::SceneError> {
        todo!()
    }
}
