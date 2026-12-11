use axum::{
    Json,
    extract::{Query, State},
};

use crate::asteroids::application::dtos::asteroid_analytics::AsteroidAnalytics;
use crate::asteroids::application::dtos::asteroid_filter::AsteroidFilter;
use crate::asteroids::application::ports::asteroid_provider::AsteroidProvider;
use crate::asteroids::presentation::http::dtos::asteroid_query::{
    AsteroidQuery, DateQuery, resolve_date_range,
};
use crate::asteroids::presentation::http::dtos::asteroid_response::{
    AsteroidResponse, PaginatedAsteroidResponse,
};
use crate::asteroids::presentation::http::errors::ApiError;
use crate::asteroids::presentation::http::state::SharedState;

pub async fn analyze_asteroids<P: AsteroidProvider + 'static>(
    State(state): State<SharedState<P>>,
    Query(query): Query<DateQuery>,
) -> Result<Json<AsteroidAnalytics>, ApiError> {
    let range = resolve_date_range(query.start_date, query.end_date)?;
    Ok(Json(state.analyze_asteroids.execute(&range).await?))
}

pub async fn list_asteroids<P: AsteroidProvider + 'static>(
    State(state): State<SharedState<P>>,
    Query(query): Query<DateQuery>,
) -> Result<Json<Vec<AsteroidResponse>>, ApiError> {
    let range = resolve_date_range(query.start_date, query.end_date)?;
    let asteroids = state.list_asteroids.execute(&range).await?;

    let response = asteroids.iter().map(AsteroidResponse::from).collect();
    Ok(Json(response))
}

pub async fn list_hazardous_asteroids<P: AsteroidProvider + 'static>(
    State(state): State<SharedState<P>>,
    Query(query): Query<DateQuery>,
) -> Result<Json<Vec<AsteroidResponse>>, ApiError> {
    let range = resolve_date_range(query.start_date, query.end_date)?;
    let asteroids = state.list_hazardous_asteroids.execute(&range).await?;

    let response = asteroids.iter().map(AsteroidResponse::from).collect();
    Ok(Json(response))
}

pub async fn search_asteroids<P: AsteroidProvider + 'static>(
    State(state): State<SharedState<P>>,
    Query(query): Query<AsteroidQuery>,
) -> Result<Json<PaginatedAsteroidResponse>, ApiError> {
    let filter = AsteroidFilter::try_from(query)?;
    let result = state.search_asteroids.execute(filter).await?;

    Ok(Json(PaginatedAsteroidResponse {
        items: result.items.iter().map(AsteroidResponse::from).collect(),
        total: result.total,
        page: result.page,
        limit: result.limit,
        total_pages: result.total.div_ceil(result.limit),
    }))
}
