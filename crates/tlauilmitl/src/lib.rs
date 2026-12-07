pub mod camera;
pub mod color;
pub mod decode;
pub mod image;
pub mod light;
pub mod ray;
pub mod scene;
pub mod surface;
pub mod vec3;

pub use camera::Camera;
pub use color::Color;
pub use decode::{DecodeError, FromJson, JsonPath};
pub use image::Image;
pub use light::Light;
pub use ray::Ray;
pub use scene::{Scene, SceneError, load_scene, parse_scene};
pub use surface::{Object, Plane, Sphere};
pub use vec3::Vec3;
