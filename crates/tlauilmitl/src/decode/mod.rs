use std::fmt;

use tlajtol_json::{JsonError, JsonValue};

#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct JsonPath {
    segments: Vec<JsonPathSegment>,
}

impl JsonPath {
    pub fn root() -> Self {
        Self::default()
    }

    pub fn key(&self, key: &str) -> Self {
        let mut path = self.clone();
        path.segments.push(JsonPathSegment::Key(key.to_owned()));
        path
    }

    pub fn index(&self, index: usize) -> Self {
        let mut path = self.clone();
        path.segments.push(JsonPathSegment::Index(index));
        path
    }
}

impl fmt::Display for JsonPath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "$")?;

        for segment in &self.segments {
            match segment {
                JsonPathSegment::Key(key) => write!(f, ".{key}")?,
                JsonPathSegment::Index(index) => write!(f, "[{index}]")?,
            }
        }

        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
enum JsonPathSegment {
    Key(String),
    Index(usize),
}

#[derive(Debug)]
pub enum DecodeError {
    Json(JsonError),
    MissingField {
        path: JsonPath,
        field: &'static str,
    },
    WrongType {
        path: JsonPath,
        expected: &'static str,
        found: &'static str,
    },
    InvalidValue {
        path: JsonPath,
        message: String,
    },
}

impl DecodeError {
    pub fn path(&self) -> Option<&JsonPath> {
        match self {
            Self::Json(_) => None,
            Self::MissingField { path, .. }
            | Self::WrongType { path, .. }
            | Self::InvalidValue { path, .. } => Some(path),
        }
    }
}

impl fmt::Display for DecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Json(error) => write!(f, "{error}"),
            Self::MissingField { path, field } => {
                write!(f, "{path}: missing required field '{field}'")
            }
            Self::WrongType {
                path,
                expected,
                found,
            } => write!(f, "{path}: expected {expected}, found {found}"),
            Self::InvalidValue { path, message } => write!(f, "{path}: {message}"),
        }
    }
}

impl std::error::Error for DecodeError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Json(error) => Some(error),
            _ => None,
        }
    }
}

pub trait FromJson: Sized {
    fn from_json(value: &JsonValue, path: &JsonPath) -> Result<Self, DecodeError>;
}

pub(crate) struct JsonObject<'a> {
    entries: &'a [(String, JsonValue)],
    path: &'a JsonPath,
}

impl<'a> JsonObject<'a> {
    pub(crate) fn new(value: &'a JsonValue, path: &'a JsonPath) -> Result<Self, DecodeError> {
        let entries = value.as_object().ok_or_else(|| DecodeError::WrongType {
            path: path.clone(),
            expected: "object",
            found: value.type_name(),
        })?;

        Ok(Self { entries, path })
    }

    pub(crate) fn required(&self, key: &'static str) -> Result<&'a JsonValue, DecodeError> {
        self.entries
            .iter()
            .find_map(|(name, value)| (name == key).then_some(value))
            .ok_or_else(|| DecodeError::MissingField {
                path: self.path.clone(),
                field: key,
            })
    }

    pub(crate) fn field_path(&self, key: &str) -> JsonPath {
        self.path.key(key)
    }

    pub(crate) fn parse<T: FromJson>(&self, key: &'static str) -> Result<T, DecodeError> {
        T::from_json(self.required(key)?, &self.field_path(key))
    }

    pub(crate) fn string(&self, key: &'static str) -> Result<&'a str, DecodeError> {
        extract_string(self.required(key)?, &self.field_path(key))
    }

    pub(crate) fn number(&self, key: &'static str) -> Result<f64, DecodeError> {
        extract_number(self.required(key)?, &self.field_path(key))
    }

    pub(crate) fn non_negative_number(&self, key: &'static str) -> Result<f64, DecodeError> {
        extract_non_negative_number(self.required(key)?, &self.field_path(key))
    }

    pub(crate) fn positive_number(&self, key: &'static str) -> Result<f64, DecodeError> {
        extract_positive_number(self.required(key)?, &self.field_path(key))
    }

    pub(crate) fn positive_usize(&self, key: &'static str) -> Result<usize, DecodeError> {
        extract_positive_usize(self.required(key)?, &self.field_path(key))
    }

    pub(crate) fn array<T: FromJson>(&self, key: &'static str) -> Result<Vec<T>, DecodeError> {
        extract_array_from_json(self.required(key)?, &self.field_path(key))
    }
}

fn extract_array<'a>(
    value: &'a JsonValue,
    path: &JsonPath,
) -> Result<&'a [JsonValue], DecodeError> {
    value.as_array().ok_or_else(|| DecodeError::WrongType {
        path: path.clone(),
        expected: "array",
        found: value.type_name(),
    })
}

fn extract_string<'a>(value: &'a JsonValue, path: &JsonPath) -> Result<&'a str, DecodeError> {
    value.as_str().ok_or_else(|| DecodeError::WrongType {
        path: path.clone(),
        expected: "string",
        found: value.type_name(),
    })
}

fn extract_number(value: &JsonValue, path: &JsonPath) -> Result<f64, DecodeError> {
    let number = value.as_f64().ok_or_else(|| DecodeError::WrongType {
        path: path.clone(),
        expected: "number",
        found: value.type_name(),
    })?;

    if number.is_finite() {
        Ok(number)
    } else {
        Err(DecodeError::InvalidValue {
            path: path.clone(),
            message: "must be a finite number".to_string(),
        })
    }
}

fn extract_non_negative_number(value: &JsonValue, path: &JsonPath) -> Result<f64, DecodeError> {
    let number = extract_number(value, path)?;

    if number >= 0.0 {
        Ok(number)
    } else {
        Err(DecodeError::InvalidValue {
            path: path.clone(),
            message: "must be greater than or equal to 0".to_string(),
        })
    }
}

fn extract_positive_number(value: &JsonValue, path: &JsonPath) -> Result<f64, DecodeError> {
    let number = extract_number(value, path)?;

    if number > 0.0 {
        Ok(number)
    } else {
        Err(DecodeError::InvalidValue {
            path: path.clone(),
            message: "must be greater than 0".to_string(),
        })
    }
}

fn extract_positive_usize(value: &JsonValue, path: &JsonPath) -> Result<usize, DecodeError> {
    match value {
        JsonValue::Number(_) => {
            let Some(number) = value.as_i64() else {
                return Err(DecodeError::InvalidValue {
                    path: path.clone(),
                    message: "must be a positive integer".to_string(),
                });
            };

            if number <= 0 {
                return Err(DecodeError::InvalidValue {
                    path: path.clone(),
                    message: "must be a positive integer".to_string(),
                });
            }

            usize::try_from(number).map_err(|_| DecodeError::InvalidValue {
                path: path.clone(),
                message: "is too large".to_string(),
            })
        }
        _ => Err(DecodeError::WrongType {
            path: path.clone(),
            expected: "integer",
            found: value.type_name(),
        }),
    }
}

fn extract_array_from_json<T: FromJson>(
    value: &JsonValue,
    path: &JsonPath,
) -> Result<Vec<T>, DecodeError> {
    let values = extract_array(value, path)?;

    values
        .iter()
        .enumerate()
        .map(|(index, value)| T::from_json(value, &path.index(index)))
        .collect()
}

pub fn extract_number_array(value: &JsonValue, path: &JsonPath) -> Result<Vec<f64>, DecodeError> {
    let values = extract_array(value, path)?;

    values
        .iter()
        .enumerate()
        .map(|(index, value)| extract_number(value, &path.index(index)))
        .collect()
}

#[cfg(test)]
mod tests;
