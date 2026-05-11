//! End-to-end demo: cadra + cadra-axum + cadra-seaorm + cadra-openapi against SQLite.
//!
//! Run: `RUST_LOG=info cargo run -p example-axum-seaorm-basic`

#![warn(rust_2018_idioms)]

mod api;
mod db;
mod entity;
mod error;
mod kind;
mod migration;
mod resource;
mod state;

use axum::routing::get;
use cadra_openapi::{parameter_specs, schemas::schema_specs};
use serde_json::json;

use crate::state::AppState;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()),
        )
        .init();

    let url = std::env::var("DATABASE_URL").unwrap_or_else(|_| "sqlite::memory:".into());
    let db = db::connect_and_migrate(&url).await.expect("db");
    tracing::info!(%url, "database ready");

    let state = AppState::new(db);
    let spec = build_openapi_spec();

    let api_router = axum::Router::new()
        .route("/users", get(api::users::list))
        .route("/users/{id}", get(api::users::get_one))
        .route("/organizations", get(api::organizations::list))
        .route("/organizations/{id}", get(api::organizations::get_one));

    let ops = axum::Router::new()
        .route("/health", get(api::health::liveness))
        .route("/ready", get(api::health::readiness));

    let openapi = cadra_openapi::route::routes::<AppState>(spec);

    let app = api_router.merge(ops).merge(openapi).with_state(state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.expect("bind");
    tracing::info!(addr = %listener.local_addr().unwrap(), "listening");
    axum::serve(listener, app).await.expect("serve");
}

fn build_openapi_spec() -> serde_json::Value {
    use cadra::ApiResource;
    let user_meta = crate::resource::user::UserResource::metadata();
    let org_meta = crate::resource::organization::OrganizationResource::metadata();
    let user_params: Vec<_> = parameter_specs(user_meta).into_iter().map(spec_to_json).collect();
    let org_params: Vec<_> = parameter_specs(org_meta).into_iter().map(spec_to_json).collect();
    let mut schemas = serde_json::Map::new();
    for (n, s) in schema_specs(user_meta).into_iter().chain(schema_specs(org_meta).into_iter()) {
        schemas.insert(n, s);
    }
    json!({
        "openapi": "3.0.3",
        "info": {"title": "axum-seaorm-basic", "version": "0.0.1"},
        "paths": {
            "/users":         {"get": {"parameters": user_params}},
            "/organizations": {"get": {"parameters": org_params}},
        },
        "components": {"schemas": serde_json::Value::Object(schemas)},
    })
}

fn spec_to_json(p: cadra_openapi::ParamSpec) -> serde_json::Value {
    json!({
        "name": p.name,
        "in": "query",
        "required": p.required,
        "description": p.description,
        "schema": p.schema,
    })
}
