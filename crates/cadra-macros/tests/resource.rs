//! Integration tests for `#[derive(CadraResource)]`.

use cadra_core::{ApiResource, FieldType};
use cadra_id::PublicId;
use cadra_macros::CadraResource;
use chrono::{DateTime, Utc};
use serde::Serialize;
use uuid::Uuid;

#[derive(Serialize, CadraResource)]
#[cadra(object = "user", prefix = "usr")]
pub struct UserResource {
    #[cadra(id)]
    pub id: PublicId,
    #[cadra(filterable, sortable)]
    pub email: String,
    #[cadra(filterable, sortable)]
    pub created_at: DateTime<Utc>,
    #[cadra(filterable)]
    pub status: String,
    #[cadra(expandable, relation = "organization")]
    pub organization_id: Uuid,
}

#[test]
fn metadata_basics() {
    let m = UserResource::metadata();
    assert_eq!(m.name, "userresource");
    assert_eq!(m.object, "user");
    assert_eq!(m.prefix, "usr");
    assert_eq!(m.id_field, "id");
}

#[test]
fn fields_have_correct_types_and_flags() {
    let m = UserResource::metadata();
    assert_eq!(m.fields.len(), 5);

    let id = m.field("id").unwrap();
    assert_eq!(id.ty, FieldType::PublicId);

    let email = m.field("email").unwrap();
    assert_eq!(email.ty, FieldType::String);
    assert!(email.filterable);
    assert!(email.sortable);

    let created = m.field("created_at").unwrap();
    assert_eq!(created.ty, FieldType::DateTime);
    assert!(created.sortable);

    let status = m.field("status").unwrap();
    assert!(status.filterable);
    assert!(!status.sortable);

    let org = m.field("organization_id").unwrap();
    assert_eq!(org.ty, FieldType::Uuid);
    assert!(org.expandable);
    assert_eq!(org.relation, Some("organization"));
}

#[test]
fn api_resource_consts() {
    assert_eq!(UserResource::OBJECT, "user");
    assert_eq!(UserResource::PREFIX, "usr");
}

#[test]
fn iterator_helpers_work() {
    let m = UserResource::metadata();
    assert_eq!(m.filterable_fields().count(), 3); // email + created_at + status (id not marked filterable)
    assert_eq!(m.sortable_fields().count(), 2);   // email + created_at
    assert_eq!(m.expandable_fields().count(), 1); // organization
}

#[derive(Serialize, CadraResource)]
#[cadra(object = "organization", prefix = "org", name = "organization")]
pub struct OrganizationResource {
    #[cadra(id)]
    pub id: PublicId,
    #[cadra(filterable, sortable)]
    pub name: String,
}

#[test]
fn explicit_name_attribute() {
    let m = OrganizationResource::metadata();
    assert_eq!(m.name, "organization");
    assert_eq!(m.fields.len(), 2);
}
