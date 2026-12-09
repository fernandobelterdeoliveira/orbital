use std::sync::Arc;

use axum::{Json, extract::State};

use crate::asteroids::application::ports::asteroid_provider::AsteroidProvider;

use super::super::dtos::asteroid_response::AsteroidResponse;
use super::super::errors::HttpError;
use super::super::state::AppState;

pub(in crate::asteroids::presentation::http) async fn list<P: AsteroidProvider>(
    State(state): State<Arc<AppState<P>>>,
) -> Result<Json<Vec<AsteroidResponse>>, HttpError> {
    let asteroids = state.list_asteroids.execute().await?;

    Ok(Json(asteroids.iter().map(AsteroidResponse::from).collect()))
}

pub(in crate::asteroids::presentation::http) async fn list_hazardous<P: AsteroidProvider>(
    State(state): State<Arc<AppState<P>>>,
) -> Result<Json<Vec<AsteroidResponse>>, HttpError> {
    let asteroids = state.list_hazardous_asteroids.execute().await?;

    Ok(Json(asteroids.iter().map(AsteroidResponse::from).collect()))
}
