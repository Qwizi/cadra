//! End-to-end integration tests for cadra-axum extractors + responses.

use axum::body::Body;
use axum::routing::get;

use cadra_axum::prelude::*;
use cadra_core::{ApiPageEnvelope, ApiResource, FieldType, ResourceField, ResourceMetadata};
use cadra_id::ResourceKind;
use http::{Request, StatusCode};
use http_body_util::BodyExt;
use serde::Serialize;
use serde_json::Value;
use tower::ServiceExt;
use uuid::Uuid;

// --- Test resource ---------------------------------------------------------

#[derive(Copy, Clone, Default, Eq, PartialEq, Debug)]
struct UserKind;
impl ResourceKind for UserKind {
    fn prefix(&self) -> &'static str {
        "usr"
    }
    fn object(&self) -> &'static str {
        "user"
    }
}

static USER_FIELDS: &[ResourceField] = &[
    ResourceField {
        name: "id",
        ty: FieldType::PublicId,
        filterable: true,
        sortable: false,
        expandable: false,
        includable: false,
        relation: None,
    },
    ResourceField {
        name: "email",
        ty: FieldType::String,
        filterable: true,
        sortable: true,
        expandable: false,
        includable: false,
        relation: None,
    },
    ResourceField {
        name: "created_at",
        ty: FieldType::DateTime,
        filterable: true,
        sortable: true,
        expandable: false,
        includable: false,
        relation: None,
    },
];

static USER_META: ResourceMetadata =
    ResourceMetadata { name: "user", object: "user", prefix: "usr", id_field: "id", fields: USER_FIELDS };

#[derive(Serialize)]
struct UserResource {
    email: String,
}

impl ApiResource for UserResource {
    const OBJECT: &'static str = "user";
    const PREFIX: &'static str = "usr";
    fn metadata() -> &'static ResourceMetadata {
        &USER_META
    }
}

// --- Handlers --------------------------------------------------------------

async fn list_users(CadraQuery { ast: q, .. }: CadraQuery<UserResource>) -> CadraJson<Value> {
    CadraJson(serde_json::json!({
        "object": "list",
        "filters": q.ast().filters.len(),
        "sort": q.ast().sort.len(),
        "limit": q.ast().page.effective_limit(),
    }))
}

async fn get_user(PublicIdPath { uuid: id, .. }: PublicIdPath<UserKind>) -> CadraJson<Value> {
    CadraJson(serde_json::json!({"id": id.to_string()}))
}

async fn empty_page() -> CadraJson<ApiPageEnvelope<UserResource>> {
    CadraJson(ApiPageEnvelope::new(vec![], false, None))
}

fn app() -> axum::Router {
    axum::Router::new()
        .route("/users", get(list_users))
        .route("/users/{id}", get(get_user))
        .route("/empty", get(empty_page))
}

async fn body_json(b: Body) -> Value {
    serde_json::from_slice(&b.collect().await.unwrap().to_bytes()).unwrap()
}

// --- Tests -----------------------------------------------------------------

#[tokio::test]
async fn cadra_query_parses_full_target_example() {
    let app = app();
    let req = Request::builder()
        .uri("/users?email[eq]=a@b.com&sort=-created_at&limit=20")
        .body(Body::empty())
        .unwrap();
    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let body = body_json(resp.into_body()).await;
    assert_eq!(body["filters"], 1);
    assert_eq!(body["sort"], 1);
    assert_eq!(body["limit"], 20);
}

#[tokio::test]
async fn cadra_query_rejects_unknown_filter_field() {
    let app = app();
    let req = Request::builder().uri("/users?wat[eq]=x").body(Body::empty()).unwrap();
    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
    let body = body_json(resp.into_body()).await;
    assert_eq!(body["object"], "error");
    assert_eq!(body["code"], "validation_error");
}

#[tokio::test]
async fn cadra_query_rejects_unsupported_op() {
    let app = app();
    let req = Request::builder().uri("/users?email[gte]=x").body(Body::empty()).unwrap();
    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn cadra_query_rejects_limit_too_large() {
    let app = app();
    let req = Request::builder().uri("/users?limit=10000").body(Body::empty()).unwrap();
    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn public_id_path_decodes_correct_kind() {
    let uuid = Uuid::nil();
    let wire = encode(UserKind, uuid);
    let app = app();
    let req = Request::builder().uri(format!("/users/{wire}")).body(Body::empty()).unwrap();
    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let body = body_json(resp.into_body()).await;
    assert_eq!(body["id"], uuid.to_string());
}

#[tokio::test]
async fn public_id_path_wrong_kind_returns_404() {
    // "org_..." against UserKind
    let app = app();
    let req = Request::builder().uri("/users/org_0000000000000000000000").body(Body::empty()).unwrap();
    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::NOT_FOUND);
    let body = body_json(resp.into_body()).await;
    assert_eq!(body["code"], "not_found");
}

#[tokio::test]
async fn public_id_path_malformed_returns_400() {
    let app = app();
    let req = Request::builder().uri("/users/garbage").body(Body::empty()).unwrap();
    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn cadra_json_serialises_page_envelope() {
    let app = app();
    let req = Request::builder().uri("/empty").body(Body::empty()).unwrap();
    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let body = body_json(resp.into_body()).await;
    assert_eq!(body["object"], "list");
    assert_eq!(body["data"].as_array().unwrap().len(), 0);
    assert_eq!(body["has_more"], false);
}
