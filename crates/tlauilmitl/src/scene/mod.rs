use crate::camera::Camera;
use crate::color::Color;
use crate::image::Image;
use crate::light::Light;
use crate::surface::{Object, Surface};

pub struct Scene {
    pub image: Image,
    pub camera: Camera,
    pub background: Color,
    pub ambient_light: f64,
    pub lights: Vec<Light>,
    pub objects: Vec<Object>,
}
