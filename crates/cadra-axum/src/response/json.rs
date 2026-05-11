//! `CadraJson<T>` — generic JSON envelope wrapper.

use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::Serialize;

/// Wrap any `Serialize` value as a JSON response with `Content-Type: application/json`.
///
/// Equivalent to `axum::Json` for now, kept as a distinct type so envelope-shape policy
/// (e.g. trailing newlines, pretty-print toggles) can be centralised.
#[derive(Debug, Clone)]
pub struct CadraJson<T: Serialize>(pub T);

impl<T: Serialize> IntoResponse for CadraJson<T> {
    fn into_response(self) -> Response {
        Json(self.0).into_response()
    }
}
