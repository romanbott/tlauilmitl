use crate::decode::{DecodeError, FromJson, JsonPath};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Image {
    pub width: usize,
    pub height: usize,
}

impl FromJson for Image {
    fn from_json(_value: &tlajtol_json::JsonValue, _path: &JsonPath) -> Result<Self, DecodeError> {
        todo!()
    }
}
