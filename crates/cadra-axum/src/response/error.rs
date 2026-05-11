//! Stable error envelope returned by Cadra extractors and handler errors.

use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use cadra_core::{CadraError, QueryParseError, ValidationError};
use cadra_id::PublicIdError;
use serde::Serialize;
use serde_json::Value;

/// Stable wire format for every error response.
///
/// ```json
/// {"object": "error", "code": "invalid_query", "message": "...", "details": null}
/// ```
#[derive(Debug, Clone, Serialize, thiserror::Error)]
#[error("{message}")]
pub struct ApiError {
    /// Always `"error"`.
    pub object: &'static str,
    /// Machine-readable category, e.g. `"invalid_query"`, `"not_found"`, `"validation_error"`.
    pub code: &'static str,
    /// Human-readable message.
    pub message: String,
    /// Optional structured details; serialised as JSON.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub details: Option<Value>,

    #[serde(skip)]
    status: StatusCode,
}

impl ApiError {
    /// Build an `ApiError` directly. Most code should use the helpers below.
    pub fn new(status: StatusCode, code: &'static str, message: impl Into<String>) -> Self {
        Self { object: "error", code, message: message.into(), details: None, status }
    }

    /// Attach a `details` JSON value.
    pub fn with_details(mut self, value: Value) -> Self {
        self.details = Some(value);
        self
    }

    /// 400 helper.
    pub fn bad_request(code: &'static str, message: impl Into<String>) -> Self {
        Self::new(StatusCode::BAD_REQUEST, code, message)
    }

    /// 404 helper.
    pub fn not_found(message: impl Into<String>) -> Self {
        Self::new(StatusCode::NOT_FOUND, "not_found", message)
    }

    /// 422 helper.
    pub fn unprocessable(code: &'static str, message: impl Into<String>) -> Self {
        Self::new(StatusCode::UNPROCESSABLE_ENTITY, code, message)
    }

    /// 500 helper.
    pub fn internal(message: impl Into<String>) -> Self {
        Self::new(StatusCode::INTERNAL_SERVER_ERROR, "internal_error", message)
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let status = self.status;
        (status, Json(self)).into_response()
    }
}

impl From<QueryParseError> for ApiError {
    fn from(e: QueryParseError) -> Self {
        ApiError::bad_request("invalid_query", e.to_string())
    }
}

impl From<ValidationError> for ApiError {
    fn from(e: ValidationError) -> Self {
        ApiError::bad_request("validation_error", e.to_string())
    }
}

impl From<CadraError> for ApiError {
    fn from(e: CadraError) -> Self {
        match e {
            CadraError::Parse(p) => p.into(),
            CadraError::Validation(v) => v.into(),
        }
    }
}

impl From<PublicIdError> for ApiError {
    fn from(e: PublicIdError) -> Self {
        match e {
            PublicIdError::WrongKind { .. } => ApiError::not_found(e.to_string()),
            _ => ApiError::bad_request("invalid_id", e.to_string()),
        }
    }
}
