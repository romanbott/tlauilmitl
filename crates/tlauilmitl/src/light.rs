use crate::decode::{DecodeError, FromJson, JsonPath};
use crate::vec3::Vec3;

pub struct Light {
    pub position: Vec3,
    pub intensity: f64,
}

impl FromJson for Light {
    fn from_json(_value: &tlajtol_json::JsonValue, _path: &JsonPath) -> Result<Self, DecodeError> {
        todo!()
    }
}
