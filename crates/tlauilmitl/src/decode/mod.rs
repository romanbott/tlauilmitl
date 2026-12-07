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

#[cfg(test)]
mod tests;
