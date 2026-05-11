//! End-to-end integration: Axum stack with two versions and a rename migration.
//! Uses `cadwyn-test-utils` helpers.

use std::sync::Arc;

use axum::routing::post;
use axum::Json;
use cadwyn_axum::prelude::*;
use cadwyn_test_utils::*;
use chrono::NaiveDate;
use http::StatusCode;
use serde::{Deserialize, Serialize};
use serde_json::json;

#[derive(Debug, Serialize, Deserialize)]
struct Invoice {
    id: u64,
    created_at: String,
    amount: u64,
}

#[derive(Debug, Deserialize)]
struct InvoiceCreate {
    created_at: String,
    amount: u64,
}

async fn create(Json(req): Json<InvoiceCreate>) -> Json<Invoice> {
    Json(Invoice { id: 42, created_at: req.created_at, amount: req.amount })
}

cadwyn_core::version_change! {
    pub struct RenameCreationDate;
    id: "RenameCreationDate";
    rename_field: "creation_date" => "created_at";
}

fn make_bundle() -> Arc<VersionBundle> {
    Arc::new(
        VersionBundle::builder()
            .version(NaiveDate::from_ymd_opt(2026, 1, 1).unwrap(), [])
            .version(NaiveDate::from_ymd_opt(2026, 3, 1).unwrap(), [cadwyn_core::change(RenameCreationDate)])
            .build()
            .unwrap(),
    )
}

fn make_app() -> axum::Router {
    CadwynRouter::new(make_bundle()).route("/invoices", post(create)).build_with_default_resolver()
}

#[tokio::test]
async fn head_request_passes_through() {
    let resp = version_oneshot(
        make_app(),
        "2026-03-01",
        json_req("POST", "/invoices", json!({"created_at": "2026-04-01", "amount": 100})),
    )
    .await;
    let body = assert_status_and_json(resp, StatusCode::OK).await;
    assert_eq!(body["created_at"], "2026-04-01");
    assert_eq!(body["amount"], 100);
}

#[tokio::test]
async fn old_request_gets_renamed_forward_and_back() {
    let resp = version_oneshot(
        make_app(),
        "2026-01-01",
        json_req("POST", "/invoices", json!({"creation_date": "2026-04-01", "amount": 200})),
    )
    .await;
    let body = assert_status_and_json(resp, StatusCode::OK).await;
    assert_eq!(body["creation_date"], "2026-04-01");
    assert!(body.get("created_at").is_none());
    assert_eq!(body["amount"], 200);
}

#[tokio::test]
async fn unknown_version_400() {
    let resp = version_oneshot(
        make_app(),
        "2099-01-01",
        json_req("POST", "/invoices", json!({"created_at": "x", "amount": 0})),
    )
    .await;
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn missing_header_uses_head() {
    let resp =
        oneshot(make_app(), json_req("POST", "/invoices", json!({"created_at": "2026-04-01", "amount": 5})))
            .await;
    let body = assert_status_and_json(resp, StatusCode::OK).await;
    assert_eq!(body["created_at"], "2026-04-01");
}

#[tokio::test]
async fn malformed_version_400() {
    let resp = version_oneshot(
        make_app(),
        "not-a-date",
        json_req("POST", "/invoices", json!({"created_at": "x", "amount": 0})),
    )
    .await;
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
}
