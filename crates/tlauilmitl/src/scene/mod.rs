use std::fmt;
use std::path::{Path, PathBuf};

use crate::FromJson;
use crate::camera::Camera;
use crate::color::Color;
use crate::decode::{DecodeError, JsonObject, JsonPath};
use crate::image::Image;
use crate::light::Light;
use crate::surface::Object;

pub struct Scene {
    pub image: Image,
    pub camera: Camera,
    pub background: Color,
    pub ambient_light: f64,
    pub lights: Vec<Light>,
    pub objects: Vec<Object>,
}

impl FromJson for Scene {
    fn from_json(value: &tlajtol_json::JsonValue, path: &JsonPath) -> Result<Self, DecodeError> {
        let object = JsonObject::new(value, path)?;

        Ok(Self {
            image: object.parse("imagen")?,
            camera: object.parse("camara")?,
            background: object.parse("fondo")?,
            ambient_light: object.non_negative_number("luz_ambiental")?,
            lights: object.array("luces")?,
            objects: object.array("objetos")?,
        })
    }
}

#[derive(Debug)]
pub enum SceneError {
    Io {
        path: PathBuf,
        source: std::io::Error,
    },
    Decode {
        path: PathBuf,
        error: DecodeError,
    },
}

impl SceneError {
    pub fn io(path: &Path, source: std::io::Error) -> Self {
        Self::Io {
            path: path.to_path_buf(),
            source,
        }
    }

    pub fn decode(path: &Path, error: DecodeError) -> Self {
        Self::Decode {
            path: path.to_path_buf(),
            error,
        }
    }

    pub fn file(&self) -> &Path {
        match self {
            Self::Io { path, .. } | Self::Decode { path, .. } => path,
        }
    }

    pub fn json_path(&self) -> Option<&JsonPath> {
        match self {
            Self::Io { .. } => None,
            Self::Decode { error, .. } => error.path(),
        }
    }

    pub fn decode_error(&self) -> Option<&DecodeError> {
        match self {
            Self::Io { .. } => None,
            Self::Decode { error, .. } => Some(error),
        }
    }
}

impl fmt::Display for SceneError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io { path, source } => {
                write!(f, "cannot read scene '{}': {source}", path.display())
            }
            Self::Decode { path, error } => write!(f, "{}: {error}", path.display()),
        }
    }
}

impl std::error::Error for SceneError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io { source, .. } => Some(source),
            Self::Decode { error, .. } => Some(error),
        }
    }
}

pub fn parse_scene(text: &str) -> Result<Scene, DecodeError> {
    let value = tlajtol_json::parse(text).map_err(DecodeError::Json)?;
    Scene::from_json(&value, &JsonPath::root())
}

pub fn load_scene(path: impl AsRef<Path>) -> Result<Scene, SceneError> {
    let path = path.as_ref();

    let file_content =
        std::fs::read_to_string(path).map_err(|error| SceneError::io(path, error))?;

    parse_scene(&file_content).map_err(|error| SceneError::decode(path, error))
}

#[cfg(test)]
mod tests;
