use chrono::NaiveDate;
use sqlx::PgPool;

use orbital::asteroids::application::errors::ApplicationError;
use orbital::asteroids::application::ports::asteroid_repository::AsteroidRepository;
use orbital::asteroids::domain::entities::asteroid::Asteroid;
use orbital::asteroids::domain::value_objects::close_approach::CloseApproach;
use orbital::asteroids::domain::value_objects::date_range::DateRange;
use orbital::asteroids::infrastructure::repositories::postgres_asteroid_repository::PostgresAsteroidRepository;

fn asteroid_with_approaches(id: &str, dates: &[&str]) -> Asteroid {
    let mut asteroid =
        Asteroid::new(id.into(), "Integration Asteroid".into(), 340.0, true).unwrap();
    for &date in dates {
        asteroid.add_close_approach(
            CloseApproach::new(date.into(), 45_000.0, 320_000.0, "Earth".into()).unwrap(),
        );
    }
    asteroid
}

#[sqlx::test(migrations = "./migrations")]
async fn should_save_and_retrieve_asteroid(pool: PgPool) {
    let repository = PostgresAsteroidRepository::new(pool);
    let asteroid = asteroid_with_approaches("integration-001", &["2026-12-10"]);

    repository.save(&asteroid).await.unwrap();
    let found = repository.find_by_id(asteroid.id()).await.unwrap().unwrap();

    assert_eq!(found.id(), asteroid.id());
    assert_eq!(found.name(), asteroid.name());
    assert_eq!(found.diameter_m(), asteroid.diameter_m());
    assert_eq!(
        found.potentially_hazardous(),
        asteroid.potentially_hazardous()
    );
    assert_eq!(found.close_approaches(), asteroid.close_approaches());
}

#[sqlx::test(migrations = "./migrations")]
async fn should_return_none_for_unknown_id(pool: PgPool) {
    let repository = PostgresAsteroidRepository::new(pool);

    assert!(repository.find_by_id("unknown").await.unwrap().is_none());
}

#[sqlx::test(migrations = "./migrations")]
async fn should_not_duplicate_asteroid(pool: PgPool) {
    let repository = PostgresAsteroidRepository::new(pool.clone());
    let asteroid = asteroid_with_approaches("integration-001", &["2026-12-10"]);

    repository.save(&asteroid).await.unwrap();
    repository.save(&asteroid).await.unwrap();
    let found = repository.find_by_id(asteroid.id()).await.unwrap().unwrap();
    assert_eq!(found.approach_count(), 1);

    let mut updated = Asteroid::new(asteroid.id().into(), "Updated".into(), 345.0, false).unwrap();
    updated.add_close_approach(
        CloseApproach::new("2026-12-10".into(), 46_000.0, 325_000.0, "Earth".into()).unwrap(),
    );
    repository.save(&updated).await.unwrap();
    let found = repository.find_by_id(asteroid.id()).await.unwrap().unwrap();
    let total: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM asteroids")
        .fetch_one(&pool)
        .await
        .unwrap();

    assert_eq!(total, 1);
    assert_eq!(found.name(), updated.name());
    assert_eq!(found.diameter_m(), updated.diameter_m());
    assert!(!found.potentially_hazardous());
    assert_eq!(found.close_approaches(), updated.close_approaches());
}

#[sqlx::test(migrations = "./migrations")]
async fn should_find_asteroids_by_date_range(pool: PgPool) {
    let repository = PostgresAsteroidRepository::new(pool);
    let start = NaiveDate::from_ymd_opt(2026, 12, 10).unwrap();
    let end = NaiveDate::from_ymd_opt(2026, 12, 12).unwrap();
    let range = DateRange::new(start, end).unwrap();
    for (id, dates) in [
        ("inside-a", &["2026-12-12", "2026-12-13", "2026-12-10"][..]),
        ("inside-b", &["2026-12-11"][..]),
        ("outside", &["2026-12-09", "2026-12-13"][..]),
        ("no-approaches", &[][..]),
    ] {
        repository
            .save(&asteroid_with_approaches(id, dates))
            .await
            .unwrap();
    }

    let found = repository.find_by_date_range(&range).await.unwrap();
    let ids: Vec<_> = found.iter().map(Asteroid::id).collect();
    assert_eq!(ids, ["inside-a", "inside-b"]);
    let dates: Vec<_> = found[0]
        .close_approaches()
        .iter()
        .map(CloseApproach::date)
        .collect();
    assert_eq!(dates, ["2026-12-10", "2026-12-12"]);
    assert_eq!(found[1].close_approaches()[0].date(), "2026-12-11");
}

#[sqlx::test(migrations = "./migrations")]
async fn should_roll_back_when_an_approach_date_is_invalid(pool: PgPool) {
    let repository = PostgresAsteroidRepository::new(pool.clone());
    let asteroid = asteroid_with_approaches("integration-001", &["2026-12-10", "2026-99-99"]);

    assert_eq!(
        repository.save(&asteroid).await,
        Err(ApplicationError::InvalidData)
    );
    assert!(
        repository
            .find_by_id(asteroid.id())
            .await
            .unwrap()
            .is_none()
    );
    let approach_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM close_approaches")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(approach_count, 0);
}
