use std::collections::{HashMap, HashSet};
use std::time::{Duration, Instant};

use chrono::{DateTime, Days, NaiveDate, Utc};
use sqlx::PgPool;

use crate::asteroids::application::errors::ApplicationError;
use crate::asteroids::application::ports::asteroid_repository::AsteroidRepository;
use crate::asteroids::domain::value_objects::date_range::DateRange;
use crate::asteroids::infrastructure::database::synchronization_history::{
    SynchronizationHistory, SynchronizationRun,
};
use crate::asteroids::infrastructure::repositories::postgres_asteroid_repository::PostgresAsteroidRepository;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WindowRequest {
    Recent,
    Fixed(DateRange),
}

pub struct DatabaseFeed {
    repository: PostgresAsteroidRepository,
    history: SynchronizationHistory,
}

impl DatabaseFeed {
    pub fn new(pool: PgPool) -> Self {
        Self {
            repository: PostgresAsteroidRepository::new(pool.clone()),
            history: SynchronizationHistory::new(pool),
        }
    }

    pub async fn resolve(&self, request: WindowRequest) -> Result<DateRange, ApplicationError> {
        if let WindowRequest::Fixed(range) = request {
            return Ok(range);
        }
        let end = self
            .repository
            .latest_approach_date()
            .await?
            .unwrap_or_else(|| Utc::now().date_naive());
        DateRange::new(
            end.checked_sub_days(Days::new(6)).unwrap_or(NaiveDate::MIN),
            end,
        )
        .map_err(|_| ApplicationError::InvalidData)
    }

    pub async fn load(
        &self,
        request: WindowRequest,
    ) -> Result<(DateRange, Snapshot), ApplicationError> {
        let range = self.resolve(request).await?;
        let snapshot = Snapshot::load(&self.repository, &self.history, range).await?;
        Ok((range, snapshot))
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ApproachKey {
    pub asteroid_id: String,
    pub date: NaiveDate,
    pub body: String,
}

#[derive(Debug, Clone)]
pub struct ApproachRow {
    pub key: ApproachKey,
    pub name: String,
    pub distance_km: f64,
    pub velocity_kmh: f64,
    pub hazardous: bool,
}

#[derive(Debug)]
pub struct Snapshot {
    pub read_at: DateTime<Utc>,
    pub latency: Duration,
    pub asteroid_count: usize,
    pub hazardous_count: usize,
    pub rows: Vec<ApproachRow>,
    pub daily_counts: Vec<u64>,
    pub daily_hazardous_counts: Vec<u64>,
    pub synchronization: Result<Option<SynchronizationRun>, ApplicationError>,
}

impl Snapshot {
    pub async fn load(
        repository: &impl AsteroidRepository,
        history: &SynchronizationHistory,
        range: DateRange,
    ) -> Result<Self, ApplicationError> {
        let started = Instant::now();
        let (asteroids, synchronization) = tokio::join!(
            repository.find_by_date_range(&range),
            history.latest_nasa_for(&range)
        );
        let asteroids = asteroids?;
        let mut rows = Vec::new();
        let mut asteroid_ids = HashSet::new();
        let mut hazardous_ids = HashSet::new();
        let mut days = HashMap::new();

        for asteroid in &asteroids {
            for event in asteroid.close_approaches() {
                let date = event
                    .date()
                    .parse::<NaiveDate>()
                    .map_err(|_| ApplicationError::InvalidData)?;
                if !range.contains(date) {
                    continue;
                }
                asteroid_ids.insert(asteroid.id());
                if asteroid.potentially_hazardous() {
                    hazardous_ids.insert(asteroid.id());
                }
                let counts = days.entry(date).or_insert((0, 0));
                counts.0 += 1;
                counts.1 += u64::from(asteroid.potentially_hazardous());
                rows.push(ApproachRow {
                    key: ApproachKey {
                        asteroid_id: asteroid.id().to_owned(),
                        date,
                        body: event.orbiting_body().to_owned(),
                    },
                    name: asteroid.name().to_owned(),
                    distance_km: event.miss_distance_km(),
                    velocity_kmh: event.velocity_kmh(),
                    hazardous: asteroid.potentially_hazardous(),
                });
            }
        }
        let first_day = range
            .end()
            .checked_sub_days(chrono::Days::new(59))
            .map_or(range.start(), |date| date.max(range.start()));
        let (daily_counts, daily_hazardous_counts) = first_day
            .iter_days()
            .take_while(|date| *date <= range.end())
            .map(|date| days.get(&date).copied().unwrap_or_default())
            .unzip();

        Ok(Self {
            read_at: Utc::now(),
            latency: started.elapsed(),
            asteroid_count: asteroid_ids.len(),
            hazardous_count: hazardous_ids.len(),
            rows,
            daily_counts,
            daily_hazardous_counts,
            synchronization: synchronization.map_err(|_| ApplicationError::PersistenceError),
        })
    }
}
