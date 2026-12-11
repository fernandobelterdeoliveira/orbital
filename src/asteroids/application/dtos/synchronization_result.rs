use chrono::NaiveDate;

#[derive(Debug)]
pub struct SynchronizationResult {
    pub start_date: NaiveDate,
    pub end_date: NaiveDate,
    pub fetched: usize,
    pub persisted: usize,
    pub failed: usize,
    pub duration_ms: u128,
}
