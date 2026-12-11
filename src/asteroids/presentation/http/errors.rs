use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::Serialize;

use crate::asteroids::application::errors::ApplicationError;

pub struct ApiError(pub ApplicationError);

#[derive(Serialize)]
struct ErrorResponse {
    error: String,
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, message) = match self.0 {
            ApplicationError::ProviderUnavailable => (
                StatusCode::SERVICE_UNAVAILABLE,
                "Data provider is unavaible",
            ),

            ApplicationError::InvalidData => (
                StatusCode::BAD_GATEWAY,
                "Invalid data received from provider",
            ),
            ApplicationError::InvalidFilter => {
                (StatusCode::BAD_REQUEST, "Invalid filter parameters")
            }
            ApplicationError::InvalidPagination => {
                (StatusCode::BAD_REQUEST, "Invalid pagination parameters")
            }
            ApplicationError::PersistenceError => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Database operation failed",
            ),
        };

        (
            status,
            Json(ErrorResponse {
                error: message.to_string(),
            }),
        )
            .into_response()
    }
}

impl From<ApplicationError> for ApiError {
    fn from(error: ApplicationError) -> Self {
        Self(error)
    }
}
