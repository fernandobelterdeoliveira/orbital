use serde::Serialize;

use crate::asteroids::domain::entities::asteroid::Asteroid;

#[derive(Debug, Serialize)]
pub struct AsteroidResponse {
    pub id: String,
    pub name: String,
    pub diameter_m: f64,
    pub diameter_km: f64,
    pub potentially_hazardous: bool,
    pub approach_count: usize,
    pub closest_distance_km: Option<f64>,
}

impl From<&Asteroid> for AsteroidResponse {
    fn from(asteroid: &Asteroid) -> Self {
        Self {
            id: asteroid.id().to_string(),
            name: asteroid.name().to_string(),
            diameter_m: asteroid.diameter_m(),
            diameter_km: asteroid.diameter_km(),
            potentially_hazardous: asteroid.potentially_hazardous(),
            approach_count: asteroid.approach_count(),
            closest_distance_km: asteroid
                .closest_approach()
                .map(|approach| approach.miss_distance_km()),
        }
    }
}

#[derive(Debug, Serialize)]
pub struct PaginatedAsteroidResponse {
    pub items: Vec<AsteroidResponse>,
    pub total: usize,
    pub page: usize,
    pub limit: usize,
    pub total_pages: usize,
}
