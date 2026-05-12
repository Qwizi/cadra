use cadra::id::PublicId;
use cadra_macros::CadraResource;
use cadra_seaorm::CadraEntity;
use serde::Serialize;

use crate::entity::organization as org_entity;

#[derive(Serialize, CadraResource)]
#[cadra(object = "organization", prefix = "org", name = "organization", path = "/organizations")]
pub struct OrganizationResource {
    #[cadra(id)]
    pub id: PublicId,
    #[cadra(filterable, sortable)]
    pub name: String,
}

impl CadraEntity for org_entity::Entity {
    type Resource = OrganizationResource;
    fn column_for(field: &str) -> Option<Self::Column> {
        Some(match field {
            "id" => org_entity::Column::Id,
            "name" => org_entity::Column::Name,
            _ => return None,
        })
    }
}
