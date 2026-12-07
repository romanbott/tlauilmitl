use crate::decode::{DecodeError, FromJson, JsonPath};

#[derive(Clone, Debug, PartialEq)]
pub struct Vec3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

impl Vec3 {
    pub const ZERO: Self = Self {
        x: 0.0,
        y: 0.0,
        z: 0.0,
    };

    pub fn is_zero(&self) -> bool {
        *self == Self::ZERO
    }
}

impl FromJson for Vec3 {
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
            values[index]
                .as_f64()
                .ok_or_else(|| DecodeError::WrongType {
                    path: path.index(index),
                    expected: "number",
                    found: values[index].type_name(),
                })
        };

        Ok(Vec3 {
            x: number(0)?,
            y: number(1)?,
            z: number(2)?,
        })
    }
}
