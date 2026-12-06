use crate::scene::FromJson;

#[derive(Clone, Debug, PartialEq)]
pub struct Color {
    pub r: f64,
    pub g: f64,
    pub b: f64,
}

impl FromJson for Color {
    fn from_json(
        value: &tlajtol_json::JsonValue,
        path: &crate::scene::JsonPath,
    ) -> Result<Self, crate::scene::SceneError> {
        todo!()
    }
}
