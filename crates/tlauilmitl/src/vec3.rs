use crate::decode::{DecodeError, FromJson, JsonPath, extract_number_array};

#[derive(Clone, Debug, PartialEq)]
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

    pub fn is_zero(&self) -> bool {
        *self == Self::ZERO
    }

    pub fn dot(&self, other: Self) -> f64 {
        todo!()
    }

    pub fn cross(&self, other: Self) -> Self {
        todo!()
    }

    pub fn norm(&self) -> f64 {
        todo!()
    }

    pub fn normalized(&self) -> Self {
        todo!()
    }
}
impl std::ops::Add for Vec3 {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        todo!()
    }
}
impl std::ops::Sub for Vec3 {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        todo!()
    }
}
impl std::ops::Neg for Vec3 {
    type Output = Self;

    fn neg(self) -> Self::Output {
        todo!()
    }
}
impl std::ops::Mul<f64> for Vec3 {
    type Output = Self;

    fn mul(self, rhs: f64) -> Self::Output {
        todo!()
    }
}
impl std::ops::Mul<Vec3> for f64 {
    type Output = Vec3;

    fn mul(self, rhs: Vec3) -> Self::Output {
        todo!()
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
