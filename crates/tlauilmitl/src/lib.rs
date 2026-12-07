#[cfg(test)]
macro_rules! assert_approx {
    ($left:expr, $right:expr) => {
        assert_approx!($left, $right, 1e-9);
    };
    ($left:expr, $right:expr, $tol:expr) => {{
        let left = $left;
        let right = $right;

        assert!(
            (left - right).abs() <= $tol,
            "assert_approx failed: {left} vs {right} (diff {}, tol {})",
            (left - right).abs(),
            $tol,
        );
    }};
}

pub mod camera;
pub mod color;
pub mod decode;
pub mod image;
pub mod light;
pub mod ppm;
pub mod ray;
pub mod renderer;
pub mod scene;
pub mod surface;
pub mod vec3;

pub use camera::Camera;
pub use color::Color;
pub use decode::{DecodeError, FromJson, JsonPath};
pub use image::Image;
pub use light::Light;
pub use ray::Ray;
pub use renderer::{ChunkedRenderer, Renderer, SequentialRenderer};
pub use scene::{Scene, SceneError, load_scene, parse_scene};
pub use surface::{Object, Plane, Sphere};
pub use vec3::Vec3;
