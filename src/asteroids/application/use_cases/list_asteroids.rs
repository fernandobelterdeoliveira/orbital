use crate::asteroids::application::errors::ApplicationError;
use crate::asteroids::application::ports::asteroid_provider::AsteroidProvider;
use crate::asteroids::domain::entities::asteroid::Asteroid;

pub struct ListAsteroids<P: AsteroidProvider> {
    provider: P,
}

impl<P: AsteroidProvider> ListAsteroids<P> {
    pub fn new(provider: P) -> Self {
        Self { provider }
    }

    pub async fn execute(&self) -> Result<Vec<Asteroid>, ApplicationError> {
        self.provider.fetch_all().await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use async_trait::async_trait;

    struct EmptyProvider;

    #[async_trait]
    impl AsteroidProvider for EmptyProvider {
        async fn fetch_all(&self) -> Result<Vec<Asteroid>, ApplicationError> {
            Ok(Vec::new())
        }
    }

    #[tokio::test]
    async fn should_return_empty_list() {
        let provider = EmptyProvider;

        let use_case = ListAsteroids::new(provider);

        let result = use_case
            .execute()
            .await
            .expect("Expected successful operation");

        assert!(result.is_empty());
    }
}
