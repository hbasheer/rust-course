use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde_json::json;

pub enum AppError {
    NotFound(u64),
    Invalid(&'static str),
}

impl IntoResponse for AppError {
    // turns the error into an HTTP response, so handlers can return Result<_, AppError>
    fn into_response(self) -> Response {
        let (status, message) = match self {
            AppError::NotFound(id) => (StatusCode::NOT_FOUND, format!("todo {id} not found")),
            AppError::Invalid(why) => (StatusCode::UNPROCESSABLE_ENTITY, why.to_string()),
        };
        (status, Json(json!({ "error": message }))).into_response()
    }
}
