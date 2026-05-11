//! `CadraEntity` — bridges a SeaORM entity to its Cadra resource metadata.

use cadra_core::ApiResource;
use sea_orm::EntityTrait;

/// Implemented on a SeaORM `Entity` to teach Cadra how to translate field names from
/// the resource's wire format into the entity's columns.
///
/// ```ignore
/// impl CadraEntity for user::Entity {
///     type Resource = UserResource;
///     fn column_for(field: &str) -> Option<Self::Column> {
///         Some(match field {
///             "id" => user::Column::Id,
///             "email" => user::Column::Email,
///             "created_at" => user::Column::CreatedAt,
///             _ => return None,
///         })
///     }
/// }
/// ```
pub trait CadraEntity: EntityTrait {
    /// Cadra resource type whose metadata describes this entity at the API boundary.
    type Resource: ApiResource;

    /// Map a wire-format field name to a column on this entity.
    fn column_for(field: &str) -> Option<Self::Column>;
}
