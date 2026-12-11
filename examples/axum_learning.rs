use std::sync::Arc;

use orbital::asteroids::application::use_cases::analyze_asteroids::AnalyzeAsteroids;
use orbital::asteroids::application::use_cases::list_asteroids::ListAsteroids;
use orbital::asteroids::application::use_cases::list_hazardous_asteroids::ListHazardousAsteroids;
use orbital::asteroids::application::use_cases::search_asteroids::SearchAsteroids;
use orbital::asteroids::infrastructure::providers::in_memory_asteroid_provider::InMemoryAsteroidProvider;
use orbital::asteroids::presentation::http::{router::create_router, state::AppState};

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let state = Arc::new(AppState {
        analyze_asteroids: AnalyzeAsteroids::new(InMemoryAsteroidProvider),
        list_asteroids: ListAsteroids::new(InMemoryAsteroidProvider),
        list_hazardous_asteroids: ListHazardousAsteroids::new(InMemoryAsteroidProvider),
        search_asteroids: SearchAsteroids::new(InMemoryAsteroidProvider),
    });
    let app = create_router(state);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3070").await?;

    axum::serve(listener, app).await
}
