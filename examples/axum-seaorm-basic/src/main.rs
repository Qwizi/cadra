#![warn(rust_2018_idioms)]

mod api;
mod db;
mod entity;
mod error;
mod kind;
mod migration;
mod resource;
mod state;
mod versions;

use axum::routing::get;
use cadra::versioning::CadwynLayer;
use cadra::ApiResource;
use cadra_openapi::SpecBuilder;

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
    let bundle = versions::build_bundle();

    // Auto-generated OpenAPI: register resources, get full spec back.
    let spec = SpecBuilder::new("axum-seaorm-basic", "0.0.1")
        .description("Example Cadra app — users + organizations, with API versioning.")
        .resource("/users", crate::resource::user::UserResource::metadata())
        .resource("/organizations", crate::resource::organization::OrganizationResource::metadata())
        .build();

    let api_router = axum::Router::new()
        .route("/users", get(api::users::list))
        .route("/users/{id}", get(api::users::get_one))
        .route("/organizations", get(api::organizations::list))
        .route("/organizations/{id}", get(api::organizations::get_one))
        .layer(CadwynLayer::new(bundle.clone()));

    let ops = axum::Router::new()
        .route("/health", get(api::health::liveness))
        .route("/ready", get(api::health::readiness));

    // `GET /openapi.json` — HEAD spec.
    // `GET /openapi.json?v=2026-01-01` — version-shifted spec.
    let openapi = cadra_openapi::route::routes_versioned::<AppState>(spec, bundle);

    let app = api_router.merge(ops).merge(openapi).with_state(state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.expect("bind");
    tracing::info!(addr = %listener.local_addr().unwrap(), "listening");
    axum::serve(listener, app).await.expect("serve");
}
