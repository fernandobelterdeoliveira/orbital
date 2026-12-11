use async_trait::async_trait;

use crate::asteroids::application::errors::ApplicationError;
use crate::asteroids::application::ports::{
    asteroid_provider::AsteroidProvider, asteroid_repository::AsteroidRepository,
};
use crate::asteroids::domain::entities::asteroid::Asteroid;
use crate::asteroids::domain::value_objects::date_range::DateRange;

#[derive(Clone)]
pub struct StoredAsteroidProvider<R: AsteroidRepository> {
    repository: R,
}

impl<R: AsteroidRepository> StoredAsteroidProvider<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }
}

#[async_trait]
impl<R: AsteroidRepository> AsteroidProvider for StoredAsteroidProvider<R> {
    async fn fetch(&self, range: &DateRange) -> Result<Vec<Asteroid>, ApplicationError> {
        self.repository.find_by_date_range(range).await
    }
}
