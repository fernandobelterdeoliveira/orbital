use orbital::asteroids::infrastructure::providers::in_memory_asteroid_provider::InMemoryAsteroidProvider;
use orbital::asteroids::presentation::http::router::router;

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let app = router(InMemoryAsteroidProvider);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3070").await?;

    axum::serve(listener, app).await
}
