use chrono::NaiveDate;
use sqlx::PgPool;

use orbital::asteroids::application::dtos::synchronization_result::SynchronizationResult;
use orbital::asteroids::application::errors::ApplicationError;
use orbital::asteroids::domain::value_objects::date_range::DateRange;
use orbital::asteroids::infrastructure::database::synchronization_history::SynchronizationHistory;

#[sqlx::test(migrations = "./migrations")]
async fn records_completed_partial_and_failed_synch_attempts(pool: PgPool) {
    let date = |day| NaiveDate::from_ymd_opt(2026, 12, day).unwrap();
    let window = DateRange::new(date(1), date(7)).unwrap();
    let overlapping = DateRange::new(date(7), date(8)).unwrap();
    let unrelated = DateRange::new(date(10), date(11)).unwrap();
    let history = SynchronizationHistory::new(pool);

    let first = history.begin_nasa(&window).await.unwrap();
    let pending = history
        .latest_nasa_for(&overlapping)
        .await
        .unwrap()
        .unwrap();
    assert!(pending.finished_at.is_none());
    let partial = Ok(SynchronizationResult {
        start_date: window.start(),
        end_date: window.end(),
        fetched: 3,
        persisted: 2,
        failed: 1,
        duration_ms: 10,
    });
    history.finish(first, &partial).await.unwrap();
    let stored = history
        .latest_nasa_for(&overlapping)
        .await
        .unwrap()
        .unwrap();
    assert!(stored.finished_at.is_some());
    assert_eq!(
        (stored.fetched, stored.persisted, stored.failed),
        (Some(3), Some(2), Some(1))
    );
    assert!(history.finish(first, &partial).await.is_err());

    let second = history.begin_nasa(&window).await.unwrap();
    history
        .finish(second, &Err(ApplicationError::ProviderUnavailable))
        .await
        .unwrap();
    let failed = history
        .latest_nasa_for(&overlapping)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(failed.error_code.as_deref(), Some("ProviderUnavailable"));
    assert_eq!(failed.fetched, None);
    assert!(history.latest_nasa_for(&unrelated).await.unwrap().is_none());
}
