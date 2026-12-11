use std::{sync::Arc, time::Duration};

use serde_json::Value;
use sqlx::PgPool;
use tokio::net::TcpListener;

use orbital::asteroids::application::ports::asteroid_repository::AsteroidRepository;
use orbital::asteroids::application::use_cases::{
    analyze_asteroids::AnalyzeAsteroids, list_asteroids::ListAsteroids,
    list_hazardous_asteroids::ListHazardousAsteroids, search_asteroids::SearchAsteroids,
};
use orbital::asteroids::domain::{
    entities::asteroid::Asteroid, value_objects::close_approach::CloseApproach,
};
use orbital::asteroids::infrastructure::{
    providers::stored_asteroid_provider::StoredAsteroidProvider,
    repositories::postgres_asteroid_repository::PostgresAsteroidRepository,
};
use orbital::asteroids::presentation::http::{router::create_router, state::AppState};

#[sqlx::test(migrations = "./migrations")]
async fn reports_statistics_for_stored_approaches_inside_the_inclusive_range(pool: PgPool) {
    let repository = PostgresAsteroidRepository::new(pool);
    let mut first = Asteroid::new("analytics-a".into(), "A".into(), 50.0, true).unwrap();
    let mut second = Asteroid::new("analytics-b".into(), "B".into(), 150.0, false).unwrap();
    for (asteroid, approaches) in [
        (
            &mut first,
            [("2026-12-01", 10.0, 100.0), ("2026-12-02", 20.0, 200.0)],
        ),
        (
            &mut second,
            [("2026-12-02", 30.0, 300.0), ("2026-12-03", 80.0, 500.0)],
        ),
    ] {
        for (date, speed, distance) in approaches {
            asteroid.add_close_approach(
                CloseApproach::new(date.into(), speed, distance, "Earth".into()).unwrap(),
            );
        }
    }
    repository.save(&first).await.unwrap();
    repository.save(&second).await.unwrap();

    let provider = StoredAsteroidProvider::new(repository);
    let router = create_router(Arc::new(AppState {
        analyze_asteroids: AnalyzeAsteroids::new(provider.clone()),
        list_asteroids: ListAsteroids::new(provider.clone()),
        search_asteroids: SearchAsteroids::new(provider.clone()),
        list_hazardous_asteroids: ListHazardousAsteroids::new(provider),
    }));
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let server = tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });
    let client = reqwest::Client::builder()
        .no_proxy()
        .timeout(Duration::from_secs(3))
        .build()
        .unwrap();
    let url = format!("http://{address}/api/v1/asteroids/analytics");

    let report = client
        .get(&url)
        .query(&[("start_date", "2026-12-01"), ("end_date", "2026-12-02")])
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json::<Value>()
        .await
        .unwrap();
    assert_eq!(report["asteroid_count"], 2);
    assert_eq!(report["approach_count"], 3);
    assert_eq!(report["diameter_m"]["mean"].as_f64(), Some(100.0));
    assert_eq!(
        report["diameter_m"]["population_variance"].as_f64(),
        Some(2500.0)
    );
    assert_eq!(report["velocity_kmh"]["max"].as_f64(), Some(30.0));
    assert!((report["velocity_distance_pearson_r"].as_f64().unwrap() - 1.0).abs() < 1e-12);
    assert_eq!(
        report["daily_approaches"][1]["potentially_hazardous_approaches"],
        1
    );

    let invalid = client
        .get(&url)
        .query(&[("start_date", "2026-99-99")])
        .send()
        .await
        .unwrap();
    assert_eq!(invalid.status(), reqwest::StatusCode::BAD_REQUEST);
    server.abort();
    let _ = server.await;
}
