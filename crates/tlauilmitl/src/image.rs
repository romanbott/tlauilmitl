use crate::scene::FromJson;

pub struct Image {
    pub width: usize,
    pub height: usize,
}

impl FromJson for Image {
    fn from_json(
        value: &tlajtol_json::JsonValue,
        path: &crate::scene::JsonPath,
    ) -> Result<Self, crate::scene::SceneError> {
        todo!()
    }
}
