use std::time::Duration;

use async_trait::async_trait;
use reqwest::Client;

use crate::asteroids::application::errors::ApplicationError;
use crate::asteroids::application::ports::asteroid_provider::AsteroidProvider;
use crate::asteroids::domain::entities::asteroid::Asteroid;
use crate::asteroids::infrastructure::dtos::nasa_response::NasaResponse;
use crate::asteroids::infrastructure::mappers::nasa_asteroid_mapper::NasaAsteroidMapper;

pub struct NasaAsteroidProvider {
    client: Client,
    api_key: String,
    start_date: String,
    end_date: String,
}

impl NasaAsteroidProvider {
    pub fn new(
        api_key: String,
        start_date: String,
        end_date: String,
    ) -> Result<Self, ApplicationError> {
        let client = Client::builder()
            .timeout(Duration::from_secs(30))
            .build()
            .map_err(|_| ApplicationError::ProviderUnavailable)?;

        Ok(Self {
            client,
            api_key,
            start_date,
            end_date,
        })
    }
}

#[async_trait]
impl AsteroidProvider for NasaAsteroidProvider {
    async fn fetch_all(&self) -> Result<Vec<Asteroid>, ApplicationError> {
        let response = self
            .client
            .get("https://api.nasa.gov/neo/rest/v1/feed")
            .query(&[
                ("api_key", self.api_key.as_str()),
                ("start_date", self.start_date.as_str()),
                ("end_date", self.end_date.as_str()),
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
