use crate::asteroids::application::errors::ApplicationError;
use crate::asteroids::application::ports::asteroid_provider::AsteroidProvider;
use crate::asteroids::domain::entities::asteroid::Asteroid;
use crate::asteroids::domain::value_objects::date_range::DateRange;

pub struct ListHazardousAsteroids<P: AsteroidProvider> {
    provider: P,
}

impl<P: AsteroidProvider> ListHazardousAsteroids<P> {
    pub fn new(provider: P) -> Self {
        Self { provider }
    }

    pub async fn execute(&self, range: &DateRange) -> Result<Vec<Asteroid>, ApplicationError> {
        let asteroids = self.provider.fetch(range).await?;

        let hazardous = asteroids
            .into_iter()
            .filter(|asteroid| asteroid.potentially_hazardous())
            .collect();

        Ok(hazardous)
    }
}
