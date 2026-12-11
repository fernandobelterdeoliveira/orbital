use chrono::{DateTime, NaiveDate, Utc};
use sqlx::PgPool;

use crate::asteroids::application::dtos::synchronization_result::SynchronizationResult;
use crate::asteroids::application::errors::ApplicationError;
use crate::asteroids::domain::value_objects::date_range::DateRange;

const NASA_NEOWS: &str = "NASA NeoWs";

#[derive(Clone)]
pub struct SynchronizationHistory {
    pool: PgPool,
}

#[derive(Debug, sqlx::FromRow)]
pub struct SynchronizationRun {
    pub start_date: NaiveDate,
    pub end_date: NaiveDate,
    pub started_at: DateTime<Utc>,
    pub finished_at: Option<DateTime<Utc>>,
    pub fetched: Option<i64>,
    pub persisted: Option<i64>,
    pub failed: Option<i64>,
    pub error_code: Option<String>,
}

impl SynchronizationHistory {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn begin_nasa(&self, range: &DateRange) -> Result<i64, sqlx::Error> {
        sqlx::query_scalar(
            "INSERT INTO synchronization_runs (source, start_date, end_date)
             VALUES ($1, $2, $3) RETURNING id",
        )
        .bind(NASA_NEOWS)
        .bind(range.start())
        .bind(range.end())
        .fetch_one(&self.pool)
        .await
    }

    pub async fn finish(
        &self,
        id: i64,
        result: &Result<SynchronizationResult, ApplicationError>,
    ) -> Result<(), sqlx::Error> {
        let count =
            |value| i64::try_from(value).map_err(|error| sqlx::Error::Encode(Box::new(error)));
        let (fetched, persisted, failed, error_code) = match result {
            Ok(result) => (
                Some(count(result.fetched)?),
                Some(count(result.persisted)?),
                Some(count(result.failed)?),
                None,
            ),
            Err(error) => (None, None, None, Some(format!("{error:?}"))),
        };
        sqlx::query_scalar::<_, i64>(
            "UPDATE synchronization_runs
             SET finished_at = clock_timestamp(), fetched = $2, persisted = $3, failed = $4, error_code = $5
             WHERE id = $1 AND finished_at IS NULL
             RETURNING id",
        ).bind(id).bind(fetched).bind(persisted).bind(failed).bind(error_code)
            .fetch_one(&self.pool).await.map(|_| ())
    }

    pub async fn latest_nasa_for(
        &self,
        range: &DateRange,
    ) -> Result<Option<SynchronizationRun>, sqlx::Error> {
        sqlx::query_as::<_, SynchronizationRun>(
            "SELECT start_date, end_date, started_at, finished_at, fetched, persisted, failed, error_code
             FROM synchronization_runs
             WHERE source = $1 AND start_date <= $3 AND end_date >= $2
             ORDER BY started_at DESC, id DESC
             LIMIT 1",
        ).bind(NASA_NEOWS).bind(range.start()).bind(range.end())
            .fetch_optional(&self.pool).await
    }
}
