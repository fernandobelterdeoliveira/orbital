use crate::asteroids::application::errors::ApplicationError;
use crate::asteroids::domain::entities::asteroid::Asteroid;
use crate::asteroids::domain::value_objects::close_approach::CloseApproach;
use crate::asteroids::infrastructure::dtos::nasa_response::NasaAsteroidDto;

pub struct NasaAsteroidMapper;

impl NasaAsteroidMapper {
    pub fn to_domain(dto: NasaAsteroidDto) -> Result<Asteroid, ApplicationError> {
        let meters = dto.estimated_diameter.meters;

        let average_diameter =
            (meters.estimated_diameter_min + meters.estimated_diameter_max) / 2.0;

        let mut asteroid = Asteroid::new(
            dto.id,
            dto.name,
            average_diameter,
            dto.is_potentially_hazardous_asteroid,
        )
        .map_err(|_| ApplicationError::InvalidData)?;

        for data in dto.close_approach_data {
            let velocity = data
                .relative_velocity
                .kilometers_per_hour
                .parse::<f64>()
                .map_err(|_| ApplicationError::InvalidData)?;

            let distance = data
                .miss_distance
                .kilometers
                .parse::<f64>()
                .map_err(|_| ApplicationError::InvalidData)?;

            let approach = CloseApproach::new(
                data.close_approach_date,
                velocity,
                distance,
                data.orbiting_body,
            )
            .map_err(|_| ApplicationError::InvalidData)?;

            asteroid.add_close_approach(approach);
        }

        Ok(asteroid)
    }
}
