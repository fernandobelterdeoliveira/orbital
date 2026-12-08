use crate::asteroids::domain::errors::AsteroidError;

#[derive(Debug, Clone, PartialEq)]
pub struct CloseApproach {
    date: String,
    velocity_kmh: f64,
    miss_distance_km: f64,
    orbiting_body: String,
}

impl CloseApproach {
    pub fn new(
        date: String,
        velocity_kmh: f64,
        miss_distance_km: f64,
        orbiting_body: String,
    ) -> Result<Self, AsteroidError> {
        if date.trim().is_empty() {
            return Err(AsteroidError::InvalidDate);
        }

        if !velocity_kmh.is_finite() || velocity_kmh < 0.0 {
            return Err(AsteroidError::InvalidVelocity);
        }

        if !miss_distance_km.is_finite() || miss_distance_km < 0.0 {
            return Err(AsteroidError::InvalidDistance);
        }

        if orbiting_body.trim().is_empty() {
            return Err(AsteroidError::EmptyOrbitingBody);
        }

        Ok(Self {
            date,
            velocity_kmh,
            miss_distance_km,
            orbiting_body,
        })
    }

    pub fn date(&self) -> &str {
        &self.date
    }

    pub fn velocity_kmh(&self) -> f64 {
        self.velocity_kmh
    }

    pub fn miss_distance_km(&self) -> f64 {
        self.miss_distance_km
    }

    pub fn orbiting_body(&self) -> &str {
        &self.orbiting_body
    }
}
