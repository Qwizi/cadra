//! End-to-end: PathResolver strips `/v{date}/` prefix pre-routing.

use std::sync::Arc;

use axum::body::Body;
use axum::routing::get;
use cadwyn_axum::prelude::*;
use cadwyn_core::PathResolver;
use chrono::NaiveDate;
use http::{Request, StatusCode};
use http_body_util::BodyExt;
use serde_json::{json, Value};
use tower::ServiceExt;

async fn handler() -> axum::Json<Value> {
    axum::Json(json!({"hello": "world"}))
}

fn make_service() -> impl tower::Service<
    Request<Body>,
    Response = axum::response::Response,
    Error = std::convert::Infallible,
    Future = impl std::future::Future + Send,
> + Clone
       + Send {
    let bundle = Arc::new(
        VersionBundle::builder()
            .version(NaiveDate::from_ymd_opt(2026, 1, 1).unwrap(), [])
            .version(NaiveDate::from_ymd_opt(2026, 5, 11).unwrap(), [])
            .build()
            .unwrap(),
    );
    CadwynRouter::new(bundle)
        .route("/things", get(handler))
        .into_service(PathResolver::<chrono::NaiveDate>::default())
}

async fn json_body(b: Body) -> Value {
    serde_json::from_slice(&b.collect().await.unwrap().to_bytes()).unwrap()
}

#[tokio::test]
async fn path_dispatch_strips_and_routes() {
    let svc = make_service();
    let req = Request::builder().method("GET").uri("/v2026-05-11/things").body(Body::empty()).unwrap();
    let resp = svc.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let body = json_body(resp.into_body()).await;
    assert_eq!(body["hello"], "world");
}

#[tokio::test]
async fn path_dispatch_old_version_routed() {
    let svc = make_service();
    let req = Request::builder().method("GET").uri("/v2026-01-01/things").body(Body::empty()).unwrap();
    let resp = svc.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
}

#[tokio::test]
async fn path_dispatch_no_prefix_routes_to_head() {
    let svc = make_service();
    let req = Request::builder().method("GET").uri("/things").body(Body::empty()).unwrap();
    let resp = svc.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
}

#[tokio::test]
async fn path_dispatch_unknown_version_400() {
    let svc = make_service();
    let req = Request::builder().method("GET").uri("/v2099-01-01/things").body(Body::empty()).unwrap();
    let resp = svc.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
}
