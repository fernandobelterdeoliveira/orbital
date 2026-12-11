use chrono::NaiveDate;

#[derive(Debug, sqlx::FromRow)]
pub struct CloseApproachRow {
    pub asteroid_id: String,
    pub approach_date: NaiveDate,
    pub velocity_kmh: f64,
    pub miss_distance_km: f64,
    pub orbiting_body: String,
}
