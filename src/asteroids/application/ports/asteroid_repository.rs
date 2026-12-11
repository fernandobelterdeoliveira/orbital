use async_trait::async_trait;

use crate::asteroids::application::errors::ApplicationError;
use crate::asteroids::domain::entities::asteroid::Asteroid;
use crate::asteroids::domain::value_objects::date_range::DateRange;

#[async_trait]
pub trait AsteroidRepository: Send + Sync {
    async fn save(&self, asteroid: &Asteroid) -> Result<(), ApplicationError>;
    async fn find_by_id(&self, id: &str) -> Result<Option<Asteroid>, ApplicationError>;
    async fn find_by_date_range(
        &self,
        range: &DateRange,
    ) -> Result<Vec<Asteroid>, ApplicationError>;
}
