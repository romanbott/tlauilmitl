use crate::decode::JsonObject;
use crate::vec3::Vec3;
use crate::{DecodeError, FromJson, Ray};

#[derive(Debug)]
pub struct Camera {
    pub position: Vec3,
    pub look_at: Vec3,
    pub fov_degrees: f64,
    pub basis: CameraBasis,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CameraBasis {
    pub forward: Vec3, // unit, toward `look_at`
    pub right: Vec3,   // unit, screen +u in world space
    pub up: Vec3,      // unit, screen +v in world space
}

impl Camera {
    pub fn new(position: Vec3, look_at: Vec3, fov_degrees: f64) -> Self {
        let forward = (look_at - position).normalized().unwrap();

        let world_up = if forward.cross(Vec3::E2).is_zero() {
            Vec3::E3
        } else {
            Vec3::E2
        };

        let right = forward.cross(world_up).normalized().unwrap();

        let up = right.cross(forward).normalized().unwrap();

        let basis = CameraBasis { forward, right, up };

        Self {
            position,
            look_at,
            fov_degrees,
            basis,
        }
    }

    pub fn ray_at(&self, width: usize, height: usize, x: usize, y: usize) -> Ray {
        let CameraBasis { forward, right, up } = self.basis;

        let half_w = (self.fov_degrees.to_radians() / 2.0).tan(); // horizontal fov

        let aspect = height as f64 / width as f64;
        let half_h = half_w * aspect;

        let alpha = 2.0 * (x as f64 + 0.5) / width as f64 - 1.0; // pixel centers
        let beta = 1.0 - 2.0 * (y as f64 + 0.5) / height as f64; // row 0 = top

        let direction = (forward + right * (alpha * half_w) + up * (beta * half_h))
            .normalized()
            .unwrap();

        Ray {
            origin: self.position,
            direction,
        }
    }
}

impl FromJson for Camera {
    fn from_json(
        value: &tlajtol_json::JsonValue,
        path: &crate::JsonPath,
    ) -> Result<Self, crate::DecodeError> {
        let object = JsonObject::new(value, path)?;

        let position = object.parse("posicion")?;
        let look_at = object.parse("mira_a")?;
        let fov_degrees = object.non_negative_number("fov")?;

        if position == look_at {
            return Err(DecodeError::InvalidValue {
                path: path.key("mira_a"),
                message: "must differ from 'posicion'".to_string(),
            });
        }

        if fov_degrees > 180.0 || fov_degrees <= 0.0 {
            return Err(DecodeError::InvalidValue {
                path: path.key("fov"),
                message: "must be between 0 and 180".to_string(),
            });
        }

        Ok(Self::new(position, look_at, fov_degrees))
    }
}

#[cfg(test)]
mod tests {
    use super::Camera;
    use crate::vec3::Vec3;

    #[test]
    fn test_basis_looking_down_z_is_right_handed() {
        // +X must be screen-right when looking down -Z.
        let basis = Camera::new([0., 0., 0.].into(), [0., 0., -3.].into(), 60.).basis;

        assert_eq!(basis.forward, -Vec3::E3);
        assert_eq!(basis.right, Vec3::E1);
        assert_eq!(basis.up, Vec3::E2);
    }

    #[test]
    fn test_basis_looking_straight_down_falls_back() {
        // forward parallel to world +Y degenerates cross; fallback +Z kicks in.
        let basis = Camera::new([0., 5., 0.].into(), [0., 0., 0.].into(), 60.).basis;

        assert_eq!(basis.forward, -Vec3::E2);
        assert_eq!(basis.right, -Vec3::E1);
        assert_eq!(basis.up, Vec3::E3);
    }

    #[test]
    fn test_basis_looking_straight_up_falls_back() {
        let basis = Camera::new([0., 0., 0.].into(), [0., 5., 0.].into(), 60.).basis;

        assert_eq!(basis.forward, Vec3::E2);
        assert_eq!(basis.right, Vec3::E1);
        assert_eq!(basis.up, Vec3::E3);
    }

    #[test]
    fn test_center_ray_points_forward() {
        let camera = Camera::new([0., 0., 0.].into(), [0., 0., -3.].into(), 60.);

        // 3x3 screen: pixel (1, 1) sits at alpha = beta = 0.
        let ray = camera.ray_at(3, 3, 1, 1);

        assert_eq!(ray.origin, camera.position);
        assert_eq!(ray.direction, -Vec3::E3);
    }

    #[test]
    fn test_screen_sides_follow_world_axes() {
        let camera = Camera::new([0., 0., 0.].into(), [0., 0., -3.].into(), 60.);

        assert!(camera.ray_at(4, 4, 3, 1).direction.x > 0.); // right edge
        assert!(camera.ray_at(4, 4, 0, 1).direction.x < 0.); // left edge
        assert!(camera.ray_at(4, 4, 1, 0).direction.y > 0.); // top row
        assert!(camera.ray_at(4, 4, 1, 3).direction.y < 0.); // bottom row
    }

    #[test]
    fn test_square_screen_has_diagonal_symmetry() {
        let camera = Camera::new([0., 0., 0.].into(), [0., 0., -3.].into(), 60.);

        let cornerish = camera.ray_at(4, 4, 3, 1).direction;
        let mirrored = camera.ray_at(4, 4, 2, 0).direction;

        assert_eq!(cornerish.x, mirrored.y);
        assert_eq!(cornerish.y, mirrored.x);
    }

    #[test]
    fn test_taller_image_has_steeper_top_rays() {
        let camera = Camera::new([0., 0., 0.].into(), [0., 0., -3.].into(), 60.);

        let tall = camera.ray_at(3, 3, 1, 0).direction;
        let short = camera.ray_at(3, 2, 1, 0).direction;

        assert!(tall.y > short.y);
    }

    #[test]
    fn test_horizontal_fov_sets_edge_slope() {
        let camera = Camera::new([0., 0., 0.].into(), [0., 0., -3.].into(), 90.);

        let ray = camera.ray_at(4, 3, 3, 1);
        let slope = ray.direction.x / ray.direction.z;
        let expected = -(0.75 * (90.0_f64 / 2.0).to_radians().tan());

        assert!((slope - expected).abs() < 1e-12);

        let camera = Camera::new([0., 0., 0.].into(), [0., 0., -3.].into(), 60.);

        let ray = camera.ray_at(4, 3, 3, 1);
        let slope = ray.direction.x / ray.direction.z;
        let expected = -(0.75 * (60.0_f64 / 2.0).to_radians().tan());

        assert!((slope - expected).abs() < 1e-12);
    }
}
