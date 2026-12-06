use std::path::PathBuf;

use super::Scene;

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

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
enum JsonPathSegment {
    Key(String),
    Index(usize),
}

#[derive(Debug)]
pub struct SceneError {
    file: Option<PathBuf>,
    kind: SceneErrorKind,
}
#[derive(Debug)]
pub enum SceneErrorKind {
    Io(std::io::Error),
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

pub trait FromJson: Sized {
    fn from_json(value: &JsonValue, path: &JsonPath) -> Result<Self, SceneError>;
}

pub fn parse_scene(text: &str) -> Result<Scene, SceneError> {
    todo!()
}
pub fn load_scene(path: impl AsRef<std::path::Path>) -> Result<Scene, SceneError> {
    todo!()
}

#[cfg(test)]
mod tests;
