//! Validate a [`QueryAst`] against [`ResourceMetadata`].

use crate::error::ValidationError;
use crate::metadata::ResourceMetadata;
use crate::pagination::MAX_LIMIT;

use super::{QueryAst, ValidQueryAst};

impl QueryAst {
    /// Validate the parsed query against the given resource metadata.
    ///
    /// Verifies that every filter / sort / expand / include path is declared by the
    /// resource and bears the corresponding capability flag, that filter operators are
    /// allowed for the field's type, that fields-selectors only target the primary
    /// resource (extending to nested resources is future work), and that the requested
    /// `limit` is within bounds.
    pub fn validate(self, meta: &ResourceMetadata) -> Result<ValidQueryAst, ValidationError> {
        for filter in &self.filters {
            let field = meta
                .field(&filter.field)
                .ok_or_else(|| ValidationError::UnknownField(filter.field.clone()))?;
            if !field.filterable {
                return Err(ValidationError::FieldNotFilterable(filter.field.clone()));
            }
            if !field.supports_op(filter.op) {
                return Err(ValidationError::UnsupportedOperator {
                    field: filter.field.clone(),
                    op: filter.op.to_string(),
                });
            }
        }
        for sort in &self.sort {
            let field =
                meta.field(&sort.field).ok_or_else(|| ValidationError::UnknownField(sort.field.clone()))?;
            if !field.sortable {
                return Err(ValidationError::FieldNotSortable(sort.field.clone()));
            }
        }
        for expand in &self.expand {
            let field =
                meta.field(&expand.0).ok_or_else(|| ValidationError::UnknownField(expand.0.clone()))?;
            if !field.expandable {
                return Err(ValidationError::FieldNotExpandable(expand.0.clone()));
            }
        }
        for include in &self.include {
            let field =
                meta.field(&include.0).ok_or_else(|| ValidationError::UnknownField(include.0.clone()))?;
            if !field.includable && !field.expandable {
                return Err(ValidationError::FieldNotExpandable(include.0.clone()));
            }
        }
        for resource in self.fields.0.keys() {
            // Only the primary resource is recognised at this stage; nested fieldset
            // selectors require knowledge of related resources and will be supported
            // when expand-batching lands.
            if resource != meta.name {
                return Err(ValidationError::UnknownFieldsResource(resource.clone()));
            }
            if let Some(fields) = self.fields.for_resource(resource) {
                for fname in fields {
                    if meta.field(fname).is_none() {
                        return Err(ValidationError::UnknownField(fname.clone()));
                    }
                }
            }
        }
        if let Some(n) = self.page.limit {
            if n > MAX_LIMIT {
                return Err(ValidationError::LimitTooLarge { got: n, max: MAX_LIMIT });
            }
        }
        Ok(ValidQueryAst { inner: self })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::filter::FilterOp;
    use crate::include::{ExpandPath, IncludePath};
    use crate::metadata::{FieldType, ResourceField};
    use crate::pagination::CursorPageRequest;
    use crate::query::parser::parse;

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
            name: "status",
            ty: FieldType::Enum(&["active", "pending"]),
            filterable: true,
            sortable: false,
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

    fn parse_pairs(pairs: &[(&str, &str)]) -> QueryAst {
        parse(pairs.iter().map(|(k, v)| (k.to_string(), v.to_string()))).unwrap()
    }

    #[test]
    fn validates_target_example() {
        let ast = parse_pairs(&[
            ("email[eq]", "a@b.com"),
            ("status[in]", "active,pending"),
            ("sort", "-created_at"),
            ("limit", "20"),
            ("expand[]", "organization"),
        ]);
        let valid = ast.validate(&USER_META).unwrap();
        assert_eq!(valid.ast().filters.len(), 2);
    }

    #[test]
    fn rejects_unknown_filter_field() {
        let ast = parse_pairs(&[("totally_unknown[eq]", "x")]);
        assert!(matches!(ast.validate(&USER_META), Err(ValidationError::UnknownField(_))));
    }

    #[test]
    fn rejects_unsupported_op_for_type() {
        // bool doesn't exist on this resource, so use a known field with bad op:
        let ast = parse_pairs(&[("email[gte]", "abc")]);
        assert!(matches!(ast.validate(&USER_META), Err(ValidationError::UnsupportedOperator { .. })));
    }

    #[test]
    fn rejects_sort_on_nonsortable() {
        let ast = parse_pairs(&[("sort", "id")]);
        assert!(matches!(ast.validate(&USER_META), Err(ValidationError::FieldNotSortable(_))));
    }

    #[test]
    fn rejects_expand_on_nonexpandable() {
        let ast = parse_pairs(&[("expand[]", "email")]);
        assert!(matches!(ast.validate(&USER_META), Err(ValidationError::FieldNotExpandable(_))));
    }

    #[test]
    fn includable_or_expandable_passes_for_include() {
        let mut ast = QueryAst::default();
        ast.include.push(IncludePath("organization".into()));
        ast.validate(&USER_META).unwrap();
    }

    #[test]
    fn rejects_fields_for_unknown_resource() {
        let ast = parse_pairs(&[("fields[orgs]", "name")]);
        assert!(matches!(ast.validate(&USER_META), Err(ValidationError::UnknownFieldsResource(_))));
    }

    #[test]
    fn rejects_fields_for_unknown_field() {
        let ast = parse_pairs(&[("fields[user]", "id,nope")]);
        assert!(matches!(ast.validate(&USER_META), Err(ValidationError::UnknownField(_))));
    }

    #[test]
    fn rejects_limit_too_large() {
        let ast = QueryAst {
            page: CursorPageRequest { limit: Some(MAX_LIMIT + 1), ..Default::default() },
            ..Default::default()
        };
        assert!(matches!(ast.validate(&USER_META), Err(ValidationError::LimitTooLarge { .. })));
    }

    #[test]
    fn known_field_with_supported_op_for_id_filter() {
        let ast = parse_pairs(&[("id[eq]", "usr_0000000000000000000000")]);
        let _ = ast.validate(&USER_META).unwrap();
        // `id` field with `eq` is fine; the public-ID decoding happens at the axum layer.
        let _ = FilterOp::Eq;
        let _ = ExpandPath("ignore".into());
    }
}
