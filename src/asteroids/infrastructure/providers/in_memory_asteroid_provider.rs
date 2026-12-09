use async_trait::async_trait;

use crate::asteroids::application::errors::ApplicationError;
use crate::asteroids::application::ports::asteroid_provider::AsteroidProvider;
use crate::asteroids::domain::entities::asteroid::Asteroid;

pub struct InMemoryAsteroidProvider;

#[async_trait]
impl AsteroidProvider for InMemoryAsteroidProvider {
    async fn fetch_all(&self) -> Result<Vec<Asteroid>, ApplicationError> {
        // The last two records are fictional examples.
        [
            ("001", "Apophis", 340.0, true),
            ("002", "Demo A", 200.0, false),
            ("003", "Demo B", 450.0, true),
        ]
        .into_iter()
        .map(|(id, name, diameter, hazardous)| {
            Asteroid::new(id.into(), name.into(), diameter, hazardous)
                .map_err(|_| ApplicationError::InvalidData)
        })
        .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::asteroids::application::use_cases::list_hazardous_asteroids::ListHazardousAsteroids;

    #[tokio::test]
    async fn should_only_list_potentially_hazardous_asteroids() {
        let use_case = ListHazardousAsteroids::new(InMemoryAsteroidProvider);

        let asteroids = use_case
            .execute()
            .await
            .expect("Expected successful operation");
        let ids: Vec<_> = asteroids.iter().map(Asteroid::id).collect();

        assert_eq!(ids, ["001", "003"]);
    }
}
