use crate::asteroids::application::errors::ApplicationError;
use crate::asteroids::application::ports::asteroid_provider::AsteroidProvider;
use crate::asteroids::domain::entities::asteroid::Asteroid;
use crate::asteroids::domain::value_objects::date_range::DateRange;

pub struct ListAsteroids<P: AsteroidProvider> {
    provider: P,
}

impl<P: AsteroidProvider> ListAsteroids<P> {
    pub fn new(provider: P) -> Self {
        Self { provider }
    }

    pub async fn execute(&self, range: &DateRange) -> Result<Vec<Asteroid>, ApplicationError> {
        self.provider.fetch(range).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use async_trait::async_trait;
    use chrono::NaiveDate;

    struct EmptyProvider;

    #[async_trait]
    impl AsteroidProvider for EmptyProvider {
        async fn fetch(&self, _range: &DateRange) -> Result<Vec<Asteroid>, ApplicationError> {
            Ok(Vec::new())
        }
    }

    #[tokio::test]
    async fn should_return_empty_list() {
        let date = NaiveDate::from_ymd_opt(2026, 12, 10).unwrap();
        let range = DateRange::new(date, date).unwrap();
        let provider = EmptyProvider;

        let use_case = ListAsteroids::new(provider);

        let result = use_case
            .execute(&range)
            .await
            .expect("Expected successful operation");

        assert!(result.is_empty());
    }
}
