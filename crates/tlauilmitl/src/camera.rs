use crate::vec3::Vec3;

pub struct Camera {
    pub position: Vec3,
    pub look_at: Vec3,
    pub fov_degrees: f64,
}
