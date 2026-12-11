use std::{env, net::SocketAddr, sync::Arc};

use orbital::asteroids::application::use_cases::analyze_asteroids::AnalyzeAsteroids;
use orbital::asteroids::application::use_cases::list_asteroids::ListAsteroids;
use orbital::asteroids::application::use_cases::list_hazardous_asteroids::ListHazardousAsteroids;
use orbital::asteroids::application::use_cases::search_asteroids::SearchAsteroids;

use orbital::asteroids::infrastructure::database::{
    connection::create_pool, migration::run_migrations,
};
use orbital::asteroids::infrastructure::providers::stored_asteroid_provider::StoredAsteroidProvider;
use orbital::asteroids::infrastructure::repositories::postgres_asteroid_repository::PostgresAsteroidRepository;

use orbital::asteroids::presentation::http::{router::create_router, state::AppState};

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();

    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL is required");

    let pool = create_pool(&database_url)
        .await
        .expect("Database connection failed");
    run_migrations(&pool)
        .await
        .expect("Database migrations failed");
    println!("PostgreSQL initialized");

    let provider = StoredAsteroidProvider::new(PostgresAsteroidRepository::new(pool));

    let state = Arc::new(AppState {
        analyze_asteroids: AnalyzeAsteroids::new(provider.clone()),
        search_asteroids: SearchAsteroids::new(provider.clone()),
        list_asteroids: ListAsteroids::new(provider.clone()),

        list_hazardous_asteroids: ListHazardousAsteroids::new(provider),
    });

    let app = create_router(state);

    let port = env::var("ORBITAL_PORT")
        .unwrap_or_else(|_| "3080".to_owned())
        .parse::<u16>()
        .expect("ORBITAL_PORT must be a valid TCP port");
    let address = SocketAddr::from(([127, 0, 0, 1], port));
    let listener = tokio::net::TcpListener::bind(address)
        .await
        .unwrap_or_else(|error| panic!("Failed to bind Orbital API at {address}: {error}"));

    let address = listener
        .local_addr()
        .expect("Failed to read server address");
    println!("Orbital API running at http://{address}");

    axum::serve(listener, app).await.expect("Server failed");
}
