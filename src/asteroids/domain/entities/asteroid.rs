use crate::asteroids::domain::errors::AsteroidError;
use crate::asteroids::domain::value_objects::asteroid_id::AsteroidId;
use crate::asteroids::domain::value_objects::close_approach::CloseApproach;
use crate::asteroids::domain::value_objects::diameter::Diameter;

pub struct Asteroid {
    id: AsteroidId,
    name: String,
    diameter: Diameter,
    potentially_hazardous: bool,
    close_approaches: Vec<CloseApproach>,
}

impl Asteroid {
    pub fn new(
        id: String,
        name: String,
        diameter_m: f64,
        potentially_hazardous: bool,
    ) -> Result<Self, AsteroidError> {
        let id = AsteroidId::new(id)?;

        if name.trim().is_empty() {
            return Err(AsteroidError::EmptyName);
        }

        let diameter = Diameter::new(diameter_m)?;

        Ok(Self {
            id,
            name,
            diameter,
            potentially_hazardous,
            close_approaches: Vec::new(),
        })
    }

    pub fn add_close_approach(&mut self, approach: CloseApproach) {
        self.close_approaches.push(approach);
    }

    pub fn close_approaches(&self) -> &[CloseApproach] {
        &self.close_approaches
    }

    pub fn approach_count(&self) -> usize {
        self.close_approaches.len()
    }

    pub fn id(&self) -> &str {
        self.id.as_str()
    }
    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn diameter_m(&self) -> f64 {
        self.diameter.meters()
    }

    pub fn potentially_hazardous(&self) -> bool {
        self.potentially_hazardous
    }

    pub fn diameter_km(&self) -> f64 {
        self.diameter.kilometers()
    }

    pub fn closest_approach(&self) -> Option<&CloseApproach> {
        self.close_approaches
            .iter()
            .min_by(|a, b| a.miss_distance_km().total_cmp(&b.miss_distance_km()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn should_return_none_without_approaches() {
        let asteroid = Asteroid::new("001".into(), "Test Asteroid".into(), 340.0, false)
            .expect("Invalid asteroid");

        assert_eq!(asteroid.approach_count(), 0);
        assert!(asteroid.closest_approach().is_none());
    }

    #[test]
    fn should_count_approaches_and_find_the_closest() {
        let mut asteroid = Asteroid::new("001".into(), "Test Asteroid".into(), 340.0, false)
            .expect("Invalid asteroid");

        for distance in [85_000.0, 32_000.0, 54_000.0] {
            let approach =
                CloseApproach::new("2029-04-13".into(), 28_000.0, distance, "Earth".into())
                    .expect("Invalid approach");
            asteroid.add_close_approach(approach);
        }

        assert_eq!(asteroid.approach_count(), 3);
        assert_eq!(
            asteroid
                .closest_approach()
                .map(CloseApproach::miss_distance_km),
            Some(32_000.0),
        );
    }

    #[test]
    fn should_create_new_diameter() {
        let diameter = Diameter::new(340.0).expect("Expected validdiameter");

        assert_eq!(diameter.meters(), 340.0);
    }

    #[test]
    fn should_convert_meters_to_kilometers() {
        let diameter = Diameter::new(1000.0).expect("Expected validdiameter");
        assert_eq!(diameter.kilometers(), 1.0);
    }

    #[test]
    fn should_reject_negative_diameter() {
        let result = Diameter::new(-100.0);

        assert_eq!(result, Err(AsteroidError::InvalidDiameter));
    }
}
