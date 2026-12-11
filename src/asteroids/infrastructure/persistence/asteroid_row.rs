#[derive(Debug, sqlx::FromRow)]
pub struct AsteroidRow {
    pub id: String,
    pub name: String,
    pub diameter_m: f64,
    pub potentially_hazardous: bool,
}
