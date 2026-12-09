use serde::Deserialize;
use std::collections::HashMap;

#[derive(Debug, Deserialize)]
pub struct NasaResponse {
    pub near_earth_objects: HashMap<String, Vec<NasaAsteroidDto>>,
}

#[derive(Debug, Deserialize)]
pub struct NasaAsteroidDto {
    pub id: String,
    pub name: String,
    pub estimated_diameter: EstimatedDiameterDto,
    pub is_potentially_hazardous_asteroid: bool,
    pub close_approach_data: Vec<CloseApproachDto>,
}

#[derive(Debug, Deserialize)]
pub struct CloseApproachDto {
    pub close_approach_date: String,
    pub relative_velocity: RelativeVelocityDto,
    pub miss_distance: MissDistanceDto,
    pub orbiting_body: String,
}
#[derive(Debug, Deserialize)]
pub struct MissDistanceDto {
    pub kilometers: String,
}

#[derive(Debug, Deserialize)]
pub struct EstimatedDiameterDto {
    pub meters: DiameterRangeDto,
}

#[derive(Debug, Deserialize)]
pub struct DiameterRangeDto {
    pub estimated_diameter_min: f64,
    pub estimated_diameter_max: f64,
}

#[derive(Debug, Deserialize)]
pub struct RelativeVelocityDto {
    pub kilometers_per_hour: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn should_deserialize_empty_nasa_response() {
        let json = r#"
        {
            "element_count": 0,
            "near_earth_objects": {}
        }
        "#;

        let response: NasaResponse =
            serde_json::from_str(json).expect("Expected valid NASA response");

        assert!(response.near_earth_objects.is_empty());
    }
}
