use crate::decode::{DecodeError, FromJson, JsonPath, extract_number_array};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vec3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

impl Vec3 {
    pub const ZERO: Self = Self {
        x: 0.0,
        y: 0.0,
        z: 0.0,
    };
    pub const E1: Vec3 = Vec3 {
        x: 1.,
        y: 0.,
        z: 0.,
    };
    pub const E2: Vec3 = Vec3 {
        x: 0.,
        y: 1.,
        z: 0.,
    };
    pub const E3: Vec3 = Vec3 {
        x: 0.,
        y: 0.,
        z: 1.,
    };

    pub fn is_zero(self) -> bool {
        self == Self::ZERO
    }

    pub fn dot(self, other: Self) -> f64 {
        self.x * other.x + self.y * other.y + self.z * other.z
    }

    pub fn cross(self, other: Self) -> Self {
        Self {
            x: self.y * other.z - self.z * other.y,
            y: self.z * other.x - self.x * other.z,
            z: self.x * other.y - self.y * other.x,
        }
    }

    pub fn norm(self) -> f64 {
        self.dot(self).sqrt()
    }

    pub fn normalized(self) -> Option<Self> {
        let norm = self.norm();

        if norm == 0.0 {
            None
        } else {
            Some((1.0 / norm) * self)
        }
    }
}
impl std::ops::Add for Vec3 {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
            z: self.z + rhs.z,
        }
    }
}
impl std::ops::Sub for Vec3 {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        Self {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
            z: self.z - rhs.z,
        }
    }
}
impl std::ops::Neg for Vec3 {
    type Output = Self;

    fn neg(self) -> Self::Output {
        Self {
            x: -self.x,
            y: -self.y,
            z: -self.z,
        }
    }
}
impl std::ops::Mul<f64> for Vec3 {
    type Output = Self;

    fn mul(self, rhs: f64) -> Self::Output {
        Self {
            x: self.x * rhs,
            y: self.y * rhs,
            z: self.z * rhs,
        }
    }
}
impl std::ops::Mul<Vec3> for f64 {
    type Output = Vec3;

    fn mul(self, rhs: Vec3) -> Self::Output {
        Vec3 {
            x: self * rhs.x,
            y: self * rhs.y,
            z: self * rhs.z,
        }
    }
}

impl std::ops::AddAssign for Vec3 {
    fn add_assign(&mut self, rhs: Self) {
        *self = *self + rhs;
    }
}
impl std::ops::SubAssign for Vec3 {
    fn sub_assign(&mut self, rhs: Self) {
        *self = *self - rhs;
    }
}
impl std::ops::MulAssign<f64> for Vec3 {
    fn mul_assign(&mut self, rhs: f64) {
        *self = *self * rhs;
    }
}

impl From<&[f64; 3]> for Vec3 {
    fn from(value: &[f64; 3]) -> Self {
        Self {
            x: value[0],
            y: value[1],
            z: value[2],
        }
    }
}

impl From<[f64; 3]> for Vec3 {
    fn from(value: [f64; 3]) -> Self {
        Self {
            x: value[0],
            y: value[1],
            z: value[2],
        }
    }
}

impl FromJson for Vec3 {
    fn from_json(value: &tlajtol_json::JsonValue, path: &JsonPath) -> Result<Self, DecodeError> {
        let values = extract_number_array(value, path)?;
        if values.len() != 3 {
            return Err(DecodeError::InvalidValue {
                path: path.clone(),
                message: format!("expected 3 numbers, found {}", values.len()),
            });
        }

        Ok(Vec3 {
            x: values[0],
            y: values[1],
            z: values[2],
        })
    }
}

#[cfg(test)]
mod tests {
    use super::Vec3;

    #[test]
    fn test_add_commutes() {
        let v: Vec3 = [1.5, 0.25, -2.].into();
        let w: Vec3 = [2.25, -0.5, 0.125].into();

        assert_eq!(v + w, w + v);
    }

    #[test]
    fn test_sub_is_inverse_of_add() {
        let v: Vec3 = [1.5, 0.25, -2.].into();
        let w: Vec3 = [2.25, -0.5, 0.125].into(); // dyadic: sums are exact

        assert_eq!((v + w) - w, v);
    }

    #[test]
    fn test_neg_is_involution() {
        let v: Vec3 = [1.5, 0.25, -2.].into();

        assert_eq!(-(-v), v);
    }

    #[test]
    fn test_adding_negation_gives_zero() {
        let v: Vec3 = [1.5, 0.25, -2.].into();

        assert_eq!(v + (-v), Vec3::ZERO);
    }

    #[test]
    fn test_scalar_mul_agrees_from_both_sides() {
        let v: Vec3 = [1.5, 0.25, -2.].into();

        assert_eq!(2.0 * v, v * 2.0);
    }

