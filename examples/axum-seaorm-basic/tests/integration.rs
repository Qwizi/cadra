//! End-to-end integration test for the example app.

#![allow(dead_code)]

use axum::body::Body;
use axum::routing::get;
use cadra::id::encode;
use http::{Request, StatusCode};
use http_body_util::BodyExt;
use sea_orm::{ActiveValue::Set, EntityTrait};
use serde_json::Value;
use tower::ServiceExt;
use uuid::Uuid;

#[path = "../src/api/mod.rs"]
mod api;
#[path = "../src/db.rs"]
mod db;
#[path = "../src/entity/mod.rs"]
mod entity;
#[path = "../src/error.rs"]
mod error;
#[path = "../src/kind.rs"]
mod kind;
#[path = "../src/migration/mod.rs"]
mod migration;
#[path = "../src/resource/mod.rs"]
mod resource;
#[path = "../src/state.rs"]
mod state;

use state::AppState;

async fn make_app() -> (axum::Router, AppState) {
    let db = db::connect_and_migrate("sqlite::memory:").await.unwrap();
    let state = AppState::new(db.clone());

    // seed a few orgs + users
    let org_id = Uuid::nil();
    let _ = entity::organization::Entity::insert(entity::organization::ActiveModel {
        id: Set(org_id),
        name: Set("Acme".into()),
    })
    .exec(&db)
    .await
    .unwrap();

    for (i, email, status, ts) in [
        (1u32, "a@b.com", "active", "2026-01-01"),
        (2, "c@d.com", "pending", "2026-02-01"),
        (3, "e@f.com", "active", "2026-03-01"),
        (4, "g@h.com", "banned", "2026-04-01"),
    ] {
        entity::user::Entity::insert(entity::user::ActiveModel {
            id: Set(Uuid::from_u128(i as u128)),
            email: Set(email.into()),
            status: Set(status.into()),
            created_at: Set(ts.into()),
            organization_id: Set(org_id),
        })
        .exec(&db)
        .await
        .unwrap();
    }

    let router = axum::Router::new()
        .route("/users", get(api::users::list))
        .route("/users/{id}", get(api::users::get_one))
        .route("/organizations", get(api::organizations::list))
        .route("/organizations/{id}", get(api::organizations::get_one))
        .with_state(state.clone());
    (router, state)
}

async fn body_json(b: Body) -> Value {
    serde_json::from_slice(&b.collect().await.unwrap().to_bytes()).unwrap()
}

#[tokio::test]
async fn list_users_no_filter() {
    let (app, _) = make_app().await;
    let req = Request::builder().uri("/users").body(Body::empty()).unwrap();
    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let body = body_json(resp.into_body()).await;
    assert_eq!(body["object"], "list");
    assert_eq!(body["data"].as_array().unwrap().len(), 4);
}

#[tokio::test]
async fn filter_email_eq() {
    let (app, _) = make_app().await;
    let req = Request::builder().uri("/users?email[eq]=c@d.com").body(Body::empty()).unwrap();
    let resp = app.oneshot(req).await.unwrap();
    let body = body_json(resp.into_body()).await;
    let data = body["data"].as_array().unwrap();
    assert_eq!(data.len(), 1);
    assert_eq!(data[0]["email"], "c@d.com");
    assert!(data[0]["id"].as_str().unwrap().starts_with("usr_"));
}

#[tokio::test]
async fn filter_status_in() {
    let (app, _) = make_app().await;
    let req = Request::builder().uri("/users?status[in]=active,pending").body(Body::empty()).unwrap();
    let resp = app.oneshot(req).await.unwrap();
    let body = body_json(resp.into_body()).await;
    assert_eq!(body["data"].as_array().unwrap().len(), 3);
}

#[tokio::test]
async fn sort_desc_with_limit() {
    let (app, _) = make_app().await;
    let req = Request::builder().uri("/users?sort=-created_at&limit=2").body(Body::empty()).unwrap();
    let resp = app.oneshot(req).await.unwrap();
    let body = body_json(resp.into_body()).await;
    let data = body["data"].as_array().unwrap();
    assert_eq!(data.len(), 2);
    assert_eq!(data[0]["created_at"], "2026-04-01");
    assert_eq!(body["has_more"], true);
}

#[tokio::test]
async fn get_user_by_public_id() {
    let (app, _) = make_app().await;
    let wire = encode(kind::UserKind, Uuid::from_u128(2));
    let req = Request::builder().uri(format!("/users/{wire}")).body(Body::empty()).unwrap();
    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let body = body_json(resp.into_body()).await;
    assert_eq!(body["email"], "c@d.com");
}

