use std::sync::Arc;

use axum::{Router, routing::get};

use crate::asteroids::application::ports::asteroid_provider::AsteroidProvider;

use super::handlers::{asteroid_handler, health_handler};
use super::state::AppState;

pub fn router<P: AsteroidProvider + 'static>(provider: P) -> Router {
    Router::new()
        .route("/health", get(health_handler::health))
        .route("/asteroids", get(asteroid_handler::list::<P>))
        .route(
            "/asteroids/hazardous",
            get(asteroid_handler::list_hazardous::<P>),
        )
        .with_state(Arc::new(AppState::new(provider)))
}
