//! Per-version OpenAPI generation for `cadwyn-rs`.
//!
//! Takes a HEAD `utoipa::openapi::OpenApi`, applies each [`cadwyn_core::VersionChange`]'s
//! `openapi_delta` in backward order to derive a spec per known version, and exposes them
//! via a `/openapi.json?v=YYYY-MM-DD` axum route.

#![warn(missing_docs)]
#![warn(rust_2018_idioms)]

use std::collections::HashMap;
use std::sync::Arc;

use axum::extract::{Extension, Query};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Json, Response};
use axum::routing::get;
use axum::Router;
use cadwyn_core::{Version, VersionBundle, VersionId};
use serde::Deserialize;
use serde_json::Value;

/// Pre-computed OpenAPI documents — one per known bundle version.
#[derive(Clone)]
pub struct OpenApiPerVersion<V: VersionId = Version> {
    by_version: Arc<HashMap<V, Arc<Value>>>,
}

impl<V: VersionId> OpenApiPerVersion<V> {
    /// Build the per-version map by applying each version's backward chain to the HEAD spec.
    ///
    /// `head_spec` must serialize to a JSON object (the OpenAPI document). Anything that
    /// implements `serde::Serialize` works, but typically you pass a `utoipa::openapi::OpenApi`.
    pub fn build<H: serde::Serialize>(head_spec: &H, bundle: &VersionBundle<V>) -> Self {
        let head_value = serde_json::to_value(head_spec).expect("OpenAPI spec must serialize");
        let mut by_version: HashMap<V, Arc<Value>> = HashMap::new();
        for v in bundle.versions() {
            let mut spec = head_value.clone();
            for change in bundle.backward_chain(v) {
                change.openapi_delta(&mut spec);
            }
            by_version.insert(v.clone(), Arc::new(spec));
        }
        Self { by_version: Arc::new(by_version) }
    }

    /// Look up the spec for a given version.
    pub fn for_version(&self, v: &V) -> Option<Arc<Value>> {
        self.by_version.get(v).cloned()
    }
}

#[derive(Deserialize)]
struct VersionParam {
    v: Option<String>,
}

async fn serve(
    Extension(specs): Extension<OpenApiPerVersion>,
    Extension(bundle): Extension<Arc<VersionBundle>>,
    Query(q): Query<VersionParam>,
) -> Response {
    let version = match q.v.as_deref() {
        Some(s) => match <Version as VersionId>::parse(s) {
            Ok(v) => v,
            Err(_) => {
                return (StatusCode::BAD_REQUEST, "malformed version").into_response();
            }
        },
        None => *bundle.head(),
    };
    match specs.for_version(&version) {
        Some(spec) => Json((*spec).clone()).into_response(),
        None => (StatusCode::NOT_FOUND, "unknown version").into_response(),
    }
}

/// Build a `Router` exposing `GET /openapi.json` (defaults to HEAD; `?v=2026-05-11` for specific versions).
pub fn routes<S>(specs: OpenApiPerVersion, bundle: Arc<VersionBundle>) -> Router<S>
where
    S: Clone + Send + Sync + 'static,
{
    Router::<S>::new().route("/openapi.json", get(serve)).layer(Extension(specs)).layer(Extension(bundle))
}

#[cfg(test)]
mod tests {
    use super::*;
    use cadwyn_core::change;
    use chrono::NaiveDate;

    struct DropTaxId;
    impl cadwyn_core::VersionChange for DropTaxId {
        fn id(&self) -> &'static str {
            "DropTaxId"
        }
        fn openapi_delta(&self, spec: &mut Value) {
            if let Some(props) =
                spec.pointer_mut("/components/schemas/Invoice/properties").and_then(|v| v.as_object_mut())
            {
                props.remove("tax_id");
            }
        }
    }

    #[test]
    fn backward_chain_strips_field_for_old_version() {
        let head = serde_json::json!({
            "openapi": "3.0.0",
            "components": {
                "schemas": {
                    "Invoice": {
                        "type": "object",
                        "properties": { "id": {"type": "integer"}, "tax_id": {"type": "string"} }
                    }
                }
            }
        });
        let bundle = VersionBundle::builder()
            .version(NaiveDate::from_ymd_opt(2026, 1, 1).unwrap(), [])
            .version(NaiveDate::from_ymd_opt(2026, 3, 1).unwrap(), [change(DropTaxId)])
            .build()
            .unwrap();
        let specs = OpenApiPerVersion::build(&head, &bundle);

        let old = specs.for_version(&NaiveDate::from_ymd_opt(2026, 1, 1).unwrap()).unwrap();
        let new = specs.for_version(&NaiveDate::from_ymd_opt(2026, 3, 1).unwrap()).unwrap();

        assert!(old.pointer("/components/schemas/Invoice/properties/tax_id").is_none());
        assert!(new.pointer("/components/schemas/Invoice/properties/tax_id").is_some());
    }
}
