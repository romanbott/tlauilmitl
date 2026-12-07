use crate::Color;
use crate::decode::{DecodeError, FromJson, JsonObject, JsonPath};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Image {
    pub width: usize,
    pub height: usize,
}

impl FromJson for Image {
    fn from_json(value: &tlajtol_json::JsonValue, path: &JsonPath) -> Result<Self, DecodeError> {
        let object = JsonObject::new(value, path)?;

        Ok(Self {
            width: object.positive_usize("ancho")?,
            height: object.positive_usize("alto")?,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Framebuffer {
    pub width: usize,
    pub height: usize,
    pub pixels: Vec<Color>,
}

impl Framebuffer {
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            pixels: vec![Color::BLACK; width * height],
        }
    }

    pub fn get(&self, x: usize, y: usize) -> Color {
        self.pixels[y * self.width + x]
    }

    pub fn set(&mut self, x: usize, y: usize, color: Color) {
        self.pixels[y * self.width + x] = color;
    }
}

#[cfg(test)]
mod test {
    use crate::Color;

    use super::Framebuffer;

    #[test]
    fn test_framebuffer_set_get() {
        let mut buff = Framebuffer::new(10, 10);

        buff.set(1, 2, Color::WHITE);
        buff.set(2, 1, Color::BLUE);

        assert_eq!(buff.get(1, 2), Color::WHITE);
        assert_eq!(buff.get(2, 1), Color::BLUE);
        assert_eq!(buff.get(1, 1), Color::BLACK);
        assert_eq!(buff.get(2, 2), Color::BLACK);
    }
}
