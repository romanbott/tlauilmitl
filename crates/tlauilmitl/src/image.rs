use crate::decode::{DecodeError, FromJson, JsonPath};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Image {
    pub width: usize,
    pub height: usize,
}

impl FromJson for Image {
    fn from_json(value: &tlajtol_json::JsonValue, path: &JsonPath) -> Result<Self, DecodeError> {
        let width = value
            .get("ancho")
            .ok_or_else(|| DecodeError::MissingField {
                path: path.clone(),
                field: "ancho",
            })?
            .as_i64()
            .ok_or(DecodeError::WrongType {
                path: path.clone(),
                expected: "number",
                found: value.type_name(),
            })?;

        let height = value
            .get("alto")
            .ok_or_else(|| DecodeError::MissingField {
                path: path.clone(),
                field: "alto",
            })?
            .as_i64()
            .ok_or(DecodeError::WrongType {
                path: path.clone(),
                expected: "number",
                found: value.type_name(),
            })?;

        if width <= 0 {
            return Err(DecodeError::InvalidValue {
                path: path.key("ancho"),
                message: "Number must be positive.".to_string(),
            });
        }

        if height <= 0 {
            return Err(DecodeError::InvalidValue {
                path: path.key("alto"),
                message: "Number must be positive.".to_string(),
            });
        }

        Ok(Image {
            width: width as usize,
            height: height as usize,
        })
    }
}
