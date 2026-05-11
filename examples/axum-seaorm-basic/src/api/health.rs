use axum::extract::State;
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::Json;
use sea_orm::{ConnectionTrait, Statement};
use serde::Serialize;

use crate::state::AppState;

#[derive(Serialize)]
pub struct Live {
    pub status: &'static str,
}
#[derive(Serialize)]
pub struct Ready {
    pub status: &'static str,
    pub database: &'static str,
}

pub async fn liveness() -> Json<Live> {
    Json(Live { status: "ok" })
}

pub async fn readiness(State(state): State<AppState>) -> impl IntoResponse {
    let backend = state.db.get_database_backend();
    match state.db.execute(Statement::from_string(backend, "SELECT 1")).await {
        Ok(_) => (StatusCode::OK, Json(Ready { status: "ready", database: "up" })).into_response(),
        Err(_) => (StatusCode::SERVICE_UNAVAILABLE, Json(Ready { status: "not_ready", database: "down" }))
            .into_response(),
    }
}
