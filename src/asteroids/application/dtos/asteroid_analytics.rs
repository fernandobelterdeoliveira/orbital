use chrono::NaiveDate;
use serde::Serialize;

#[derive(Debug, Default, Serialize)]
pub struct Distribution {
    pub count: usize,
    pub min: Option<f64>,
    pub max: Option<f64>,
    pub mean: Option<f64>,
    pub median: Option<f64>,
    pub population_variance: Option<f64>,
    pub population_std_dev: Option<f64>,
    pub p05: Option<f64>,
    pub p95: Option<f64>,
}

#[derive(Debug, Serialize)]
pub struct DiameterBin {
    pub min_m: f64,
    pub max_m_exclusive: Option<f64>,
    pub count: usize,
}

#[derive(Debug, Serialize)]
pub struct DailyApproaches {
    pub date: NaiveDate,
    pub approaches: usize,
    pub potentially_hazardous_approaches: usize,
}

#[derive(Debug, Serialize)]
pub struct AsteroidAnalytics {
    pub start_date: NaiveDate,
    pub end_date: NaiveDate,
    pub asteroid_count: usize,
    pub potentially_hazardous_asteroid_count: usize,
    pub approach_count: usize,
    pub diameter_m: Distribution,
    pub velocity_kmh: Distribution,
    pub miss_distance_km: Distribution,
    pub velocity_distance_pearson_r: Option<f64>,
    pub diameter_histogram: Vec<DiameterBin>,
    pub daily_approaches: Vec<DailyApproaches>,
}
