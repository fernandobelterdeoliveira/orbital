use axum::{Router, routing::get};

use crate::asteroids::application::ports::asteroid_provider::AsteroidProvider;
use crate::asteroids::presentation::http::handlers::asteroid_handler;
use crate::asteroids::presentation::http::handlers::health_handler;
use crate::asteroids::presentation::http::state::SharedState;

pub fn create_router<P: AsteroidProvider + 'static>(state: SharedState<P>) -> Router {
    Router::new()
        .route("/health", get(health_handler::health))
        .route(
            "/api/v1/asteroids/analytics",
            get(asteroid_handler::analyze_asteroids::<P>),
        )
        .route(
            "/api/v1/asteroids",
            get(asteroid_handler::list_asteroids::<P>),
        )
        .route(
            "/api/v1/asteroids/hazardous",
            get(asteroid_handler::list_hazardous_asteroids::<P>),
        )
        .route(
            "/api/v1/asteroids/search",
            get(asteroid_handler::search_asteroids::<P>),
        )
        .with_state(state)
}