    #[test]
    fn test_scalar_mul_distributes_add() {
        let v: Vec3 = [1.5, 0.25, -2.].into();
        let w: Vec3 = [2.25, -0.5, 0.125].into();

        assert_eq!(2.0 * (v + w), 2.0 * v + 2.0 * w);
    }

    #[test]
    fn test_scalar_mul_by_zero_gives_zero() {
        let v: Vec3 = [1.5, -0.25, 2.].into();

        assert_eq!(0.0 * v, Vec3::ZERO);
    }

    #[test]
    fn test_assign_ops_match_binary_ops() {
        let v: Vec3 = [1.5, 0.25, -2.].into();
        let w: Vec3 = [2.25, -0.5, 0.125].into();

        let mut acc = v;
        acc += w;
        assert_eq!(acc, v + w);

        acc -= w;
        assert_eq!(acc, v);

        acc *= 2.0;
        assert_eq!(acc, 2.0 * v);
    }

    #[test]
    fn test_dot_commutes() {
        let v: Vec3 = (&[1., 2., 3.]).into();
        let w: Vec3 = (&[-1., 0., 1.]).into();

        assert_eq!(v.dot(w), w.dot(v));
    }

    #[test]
    fn test_dot_distributes_sum() {
        let v: Vec3 = (&[1., 2., 3.]).into();
        let w: Vec3 = (&[-1., 0., 1.]).into();
        let z: Vec3 = (&[3., 4., 1.]).into();

        assert_eq!((v + w).dot(z), v.dot(z) + w.dot(z));
        assert_eq!(v.dot(w + z), v.dot(w) + v.dot(z));
    }

    #[test]
    fn test_dot_commutes_with_scalar_prod() {
        let v: Vec3 = (&[1., 2., 3.]).into();
        let w: Vec3 = (&[-1., 0., 1.]).into();
        let lambda = 2.5;

        assert_eq!((lambda * v).dot(w), lambda * (v.dot(w)),);
        assert_eq!(v.dot(lambda * w), lambda * (v.dot(w)),);
    }

    #[test]
    fn test_norm() {
        let v: Vec3 = (&[1., 0., 0.]).into();
        let w: Vec3 = (&[-3., 4., 0.]).into();
        let lambda = 2.5;

        assert_eq!(v.norm(), 1.);
        assert_eq!(w.norm(), 5.);
        assert_eq!((lambda * w).norm(), lambda.abs() * w.norm());
    }

    #[test]
    fn test_norm_of_zero_is_zero() {
        assert_eq!(Vec3::ZERO.norm(), 0.);
    }

    #[test]
    fn test_normalized_is_unit_and_directional() {
        let v: Vec3 = [8., 0., 0.].into();

        assert_eq!(v.normalized(), Some(Vec3::E1));
        assert_eq!(Vec3::from([0., 0., -4.]).normalized(), Some(-Vec3::E3));
    }

    #[test]
    fn test_normalized_of_unit_is_itself() {
        assert_eq!(Vec3::E2.normalized(), Some(Vec3::E2));
    }

    #[test]
    fn test_dot_of_self_is_norm_squared() {
        let v: Vec3 = [3., 4., 0.].into();

        assert_eq!(v.dot(v), v.norm() * v.norm());
    }

    #[test]
    fn test_normalize_idempotent() {
        let v: Vec3 = (&[1., 0., 0.]).into();

        assert_eq!(v.normalized().unwrap().normalized(), v.normalized());
    }

    #[test]
    fn test_cross_anti_commutes() {
        let v: Vec3 = [1., 2., 3.].into();
        let w: Vec3 = [-2., 1., -4.].into();

        assert_eq!(v.cross(w), -(w.cross(v)));
    }

    #[test]
    fn test_cross_of_parallel_is_zero() {
        let v: Vec3 = [1.5, 2.25, -3.].into();

        assert_eq!(v.cross(v), Vec3::ZERO);
    }

    #[test]
    fn test_cross_is_perpendicular_to_operands() {
        let v: Vec3 = [1., 2., 3.].into();
        let w: Vec3 = [-2., 1., -4.].into();

        let cross = v.cross(w);

        assert_eq!(cross.dot(v), 0.);
        assert_eq!(cross.dot(w), 0.);
    }

    #[test]
    fn test_cross_is_right_handed() {
        assert_eq!(Vec3::E1.cross(Vec3::E2), Vec3::E3);
        assert_eq!(Vec3::E2.cross(Vec3::E3), Vec3::E1);
        assert_eq!(Vec3::E3.cross(Vec3::E1), Vec3::E2);
    }
}
