use axum::extract::State;
use cadra::axum::{ApiError, CadraJson, CadraQuery, PublicIdPath};
use cadra::id::encode;
use cadra_seaorm::{apply_query, list_paginated};
use sea_orm::EntityTrait;
use serde_json::{json, Value};

use crate::entity::user as user_entity;
use crate::kind::UserKind;
use crate::resource::user::UserResource;
use crate::state::AppState;

pub async fn list(
    State(state): State<AppState>,
    q: CadraQuery<UserResource>,
) -> Result<CadraJson<Value>, ApiError> {
    let select = apply_query(user_entity::Entity::find(), &q.ast)
        .map_err(|e| ApiError::bad_request("query", e.to_string()))?;
    let page =
        list_paginated(select, &q.ast, &state.db).await.map_err(|e| ApiError::internal(e.to_string()))?;
    let data: Vec<Value> = page.data.iter().map(user_to_json).collect();
    Ok(CadraJson(json!({
        "object": "list",
        "data": data,
        "has_more": page.has_more,
        "next_cursor": page.next_cursor,
    })))
}

pub async fn get_one(
    State(state): State<AppState>,
    id: PublicIdPath<UserKind>,
) -> Result<CadraJson<Value>, ApiError> {
    let m = user_entity::Entity::find_by_id(id.uuid)
        .one(&state.db)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?
        .ok_or_else(|| ApiError::not_found("user not found"))?;
    Ok(CadraJson(user_to_json(&m)))
}

fn user_to_json(m: &user_entity::Model) -> Value {
    json!({
        "id": encode(UserKind, m.id),
        "object": "user",
        "email": m.email,
        "status": m.status,
        "created_at": m.created_at,
        "organization": encode(crate::kind::OrgKind, m.organization_id),
    })
}
