//! Test helpers for `cadwyn-rs`. Internal — not published.
//!
//! Reduces boilerplate when writing integration tests against a `CadwynRouter`-built
//! service. Pair with `tower::ServiceExt::oneshot`.
//!
//! ```ignore
//! use cadwyn_test_utils::*;
//!
//! let resp = version_oneshot(app, "2026-01-01", json_req("POST", "/x", json!({"a": 1}))).await;
//! assert_eq!(resp.status(), 200);
//! assert_eq!(resp_json(resp).await["a"], 1);
//! ```

#![warn(missing_docs)]
#![warn(rust_2018_idioms)]

use axum::body::Body;
use axum::response::Response;
use bytes::Bytes;
use http::{Method, Request, StatusCode};
use http_body_util::BodyExt;
use serde_json::Value;
use tower::ServiceExt;

/// Build a `Request<Body>` with a JSON body and `content-type: application/json`.
///
/// `method` can be any string axum parses (`"GET"`, `"POST"`, etc.).
pub fn json_req(method: &str, uri: &str, body: Value) -> Request<Body> {
    let m = Method::from_bytes(method.as_bytes()).expect("valid HTTP method");
    Request::builder()
        .method(m)
        .uri(uri)
        .header("content-type", "application/json")
        .body(Body::from(body.to_string()))
        .expect("valid request")
}

/// Build a request without a body (typical for GET/DELETE).
pub fn bare_req(method: &str, uri: &str) -> Request<Body> {
    let m = Method::from_bytes(method.as_bytes()).expect("valid HTTP method");
    Request::builder().method(m).uri(uri).body(Body::empty()).expect("valid request")
}

/// Attach `API-Version: <version>` to a request before sending.
pub fn with_version(mut req: Request<Body>, version: impl AsRef<str>) -> Request<Body> {
    req.headers_mut().insert("api-version", version.as_ref().parse().expect("valid version header"));
    req
}

/// Send a request to a service, tagging it with `API-Version`. One-shot.
pub async fn version_oneshot<S>(svc: S, version: impl AsRef<str>, mut req: Request<Body>) -> Response
where
    S: tower::Service<Request<Body>, Response = Response> + Send,
    S::Error: std::fmt::Debug,
    S::Future: Send,
{
    req.headers_mut().insert("api-version", version.as_ref().parse().expect("valid version header"));
    svc.oneshot(req).await.expect("service ok")
}

/// Send a request to a service without any version header (HEAD fallback). One-shot.
pub async fn oneshot<S>(svc: S, req: Request<Body>) -> Response
where
    S: tower::Service<Request<Body>, Response = Response> + Send,
    S::Error: std::fmt::Debug,
    S::Future: Send,
{
    svc.oneshot(req).await.expect("service ok")
}

/// Read the response body and parse as JSON.
pub async fn resp_json(resp: Response) -> Value {
    let bytes = resp.into_body().collect().await.expect("body collect").to_bytes();
    if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes).expect("valid JSON response")
    }
}

/// Read the response body as raw bytes.
pub async fn resp_bytes(resp: Response) -> Bytes {
    resp.into_body().collect().await.expect("body collect").to_bytes()
}

/// Assert response status and parse JSON body in one call. Returns parsed body.
pub async fn assert_status_and_json(resp: Response, expected: StatusCode) -> Value {
    let status = resp.status();
    let body = resp_json(resp).await;
    assert_eq!(status, expected, "unexpected status; body = {body:#}");
    body
}
