use crate::decode::{DecodeError, FromJson, JsonPath};

#[derive(Clone, Debug, PartialEq)]
pub struct Vec3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

impl FromJson for Vec3 {
    fn from_json(_value: &tlajtol_json::JsonValue, _path: &JsonPath) -> Result<Self, DecodeError> {
        todo!()
    }
}
