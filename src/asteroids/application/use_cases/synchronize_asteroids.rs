use std::time::Instant;

use crate::asteroids::application::dtos::synchronization_result::SynchronizationResult;
use crate::asteroids::application::errors::ApplicationError;
use crate::asteroids::application::ports::{
    asteroid_provider::AsteroidProvider, asteroid_repository::AsteroidRepository,
};
use crate::asteroids::domain::value_objects::date_range::DateRange;

pub struct SynchronizeAsteroids<P: AsteroidProvider, R: AsteroidRepository> {
    provider: P,
    repository: R,
}

impl<P: AsteroidProvider, R: AsteroidRepository> SynchronizeAsteroids<P, R> {
    pub fn new(provider: P, repository: R) -> Self {
        Self {
            provider,
            repository,
        }
    }

    pub async fn execute(
        &self,
        range: &DateRange,
    ) -> Result<SynchronizationResult, ApplicationError> {
        let started_at = Instant::now();
        let asteroids = self.provider.fetch(range).await?;
        let fetched = asteroids.len();
        let mut persisted = 0;

        for asteroid in &asteroids {
            if self.repository.save(asteroid).await.is_ok() {
                persisted += 1;
            }
        }

        Ok(SynchronizationResult {
            start_date: range.start(),
            end_date: range.end(),
            fetched,
            persisted,
            failed: fetched - persisted,
            duration_ms: started_at.elapsed().as_millis(),
        })
    }
}
