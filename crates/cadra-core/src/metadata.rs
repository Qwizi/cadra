//! Resource and field metadata used at runtime for validation and at compile time for OpenAPI.

use crate::filter::FilterOp;

/// Compile-time description of a Cadra resource, produced by the `#[derive(CadraResource)]`
/// macro and consumed by validator, OpenAPI generator, and SeaORM adapter.
#[derive(Debug, Clone)]
pub struct ResourceMetadata {
    /// Internal name, used for `fields[<name>]=...` selectors and OpenAPI tags.
    pub name: &'static str,
    /// Human-readable object kind, used in response envelopes. Mirrors [`cadra_id::ResourceKind::object`].
    pub object: &'static str,
    /// Wire-form public-ID prefix. Mirrors [`cadra_id::ResourceKind::prefix`].
    pub prefix: &'static str,
    /// Name of the field that holds the resource ID.
    pub id_field: &'static str,
    /// Declared fields, in source order.
    pub fields: &'static [ResourceField],
}

impl ResourceMetadata {
    /// Look up a field by wire-form name.
    pub fn field(&self, name: &str) -> Option<&ResourceField> {
        self.fields.iter().find(|f| f.name == name)
    }

    /// Iterator over filterable fields.
    pub fn filterable_fields(&self) -> impl Iterator<Item = &ResourceField> {
        self.fields.iter().filter(|f| f.filterable)
    }

    /// Iterator over sortable fields.
    pub fn sortable_fields(&self) -> impl Iterator<Item = &ResourceField> {
        self.fields.iter().filter(|f| f.sortable)
    }

    /// Iterator over expandable fields.
    pub fn expandable_fields(&self) -> impl Iterator<Item = &ResourceField> {
        self.fields.iter().filter(|f| f.expandable)
    }
}

/// Description of one field on a resource.
#[derive(Debug, Clone)]
pub struct ResourceField {
    /// Wire-form name (what clients pass in `?field[op]=value`).
    pub name: &'static str,
    /// Declared type. Drives both value coercion and OpenAPI schema generation.
    pub ty: FieldType,
    /// Whether `?<name>[<op>]=...` is allowed.
    pub filterable: bool,
    /// Whether `?sort=±<name>` is allowed.
    pub sortable: bool,
    /// Whether `?expand[]=<name>` is allowed.
    pub expandable: bool,
    /// Whether `?include[]=<name>` is allowed.
    pub includable: bool,
    /// For expandable fields: name of the related resource (matches `ResourceMetadata::name`).
    pub relation: Option<&'static str>,
}

impl ResourceField {
    /// Whether this field accepts the given filter operator.
    pub fn supports_op(&self, op: FilterOp) -> bool {
        self.ty.supports_op(op)
    }
}

/// Declared logical type of a resource field.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FieldType {
    /// UTF-8 string.
    String,
    /// 64-bit signed integer.
    Int,
    /// 64-bit float.
    Float,
    /// Boolean.
    Bool,
    /// RFC-3339 timestamp (UTC).
    DateTime,
    /// UUID (raw — appears as `Uuid` in the database, decoded from PublicId at the edge).
    Uuid,
    /// Public ID — clients send `"prefix_..."`, decoded to `Uuid` before reaching the backend.
    PublicId,
    /// Enum restricted to the given set of string values.
    Enum(&'static [&'static str]),
}

impl FieldType {
    /// Operator allow-list per field type.
    pub fn supports_op(&self, op: FilterOp) -> bool {
        use FilterOp::*;
        match self {
            FieldType::String => matches!(op, Eq | Ne | In | Contains),
            FieldType::Int | FieldType::Float | FieldType::DateTime => {
                matches!(op, Eq | Ne | Gt | Gte | Lt | Lte | In)
            }
            FieldType::Bool => matches!(op, Eq | Ne),
            FieldType::Uuid | FieldType::PublicId => matches!(op, Eq | Ne | In),
            FieldType::Enum(_) => matches!(op, Eq | Ne | In),
        }
    }
}

/// Metadata about a single relation (used for `expand[]`).
#[derive(Debug, Clone)]
pub struct RelationMetadata {
    /// Name of the field that holds the foreign key.
    pub field: &'static str,
    /// Name of the target resource (matches another `ResourceMetadata::name`).
    pub target: &'static str,
}

#[cfg(test)]
mod tests {
    use super::*;

    static USER_FIELDS: &[ResourceField] = &[
        ResourceField {
            name: "id",
            ty: FieldType::PublicId,
            filterable: true,
            sortable: false,
            expandable: false,
            includable: false,
            relation: None,
        },
        ResourceField {
            name: "email",
            ty: FieldType::String,
            filterable: true,
            sortable: true,
            expandable: false,
            includable: false,
            relation: None,
        },
        ResourceField {
            name: "created_at",
            ty: FieldType::DateTime,
            filterable: true,
            sortable: true,
            expandable: false,
            includable: false,
            relation: None,
        },
        ResourceField {
            name: "organization",
            ty: FieldType::PublicId,
            filterable: false,
            sortable: false,
            expandable: true,
            includable: true,
            relation: Some("organization"),
        },
    ];

    static USER_META: ResourceMetadata =
        ResourceMetadata { name: "user", object: "user", prefix: "usr", id_field: "id", fields: USER_FIELDS };

    #[test]
    fn lookup_field() {
        assert_eq!(USER_META.field("email").unwrap().name, "email");
        assert!(USER_META.field("missing").is_none());
    }

    #[test]
    fn iterator_helpers() {
        assert_eq!(USER_META.filterable_fields().count(), 3);
        assert_eq!(USER_META.sortable_fields().count(), 2);
        assert_eq!(USER_META.expandable_fields().count(), 1);
    }

    #[test]
    fn op_support_per_type() {
        assert!(FieldType::String.supports_op(FilterOp::Contains));
        assert!(!FieldType::Int.supports_op(FilterOp::Contains));
        assert!(FieldType::DateTime.supports_op(FilterOp::Gte));
        assert!(!FieldType::Bool.supports_op(FilterOp::Gt));
    }
}
