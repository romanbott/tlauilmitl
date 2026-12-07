use crate::decode::{DecodeError, FromJson, JsonPath};

#[derive(Clone, Debug, PartialEq)]
pub struct Color {
    pub r: f64,
    pub g: f64,
    pub b: f64,
}

impl FromJson for Color {
    fn from_json(value: &tlajtol_json::JsonValue, path: &JsonPath) -> Result<Self, DecodeError> {
        let values = value.as_array().ok_or_else(|| DecodeError::WrongType {
            path: path.clone(),
            expected: "array",
            found: value.type_name(),
        })?;

        if values.len() != 3 {
            return Err(DecodeError::InvalidValue {
                path: path.clone(),
                message: format!("expected 3 numbers, found {}", values.len()),
            });
        }
        let number = |index: usize| {
            let num = values[index]
                .as_f64()
                .ok_or_else(|| DecodeError::WrongType {
                    path: path.index(index),
                    expected: "number",
                    found: values[index].type_name(),
                })?;

            if num < 0. || num > 1. {
                Err(DecodeError::InvalidValue {
                    path: path.index(index),
                    message: "Value should be between 0 and 1.".to_string(),
                })
            } else {
                Ok(num)
            }
        };

        let r = number(0)?;
        let g = number(1)?;
        let b = number(2)?;

        Ok(Color { r, g, b })
    }
}
