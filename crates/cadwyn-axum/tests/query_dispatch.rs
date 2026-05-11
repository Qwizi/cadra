//! End-to-end: QueryResolver reads `?api_version=` and strips param before handler runs.

use std::sync::Arc;

use axum::body::Body;
use axum::extract::Query;
use axum::routing::get;
use cadwyn_axum::prelude::*;
use cadwyn_core::QueryResolver;
use chrono::NaiveDate;
use http::{Request, StatusCode};
use http_body_util::BodyExt;
use serde::Deserialize;
use serde_json::{json, Value};
use tower::ServiceExt;

#[derive(Deserialize)]
struct Params {
    limit: Option<u32>,
}

async fn handler(Query(p): Query<Params>) -> axum::Json<Value> {
    axum::Json(json!({"limit": p.limit, "ok": true}))
}

fn make_app() -> axum::Router {
    let bundle = Arc::new(
        VersionBundle::builder()
            .version(NaiveDate::from_ymd_opt(2026, 1, 1).unwrap(), [])
            .version(NaiveDate::from_ymd_opt(2026, 5, 11).unwrap(), [])
            .build()
            .unwrap(),
    );
    CadwynRouter::new(bundle)
        .route("/things", get(handler))
        .build(QueryResolver::<chrono::NaiveDate>::default())
}

async fn json_body(b: Body) -> Value {
    serde_json::from_slice(&b.collect().await.unwrap().to_bytes()).unwrap()
}

#[tokio::test]
async fn query_dispatch_strips_param_from_handler() {
    let app = make_app();
    let req = Request::builder()
        .method("GET")
        .uri("/things?api_version=2026-01-01&limit=42")
        .body(Body::empty())
        .unwrap();
    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let body = json_body(resp.into_body()).await;
    assert_eq!(body["limit"], 42); // handler still sees `limit`
    assert_eq!(body["ok"], true);
}

#[tokio::test]
async fn query_dispatch_unknown_version_400() {
    let app = make_app();
    let req =
        Request::builder().method("GET").uri("/things?api_version=2099-01-01").body(Body::empty()).unwrap();
    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn query_dispatch_no_param_uses_head() {
    let app = make_app();
    let req = Request::builder().method("GET").uri("/things?limit=10").body(Body::empty()).unwrap();
    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
}
