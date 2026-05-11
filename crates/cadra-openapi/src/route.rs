//! Tiny axum router serving a pre-built OpenAPI document at `/openapi.json`.

use axum::routing::get;
use axum::{Json, Router};
use serde_json::Value;
use std::sync::Arc;

/// Mount the supplied spec at `GET /openapi.json`.
///
/// `spec` is a JSON document. Build it with [`crate::parameter_specs`] +
/// [`crate::schemas::schema_specs`] (and your own utoipa OpenApi root, if used).
pub fn routes<S>(spec: Value) -> Router<S>
where
    S: Clone + Send + Sync + 'static,
{
    let spec = Arc::new(spec);
    Router::<S>::new().route(
        "/openapi.json",
        get(move || {
            let spec = spec.clone();
            async move { Json::<Value>((*spec).clone()) }
        }),
    )
}
