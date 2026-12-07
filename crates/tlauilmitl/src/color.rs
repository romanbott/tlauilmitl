use crate::decode::{DecodeError, FromJson, JsonPath, extract_number_array};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Color {
    pub r: f64,
    pub g: f64,
    pub b: f64,
}

impl std::ops::Add for Color {
    type Output = Color;

    fn add(self, rhs: Self) -> Self::Output {
        Self {
            r: self.r + rhs.r,
            b: self.b + rhs.b,
            g: self.g + rhs.g,
        }
    }
}
impl std::ops::Mul<f64> for Color {
    type Output = Color;

    fn mul(self, rhs: f64) -> Self::Output {
        Color {
            r: self.r * rhs,
            b: self.b * rhs,
            g: self.g * rhs,
        }
    }
}

impl Color {
    pub const BLACK: Color = Color {
        r: 0.0,
        g: 0.0,
        b: 0.0,
    };

    pub const WHITE: Color = Color {
        r: 1.0,
        g: 1.0,
        b: 1.0,
    };

    pub const RED: Color = Color {
        r: 1.0,
        g: 0.0,
        b: 0.0,
    };

    pub const GREEN: Color = Color {
        r: 0.0,
        g: 1.0,
        b: 0.0,
    };

    pub const BLUE: Color = Color {
        r: 0.0,
        g: 0.0,
        b: 1.0,
    };

    /// Clamps each component to [0, 1].
    pub fn clamped(self) -> Self {
        Self {
            r: self.r.clamp(0.0, 1.0),
            b: self.b.clamp(0.0, 1.0),
            g: self.g.clamp(0.0, 1.0),
        }
    }
}

impl FromJson for Color {
    fn from_json(value: &tlajtol_json::JsonValue, path: &JsonPath) -> Result<Self, DecodeError> {
        let values = extract_number_array(value, path)?;
        if values.len() != 3 {
            return Err(DecodeError::InvalidValue {
                path: path.clone(),
                message: format!("expected 3 numbers, found {}", values.len()),
            });
        }

        if values.len() != 3 {
            return Err(DecodeError::InvalidValue {
                path: path.clone(),
                message: format!("expected 3 numbers, found {}", values.len()),
            });
        }

        for (index, v) in values.iter().enumerate() {
            if *v < 0. || *v > 1. {
                return Err(DecodeError::InvalidValue {
                    path: path.index(index),
                    message: "Value should be between 0 and 1.".to_string(),
                });
            }
        }

        Ok(Self {
            r: values[0],
            g: values[1],
            b: values[2],
        })
    }
}

#[cfg(test)]
mod tests {
    use super::Color;

    fn color(r: f64, g: f64, b: f64) -> Color {
        Color { r, g, b }
    }

    #[test]
    fn test_color_add_is_componentwise() {
        let a = color(0.25, 0.5, 0.125);
        let b = color(0.5, 0.125, 0.25);

        assert_eq!(a + b, color(0.75, 0.625, 0.375));
    }

    #[test]
    fn test_color_add_is_commutative() {
        let a = color(0.25, 0.5, 0.125);
        let b = color(0.5, 0.125, 0.25);

        assert_eq!(a + b, b + a);
    }

    #[test]
    fn test_color_scalar_mul_is_componentwise() {
        assert_eq!(color(0.5, 0.25, 1.0) * 0.5, color(0.25, 0.125, 0.5));
    }

    #[test]
    fn test_color_scalar_mul_distributes_add() {
        let a = color(0.25, 0.5, 0.125);
        let b = color(0.5, 0.125, 0.25);

        assert_eq!((a + b) * 0.5, a * 0.5 + b * 0.5);
    }

    #[test]
    fn test_color_clamped_limits_range() {
        assert_eq!(color(1.2, -0.3, 0.5).clamped(), color(1.0, 0.0, 0.5));
        assert_eq!(color(0.0, 0.5, 1.0).clamped(), color(0.0, 0.5, 1.0));
    }

    #[test]
    fn test_color_clamp_is_idempotent() {
        let color = color(1.2, -0.3, 0.5);

        assert_eq!(color.clamped().clamped(), color.clamped());
    }
}
