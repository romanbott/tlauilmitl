use crate::decode::{DecodeError, FromJson, JsonObject, JsonPath};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Image {
    pub width: usize,
    pub height: usize,
}

impl FromJson for Image {
    fn from_json(value: &tlajtol_json::JsonValue, path: &JsonPath) -> Result<Self, DecodeError> {
        let object = JsonObject::new(value, path)?;

        Ok(Self {
            width: object.positive_usize("ancho")?,
            height: object.positive_usize("alto")?,
        })
    }
}
