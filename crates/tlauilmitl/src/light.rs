use crate::decode::{DecodeError, FromJson, JsonObject, JsonPath};
use crate::vec3::Vec3;

#[derive(Clone, Debug, PartialEq)]
pub struct Light {
    pub position: Vec3,
    pub intensity: f64,
}

impl FromJson for Light {
    fn from_json(value: &tlajtol_json::JsonValue, path: &JsonPath) -> Result<Self, DecodeError> {
        let object = JsonObject::new(value, path)?;
        Ok(Self {
            position: object.parse("posicion")?,
            intensity: object.non_negative_number("intensidad")?,
        })
    }
}
