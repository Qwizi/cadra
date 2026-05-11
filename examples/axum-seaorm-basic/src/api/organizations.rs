use axum::extract::State;
use cadra::axum::{ApiError, CadraJson, CadraQuery, PublicIdPath};
use cadra::id::encode;
use cadra_seaorm::{apply_query, list_paginated};
use sea_orm::EntityTrait;
use serde_json::{json, Value};

use crate::entity::organization as org_entity;
use crate::kind::OrgKind;
use crate::resource::organization::OrganizationResource;
use crate::state::AppState;

pub async fn list(
    State(state): State<AppState>,
    q: CadraQuery<OrganizationResource>,
) -> Result<CadraJson<Value>, ApiError> {
    let select = apply_query(org_entity::Entity::find(), &q.ast)
        .map_err(|e| ApiError::bad_request("query", e.to_string()))?;
    let page =
        list_paginated(select, &q.ast, &state.db).await.map_err(|e| ApiError::internal(e.to_string()))?;
    let data: Vec<Value> = page.data.iter().map(org_to_json).collect();
    Ok(CadraJson(json!({
        "object": "list",
        "data": data,
        "has_more": page.has_more,
        "next_cursor": page.next_cursor,
    })))
}

pub async fn get_one(
    State(state): State<AppState>,
    id: PublicIdPath<OrgKind>,
) -> Result<CadraJson<Value>, ApiError> {
    let m = org_entity::Entity::find_by_id(id.uuid)
        .one(&state.db)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?
        .ok_or_else(|| ApiError::not_found("organization not found"))?;
    Ok(CadraJson(org_to_json(&m)))
}

fn org_to_json(m: &org_entity::Model) -> Value {
    json!({
        "id": encode(OrgKind, m.id),
        "object": "organization",
        "name": m.name,
    })
}
