use crate::asteroids::domain::errors::AsteroidError;

#[derive(Debug, PartialEq)]
pub struct Diameter(f64);

impl Diameter {
    pub fn new(meters: f64) -> Result<Self, AsteroidError> {
        if !meters.is_finite() || meters < 0.0 {
            return Err(AsteroidError::InvalidDiameter);
        }
        Ok(Diameter(meters))
    }

    pub fn meters(&self) -> f64 {
        self.0
    }

    pub fn kilometers(&self) -> f64 {
        self.0 / 1000.0
    }
}
