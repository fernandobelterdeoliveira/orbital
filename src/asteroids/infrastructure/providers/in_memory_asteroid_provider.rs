use async_trait::async_trait;

use crate::asteroids::application::errors::ApplicationError;
use crate::asteroids::application::ports::asteroid_provider::AsteroidProvider;
use crate::asteroids::domain::entities::asteroid::Asteroid;
use crate::asteroids::domain::value_objects::date_range::DateRange;

pub struct InMemoryAsteroidProvider;

#[async_trait]
impl AsteroidProvider for InMemoryAsteroidProvider {
    async fn fetch(&self, _range: &DateRange) -> Result<Vec<Asteroid>, ApplicationError> {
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
    use chrono::NaiveDate;

    use super::*;
    use crate::asteroids::application::use_cases::list_hazardous_asteroids::ListHazardousAsteroids;

    #[tokio::test]
    async fn should_only_list_potentially_hazardous_asteroids() {
        let date = NaiveDate::from_ymd_opt(2026, 12, 10).unwrap();
        let range = DateRange::new(date, date).unwrap();
        let use_case = ListHazardousAsteroids::new(InMemoryAsteroidProvider);

        let asteroids = use_case
            .execute(&range)
            .await
            .expect("Expected successful operation");
        let ids: Vec<_> = asteroids.iter().map(Asteroid::id).collect();

        assert_eq!(ids, ["001", "003"]);
    }
}
