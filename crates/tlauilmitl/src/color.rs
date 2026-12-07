use crate::decode::{DecodeError, FromJson, JsonPath, extract_number_array};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Color {
    pub r: f64,
    pub g: f64,
    pub b: f64,
}

impl std::ops::Add for Color {
    type Output = Color;

    fn add(self, rhs: Self) -> Self::Output {
        todo!()
    }
}
impl std::ops::Mul<f64> for Color {
    type Output = Color;

    fn mul(self, rhs: f64) -> Self::Output {
        todo!()
    }
}

impl Color {
    /// Clamps each component to [0, 1].
    pub fn clamped(self) -> Self {
        todo!()
    }
}

impl FromJson for Color {
    fn from_json(value: &tlajtol_json::JsonValue, path: &JsonPath) -> Result<Self, DecodeError> {
        let values = extract_number_array(value, path)?;
        if values.len() != 3 {
            return Err(DecodeError::InvalidValue {
                path: path.clone(),
                message: format!("expected 3 numbers, found {}", values.len()),
            });
        }

        if values.len() != 3 {
            return Err(DecodeError::InvalidValue {
                path: path.clone(),
                message: format!("expected 3 numbers, found {}", values.len()),
            });
        }

        for (index, v) in values.iter().enumerate() {
            if *v < 0. || *v > 1. {
                return Err(DecodeError::InvalidValue {
                    path: path.index(index),
                    message: "Value should be between 0 and 1.".to_string(),
                });
            }
        }

        Ok(Self {
            r: values[0],
            g: values[1],
            b: values[2],
        })
    }
}
