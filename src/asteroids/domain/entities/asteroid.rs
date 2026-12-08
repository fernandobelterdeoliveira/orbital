use crate::asteroids::domain::errors::AsteroidError;



pub struct Asteroid {
    id: String,
    name: String,
    diameter_m: f64,
    potentially_hazardous: bool,
}

impl Asteroid {
    pub fn new(
        id: String,
        name: String,
        diameter_m: f64,
        potentially_hazardous: bool,
    ) -> Result<Self, AsteroidError>{

        if id.trim().is_empty(){
            return Err(AsteroidError::EmptyId);
        }

        if name.trim().is_empty(){
            return Err(AsteroidError::EmptyName);
        }

        if !diameter_m.is_finite() || diameter_m <= 0.0{
            return Err(AsteroidError::InvalidDiameter);
        }

        Ok(Self{
            id,
            name,
            diameter_m,
            potentially_hazardous,
        })
    }

    pub fn id(&self) -> &str{
        &self.id
    }
    pub fn name(&self) -> &str{
        &self.name
    }

    pub fn diameter_m(&self) -> f64{
        self.diameter_m
    }

    pub fn potentially_hazardous(&self) -> bool{
        self.potentially_hazardous
    }

    pub fn diameter_km(&self) -> f64{
        self.diameter_m / 1000.0
    }

}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn should_convert_diameter_to_kilometers() {
        let asteroid = Asteroid::new(
            String::from("001"),
            String::from("Test Asteroid"),
            1000.0,
            false,
        ).expect("Expected a valid asteroid");
        assert_eq!(asteroid.diameter_km(), 1.0);
    }
}