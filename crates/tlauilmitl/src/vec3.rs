use crate::scene::FromJson;

#[derive(Clone, Debug, PartialEq)]
pub struct Vec3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

impl FromJson for Vec3 {
    fn from_json(
        value: &tlajtol_json::JsonValue,
        path: &crate::scene::JsonPath,
    ) -> Result<Self, crate::scene::SceneError> {
        todo!()
    }
}
