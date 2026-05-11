//! Generate per-resource OpenAPI parameter specs from `ResourceMetadata`.

use cadra_core::{FieldType, FilterOp, ResourceMetadata};
use serde_json::{json, Value};

use crate::schemas::ParamSpec;

/// Build the full set of query parameters for a resource:
///
/// - `limit`, `starting_after`, `ending_before`
/// - `sort`
/// - `expand[]`, `include[]`, `fields[<name>]`
/// - one parameter per (filterable field × supported op): `email[eq]`, `created_at[gte]`, etc.
pub fn parameter_specs(meta: &ResourceMetadata) -> Vec<ParamSpec> {
    let mut out: Vec<ParamSpec> = Vec::new();

    out.push(
        ParamSpec::query("limit", json!({"type": "integer", "minimum": 1, "maximum": 100, "default": 20}))
            .with_description("Page size (1–100)"),
    );

    out.push(
        ParamSpec::query("starting_after", json!({"type": "string"}))
            .with_description("Opaque cursor — fetch the page after this anchor."),
    );
    out.push(
        ParamSpec::query("ending_before", json!({"type": "string"}))
            .with_description("Opaque cursor — fetch the page before this anchor."),
    );

    out.push(
        ParamSpec::query("sort", json!({"type": "string"}))
            .with_description("Comma-separated sort terms; prefix with `-` for descending."),
    );

    out.push(
        ParamSpec::query("expand[]", json!({"type": "array", "items": {"type": "string"}}))
            .with_description("Embed related objects inline."),
    );

    out.push(
        ParamSpec::query("include[]", json!({"type": "array", "items": {"type": "string"}}))
            .with_description("Side-load related objects."),
    );

    out.push(
        ParamSpec::query(format!("fields[{}]", meta.name), json!({"type": "string"}))
            .with_description(format!("Comma-separated subset of `{}` fields to include.", meta.name)),
    );

    for field in meta.filterable_fields() {
        let schema = field_type_schema(&field.ty);
        for op in field_ops(field.ty) {
            let name = format!("{}[{}]", field.name, op.as_str());
            out.push(ParamSpec::query(name, schema.clone()).with_description(format!(
                "Filter by `{}` ({}).",
                field.name,
                op.as_str()
            )));
        }
    }
    out
}

/// Operators allowed for a given field type — mirrors [`FieldType::supports_op`].
fn field_ops(ty: FieldType) -> Vec<FilterOp> {
    use FilterOp::*;
    let candidates = [Eq, Ne, Gt, Gte, Lt, Lte, In, Contains];
    candidates.into_iter().filter(|o| ty.supports_op(*o)).collect()
}

/// Map a Cadra `FieldType` to a JSON-Schema fragment.
fn field_type_schema(ty: &FieldType) -> Value {
    match ty {
        FieldType::String => json!({"type": "string"}),
        FieldType::Int => json!({"type": "integer"}),
        FieldType::Float => json!({"type": "number"}),
        FieldType::Bool => json!({"type": "boolean"}),
        FieldType::DateTime => json!({"type": "string", "format": "date-time"}),
        FieldType::Uuid => json!({"type": "string", "format": "uuid"}),
        FieldType::PublicId => json!({"$ref": "#/components/schemas/PublicId"}),
        FieldType::Enum(variants) => json!({"type": "string", "enum": variants}),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cadra_core::ResourceField;

    static FIELDS: &[ResourceField] = &[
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
    ];
    static META: ResourceMetadata =
        ResourceMetadata { name: "user", object: "user", prefix: "usr", id_field: "id", fields: FIELDS };

    #[test]
    fn emits_pagination_and_sort_params() {
        let p = parameter_specs(&META);
        let names: Vec<_> = p.iter().map(|s| s.name.as_str()).collect();
        assert!(names.contains(&"limit"));
        assert!(names.contains(&"starting_after"));
        assert!(names.contains(&"sort"));
        assert!(names.contains(&"fields[user]"));
    }

    #[test]
    fn emits_one_param_per_field_op() {
        let p = parameter_specs(&META);
        let names: Vec<_> = p.iter().map(|s| s.name.as_str()).collect();
        // String type → eq, ne, in, contains
        assert!(names.contains(&"email[eq]"));
        assert!(names.contains(&"email[contains]"));
        // DateTime → eq, ne, gt, gte, lt, lte, in
        assert!(names.contains(&"created_at[gte]"));
        // PublicId → eq, ne, in
        assert!(names.contains(&"id[eq]"));
        // No `email[gte]`
        assert!(!names.contains(&"email[gte]"));
    }
}
