use crate::asteroids::domain::value_objects::date_range::DateRange;

#[derive(Debug, Clone, Default)]
pub enum SortBy {
    #[default]
    Name,
    Diameter,
    Distance,
}

#[derive(Debug)]
pub struct AsteroidFilter {
    pub date_range: DateRange,
    pub hazardous: Option<bool>,
    pub min_diameter: Option<f64>,
    pub max_diameter: Option<f64>,
    pub max_distance_km: Option<f64>,
    pub sort: SortBy,
    pub page: usize,
    pub limit: usize,
}
