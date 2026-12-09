use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde_json::json;

use crate::asteroids::application::errors::ApplicationError;

pub(super) struct HttpError(ApplicationError);

impl From<ApplicationError> for HttpError {
    fn from(error: ApplicationError) -> Self {
        Self(error)
    }
}

impl IntoResponse for HttpError {
    fn into_response(self) -> Response {
        let message = match self.0 {
            ApplicationError::ProviderUnavailable => "Asteroid data provider is unavailable",
            ApplicationError::InvalidData => "Asteroid data provider returned invalid data",
        };

        (StatusCode::BAD_GATEWAY, Json(json!({ "error": message }))).into_response()
    }
}
