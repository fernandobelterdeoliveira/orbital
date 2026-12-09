use async_trait::async_trait;

use crate::asteroids::application::errors::ApplicationError;
use crate::asteroids::domain::entities::asteroid::Asteroid;

#[async_trait]
pub trait AsteroidProvider: Send + Sync {
    async fn fetch_all(&self) -> Result<Vec<Asteroid>, ApplicationError>;
}
