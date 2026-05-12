use cadra::id::PublicId;
use cadra_macros::CadraResource;
use cadra_seaorm::CadraEntity;
use serde::Serialize;
use uuid::Uuid;

use crate::entity::user as user_entity;

#[derive(Serialize, CadraResource)]
#[cadra(object = "user", prefix = "usr", name = "user", path = "/users")]
pub struct UserResource {
    #[cadra(id)]
    pub id: PublicId,
    #[cadra(filterable, sortable)]
    pub email: String,
    #[cadra(filterable)]
    pub status: String,
    #[cadra(filterable, sortable)]
    pub created_at: String,
    #[cadra(expandable, relation = "organization", rename = "organization")]
    pub organization_id: Uuid,
}

impl CadraEntity for user_entity::Entity {
    type Resource = UserResource;
    fn column_for(field: &str) -> Option<Self::Column> {
        Some(match field {
            "id" => user_entity::Column::Id,
            "email" => user_entity::Column::Email,
            "status" => user_entity::Column::Status,
            "created_at" => user_entity::Column::CreatedAt,
            "organization" => user_entity::Column::OrganizationId,
            _ => return None,
        })
    }
}
