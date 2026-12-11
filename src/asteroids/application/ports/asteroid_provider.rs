use std::sync::Arc;

use async_trait::async_trait;

use crate::asteroids::application::errors::ApplicationError;
use crate::asteroids::domain::entities::asteroid::Asteroid;
use crate::asteroids::domain::value_objects::date_range::DateRange;

#[async_trait]
pub trait AsteroidProvider: Send + Sync {
    async fn fetch(&self, range: &DateRange) -> Result<Vec<Asteroid>, ApplicationError>;
}

#[async_trait]
impl<P: AsteroidProvider + ?Sized> AsteroidProvider for Arc<P> {
    async fn fetch(&self, range: &DateRange) -> Result<Vec<Asteroid>, ApplicationError> {
        self.as_ref().fetch(range).await
    }
}
