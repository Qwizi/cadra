//! Axum routes serving the generated OpenAPI document.
//!
//! - [`routes`] — single static spec at `GET /openapi.json`.
//! - [`routes_versioned`] (feature `versioning`) — per-version spec lookup
//!   via `?v=YYYY-MM-DD` query param, defaulting to HEAD when omitted.

use axum::routing::get;
use axum::{Json, Router};
use serde_json::Value;
use std::sync::Arc;

/// Mount the supplied spec at `GET /openapi.json`.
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

#[cfg(feature = "versioning")]
pub use versioned::routes_versioned;

#[cfg(feature = "versioning")]
mod versioned {
    use std::sync::Arc;

    use axum::extract::Query;
    use axum::http::StatusCode;
    use axum::response::IntoResponse;
    use axum::routing::get;
    use axum::{Json, Router};
    use cadra_cadwyn::{Version, VersionBundle, VersionId};
    use serde::Deserialize;
    use serde_json::{json, Value};

    use crate::versioning::OpenApiPerVersion;

    #[derive(Deserialize)]
    struct VersionParam {
        v: Option<String>,
    }

    /// Mount a per-version OpenAPI endpoint at `GET /openapi.json?v=<date>`.
    ///
    /// Omitting `v` returns the HEAD spec. Unknown or malformed versions are rejected.
    pub fn routes_versioned<S>(head_spec: Value, bundle: Arc<VersionBundle>) -> Router<S>
    where
        S: Clone + Send + Sync + 'static,
    {
        let per_version = Arc::new(OpenApiPerVersion::<Version>::build(&head_spec, bundle.as_ref()));
        let head_version = bundle.head().clone();

        Router::<S>::new().route(
            "/openapi.json",
            get(move |Query(q): Query<VersionParam>| {
                let per_version = per_version.clone();
                let head_version = head_version.clone();
                async move {
                    let target = match q.v {
                        None => head_version,
                        Some(s) => match <Version as VersionId>::parse(&s) {
                            Ok(v) => v,
                            Err(_) => {
                                return (
                                    StatusCode::BAD_REQUEST,
                                    Json::<Value>(json!({
                                        "object": "error",
                                        "code": "invalid_version",
                                        "message": format!("could not parse `v={s}`"),
                                    })),
                                )
                                    .into_response();
                            }
                        },
                    };
                    match per_version.for_version(&target) {
                        Some(spec) => (StatusCode::OK, Json::<Value>((*spec).clone())).into_response(),
                        None => (
                            StatusCode::NOT_FOUND,
                            Json::<Value>(json!({
                                "object": "error",
                                "code": "unknown_version",
                                "message": format!("version `{target}` not registered"),
                            })),
                        )
                            .into_response(),
                    }
                }
            }),
        )
    }
}
