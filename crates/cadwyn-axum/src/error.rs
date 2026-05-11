//! Rendering [`CadwynError`] as an axum [`Response`].

use axum::response::{IntoResponse, Response};
use axum::Json;
use cadwyn_core::CadwynError;
use http::StatusCode;
use serde_json::json;

/// Convert a [`CadwynError`] into an axum response. Used internally by [`crate::CadwynLayer`].
///
/// User code that wants its own error type to compose with this should wrap [`CadwynError`]
/// and forward to this function.
pub fn render(err: CadwynError) -> Response {
    let status = match &err {
        CadwynError::UnknownVersion(_)
        | CadwynError::MissingHeader(_)
        | CadwynError::MalformedHeader { .. }
        | CadwynError::MalformedBody(_) => StatusCode::BAD_REQUEST,
        CadwynError::MigrationFailed(_) | CadwynError::LayerMissing => StatusCode::INTERNAL_SERVER_ERROR,
    };
    (status, Json(json!({ "error": err.to_string() }))).into_response()
}