#[tokio::test]
async fn get_user_wrong_kind_returns_404() {
    let (app, _) = make_app().await;
    let wire = encode(kind::OrgKind, Uuid::from_u128(2));
    let req = Request::builder().uri(format!("/users/{wire}")).body(Body::empty()).unwrap();
    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn unknown_filter_field_returns_400() {
    let (app, _) = make_app().await;
    let req = Request::builder().uri("/users?wat[eq]=x").body(Body::empty()).unwrap();
    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
    let body = body_json(resp.into_body()).await;
    assert_eq!(body["object"], "error");
}

#[path = "../src/versions.rs"]
mod versions;

async fn make_versioned_app() -> (axum::Router, AppState) {
    let (router, state) = make_app().await;
    let versioned = router.layer(cadra::versioning::CadwynLayer::new(versions::build_bundle()));
    (versioned, state)
}

#[tokio::test]
async fn versioned_response_strips_status_for_old_client() {
    let (app, _) = make_versioned_app().await;
    let wire = encode(kind::UserKind, Uuid::from_u128(1));
    let req = Request::builder()
        .uri(format!("/users/{wire}"))
        .header("API-Version", "2026-01-01")
        .body(Body::empty())
        .unwrap();
    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let body = body_json(resp.into_body()).await;
    assert_eq!(body["email"], "a@b.com");
    assert!(body.get("status").is_none(), "status field should be migrated away for old API version");
}

#[tokio::test]
async fn versioned_response_keeps_status_at_head() {
    let (app, _) = make_versioned_app().await;
    let wire = encode(kind::UserKind, Uuid::from_u128(1));
    let req = Request::builder()
        .uri(format!("/users/{wire}"))
        .header("API-Version", "2026-05-01")
        .body(Body::empty())
        .unwrap();
    let resp = app.oneshot(req).await.unwrap();
    let body = body_json(resp.into_body()).await;
    assert_eq!(body["status"], "active");
}

#[tokio::test]
async fn versioned_response_no_header_defaults_to_head() {
    let (app, _) = make_versioned_app().await;
    let wire = encode(kind::UserKind, Uuid::from_u128(1));
    let req = Request::builder().uri(format!("/users/{wire}")).body(Body::empty()).unwrap();
    let resp = app.oneshot(req).await.unwrap();
    let body = body_json(resp.into_body()).await;
    assert_eq!(body["status"], "active");
}

async fn make_openapi_app() -> axum::Router {
    use cadra::ApiResource as _;
    let (_, _state) = make_app().await;
    let bundle = versions::build_bundle();
    cadra_openapi::SpecBuilder::new("test", "0.0.1")
        .resource("/users", resource::user::UserResource::metadata())
        .resource("/organizations", resource::organization::OrganizationResource::metadata())
        .versioned(bundle)
        .into_router::<()>()
}

#[tokio::test]
async fn openapi_default_returns_head_spec() {
    let app = make_openapi_app().await;
    let req = Request::builder().uri("/openapi.json").body(Body::empty()).unwrap();
    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let body = body_json(resp.into_body()).await;
    assert_eq!(body["openapi"], "3.0.3");
    assert!(body["paths"]["/users"]["get"]["parameters"].is_array());
    assert!(body["paths"]["/users/{id}"]["get"].is_object());
    assert!(body["components"]["schemas"]["UserEnvelope"].is_object());
    assert!(body["components"]["schemas"]["OrganizationList"].is_object());
}

#[tokio::test]
async fn openapi_known_version_returns_spec() {
    let app = make_openapi_app().await;
    let req = Request::builder().uri("/openapi.json?v=2026-01-01").body(Body::empty()).unwrap();
    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let body = body_json(resp.into_body()).await;
    assert_eq!(body["openapi"], "3.0.3");
}

#[tokio::test]
async fn openapi_unknown_version_returns_404() {
    let app = make_openapi_app().await;
    let req = Request::builder().uri("/openapi.json?v=1999-01-01").body(Body::empty()).unwrap();
    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::NOT_FOUND);
    let body = body_json(resp.into_body()).await;
    assert_eq!(body["object"], "error");
    assert_eq!(body["code"], "unknown_version");
}

#[tokio::test]
async fn openapi_malformed_version_returns_400() {
    let app = make_openapi_app().await;
    let req = Request::builder().uri("/openapi.json?v=not-a-date").body(Body::empty()).unwrap();
    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
    let body = body_json(resp.into_body()).await;
    assert_eq!(body["code"], "invalid_version");
}

#[tokio::test]
async fn openapi_without_cadwyn_still_works() {
    use cadra::ApiResource as _;
    let app: axum::Router = cadra_openapi::SpecBuilder::new("plain", "0.0.1")
        .resource("/users", resource::user::UserResource::metadata())
        .into_router::<()>();
    let req = Request::builder().uri("/openapi.json").body(Body::empty()).unwrap();
    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let body = body_json(resp.into_body()).await;
    assert_eq!(body["openapi"], "3.0.3");
    assert!(body["paths"]["/users"]["get"].is_object());
}
