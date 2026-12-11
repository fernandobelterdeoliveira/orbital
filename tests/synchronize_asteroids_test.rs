use async_trait::async_trait;
use chrono::NaiveDate;
use sqlx::PgPool;

use orbital::asteroids::application::errors::ApplicationError;
use orbital::asteroids::application::ports::asteroid_provider::AsteroidProvider;
use orbital::asteroids::application::use_cases::synchronize_asteroids::SynchronizeAsteroids;
use orbital::asteroids::domain::entities::asteroid::Asteroid;
use orbital::asteroids::domain::value_objects::{
    close_approach::CloseApproach, date_range::DateRange,
};
use orbital::asteroids::infrastructure::providers::stored_asteroid_provider::StoredAsteroidProvider;
use orbital::asteroids::infrastructure::repositories::postgres_asteroid_repository::PostgresAsteroidRepository;

struct SampleProvider;

#[async_trait]
impl AsteroidProvider for SampleProvider {
    async fn fetch(&self, range: &DateRange) -> Result<Vec<Asteroid>, ApplicationError> {
        Ok([
            ("first", range.start().to_string()),
            ("invalid", "2026-99-99".into()),
            ("last", range.end().to_string()),
        ]
        .into_iter()
        .map(|(id, date)| {
            let mut asteroid = Asteroid::new(id.into(), id.into(), 340.0, true).unwrap();
            asteroid.add_close_approach(
                CloseApproach::new(date, 45_000.0, 320_000.0, "Earth".into()).unwrap(),
            );
            asteroid
        })
        .collect())
    }
}

#[sqlx::test(migrations = "./migrations")]
async fn persists_valid_records_after_a_failed_write(pool: PgPool) {
    let start = NaiveDate::from_ymd_opt(2026, 12, 1).unwrap();
    let end = NaiveDate::from_ymd_opt(2026, 12, 7).unwrap();
    let range = DateRange::new(start, end).unwrap();
    let repository = PostgresAsteroidRepository::new(pool);
    let synchronize = SynchronizeAsteroids::new(SampleProvider, repository.clone());

    let result = synchronize.execute(&range).await.unwrap();
    assert_eq!((result.start_date, result.end_date), (start, end));
    assert_eq!((result.fetched, result.persisted, result.failed), (3, 2, 1));

    let stored = StoredAsteroidProvider::new(repository)
        .fetch(&range)
        .await
        .unwrap();
    let ids: Vec<_> = stored.iter().map(Asteroid::id).collect();
    assert_eq!(ids, ["first", "last"]);
}
