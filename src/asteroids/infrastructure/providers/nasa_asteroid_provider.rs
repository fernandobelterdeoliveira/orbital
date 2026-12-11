use std::time::Duration;

use async_trait::async_trait;
use reqwest::Client;

use crate::asteroids::application::errors::ApplicationError;
use crate::asteroids::application::ports::asteroid_provider::AsteroidProvider;
use crate::asteroids::domain::entities::asteroid::Asteroid;
use crate::asteroids::domain::value_objects::date_range::DateRange;
use crate::asteroids::infrastructure::dtos::nasa_response::NasaResponse;
use crate::asteroids::infrastructure::mappers::nasa_asteroid_mapper::NasaAsteroidMapper;

#[derive(Clone)]
pub struct NasaAsteroidProvider {
    client: Client,
    api_key: String,
}

impl NasaAsteroidProvider {
    pub const MAX_INCLUSIVE_DAYS: u32 = 7;

    pub fn new(api_key: String) -> Result<Self, ApplicationError> {
        let client = Client::builder()
            .timeout(Duration::from_secs(30))
            .build()
            .map_err(|_| ApplicationError::ProviderUnavailable)?;

        Ok(Self { client, api_key })
    }
}

#[async_trait]
impl AsteroidProvider for NasaAsteroidProvider {
    async fn fetch(&self, range: &DateRange) -> Result<Vec<Asteroid>, ApplicationError> {
        if range.inclusive_days() > i64::from(Self::MAX_INCLUSIVE_DAYS) {
            return Err(ApplicationError::InvalidFilter);
        }

        let start_date = range.start().to_string();
        let end_date = range.end().to_string();
        let response = self
            .client
            .get("https://api.nasa.gov/neo/rest/v1/feed")
            .query(&[
                ("api_key", self.api_key.as_str()),
                ("start_date", start_date.as_str()),
                ("end_date", end_date.as_str()),
            ])
            .send()
            .await
            .map_err(|_| ApplicationError::ProviderUnavailable)?
            .error_for_status()
            .map_err(|_| ApplicationError::ProviderUnavailable)?
            .json::<NasaResponse>()
            .await
            .map_err(|_| ApplicationError::InvalidData)?;

        response
            .near_earth_objects
            .into_values()
            .flatten()
            .map(NasaAsteroidMapper::to_domain)
            .collect()
    }
}
