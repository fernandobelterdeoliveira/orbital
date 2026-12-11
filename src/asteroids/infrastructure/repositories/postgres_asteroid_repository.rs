use std::collections::HashMap;

use async_trait::async_trait;
use chrono::NaiveDate;
use sqlx::{PgPool, Postgres, Transaction};

use crate::asteroids::application::errors::ApplicationError;
use crate::asteroids::application::ports::asteroid_repository::AsteroidRepository;
use crate::asteroids::domain::entities::asteroid::Asteroid;
use crate::asteroids::domain::value_objects::close_approach::CloseApproach;
use crate::asteroids::domain::value_objects::date_range::DateRange;
use crate::asteroids::infrastructure::persistence::asteroid_row::AsteroidRow;
use crate::asteroids::infrastructure::persistence::close_approach_row::CloseApproachRow;

#[derive(Clone)]
pub struct PostgresAsteroidRepository {
    pool: PgPool,
}

impl PostgresAsteroidRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn latest_approach_date(&self) -> Result<Option<NaiveDate>, ApplicationError> {
        sqlx::query_scalar(
            "SELECT approach_date FROM close_approaches ORDER BY approach_date DESC LIMIT 1",
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(|_| ApplicationError::PersistenceError)
    }

    async fn begin_read(&self) -> Result<Transaction<'static, Postgres>, ApplicationError> {
        self.pool
            .begin_with("BEGIN ISOLATION LEVEL REPEATABLE READ READ ONLY")
            .await
            .map_err(|_| ApplicationError::PersistenceError)
    }

    fn to_domain(
        row: AsteroidRow,
        approaches: Vec<CloseApproachRow>,
    ) -> Result<Asteroid, ApplicationError> {
        let mut asteroid =
            Asteroid::new(row.id, row.name, row.diameter_m, row.potentially_hazardous)
                .map_err(|_| ApplicationError::InvalidData)?;

        for row in approaches {
            let approach = CloseApproach::new(
                row.approach_date.to_string(),
                row.velocity_kmh,
                row.miss_distance_km,
                row.orbiting_body,
            )
            .map_err(|_| ApplicationError::InvalidData)?;
            asteroid.add_close_approach(approach);
        }

        Ok(asteroid)
    }
}

#[async_trait]
impl AsteroidRepository for PostgresAsteroidRepository {
    async fn save(&self, asteroid: &Asteroid) -> Result<(), ApplicationError> {
        let mut transaction = self
            .pool
            .begin()
            .await
            .map_err(|_| ApplicationError::PersistenceError)?;

        sqlx::query(
            "INSERT INTO asteroids (id, name, diameter_m, potentially_hazardous)
             VALUES ($1, $2, $3, $4)
             ON CONFLICT (id) DO UPDATE SET
                 name = EXCLUDED.name,
                 diameter_m = EXCLUDED.diameter_m,
                 potentially_hazardous = EXCLUDED.potentially_hazardous,
                 updated_at = NOW()",
        )
        .bind(asteroid.id())
        .bind(asteroid.name())
        .bind(asteroid.diameter_m())
        .bind(asteroid.potentially_hazardous())
        .execute(&mut *transaction)
        .await
        .map_err(|_| ApplicationError::PersistenceError)?;

        for approach in asteroid.close_approaches() {
            let date = NaiveDate::parse_from_str(approach.date(), "%Y-%m-%d")
                .map_err(|_| ApplicationError::InvalidData)?;

            sqlx::query(
                "INSERT INTO close_approaches (
                     asteroid_id, approach_date, velocity_kmh, miss_distance_km, orbiting_body
                 )
                 VALUES ($1, $2, $3, $4, $5)
                 ON CONFLICT (asteroid_id, approach_date, orbiting_body) DO UPDATE SET
                     velocity_kmh = EXCLUDED.velocity_kmh,
                     miss_distance_km = EXCLUDED.miss_distance_km",
            )
            .bind(asteroid.id())
            .bind(date)
            .bind(approach.velocity_kmh())
            .bind(approach.miss_distance_km())
            .bind(approach.orbiting_body())
            .execute(&mut *transaction)
            .await
            .map_err(|_| ApplicationError::PersistenceError)?;
        }

        transaction
            .commit()
            .await
            .map_err(|_| ApplicationError::PersistenceError)
    }

    async fn find_by_id(&self, id: &str) -> Result<Option<Asteroid>, ApplicationError> {
        let mut transaction = self.begin_read().await?;
        let row = sqlx::query_as::<_, AsteroidRow>(
            "SELECT id, name, diameter_m, potentially_hazardous
             FROM asteroids
             WHERE id = $1",
        )
        .bind(id)
        .fetch_optional(&mut *transaction)
        .await
        .map_err(|_| ApplicationError::PersistenceError)?;

        let Some(row) = row else {
            transaction
                .commit()
                .await
                .map_err(|_| ApplicationError::PersistenceError)?;
            return Ok(None);
        };

        let approaches = sqlx::query_as::<_, CloseApproachRow>(
            "SELECT asteroid_id, approach_date, velocity_kmh, miss_distance_km, orbiting_body
             FROM close_approaches
             WHERE asteroid_id = $1
             ORDER BY approach_date, id",
        )
        .bind(id)
        .fetch_all(&mut *transaction)
        .await
        .map_err(|_| ApplicationError::PersistenceError)?;

        transaction
            .commit()
            .await
            .map_err(|_| ApplicationError::PersistenceError)?;
        Self::to_domain(row, approaches).map(Some)
    }

    async fn find_by_date_range(
        &self,
        range: &DateRange,
    ) -> Result<Vec<Asteroid>, ApplicationError> {
        let mut transaction = self.begin_read().await?;
        let asteroids = sqlx::query_as::<_, AsteroidRow>(
            "SELECT a.id, a.name, a.diameter_m, a.potentially_hazardous
             FROM asteroids a
             WHERE EXISTS (
                 SELECT 1
                 FROM close_approaches ca
                 WHERE ca.asteroid_id = a.id AND ca.approach_date BETWEEN $1 AND $2
             )
             ORDER BY a.id",
        )
        .bind(range.start())
        .bind(range.end())
        .fetch_all(&mut *transaction)
        .await
        .map_err(|_| ApplicationError::PersistenceError)?;

        let approaches = sqlx::query_as::<_, CloseApproachRow>(
            "SELECT asteroid_id, approach_date, velocity_kmh, miss_distance_km, orbiting_body
             FROM close_approaches
             WHERE approach_date BETWEEN $1 AND $2
             ORDER BY approach_date, id",
        )
        .bind(range.start())
        .bind(range.end())
        .fetch_all(&mut *transaction)
        .await
        .map_err(|_| ApplicationError::PersistenceError)?;

        transaction
            .commit()
            .await
            .map_err(|_| ApplicationError::PersistenceError)?;

        let mut grouped = HashMap::<_, Vec<_>>::new();
        for approach in approaches {
            grouped
                .entry(approach.asteroid_id.clone())
                .or_default()
                .push(approach);
        }

        asteroids
            .into_iter()
            .map(|row| {
                let approaches = grouped.remove(&row.id).unwrap_or_default();
                Self::to_domain(row, approaches)
            })
            .collect()
    }
}
