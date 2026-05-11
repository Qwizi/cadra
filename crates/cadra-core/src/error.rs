//! Error types raised by parsing and validation of incoming queries.

use thiserror::Error;

/// Reasons a raw query string failed to parse into a [`crate::QueryAst`].
#[derive(Debug, Error, PartialEq, Eq)]
pub enum QueryParseError {
    /// Unknown filter operator (e.g. `field[wat]=...`).
    #[error("unknown operator '{op}' on field '{field}'")]
    UnknownOperator {
        /// Field the operator was attached to.
        field: String,
        /// The raw operator token.
        op: String,
    },

    /// `[in]` value did not contain a comma-separated list.
    #[error("malformed `in` value on '{field}'")]
    MalformedIn {
        /// Field the bad value was attached to.
        field: String,
    },

    /// `sort` value contained a malformed term.
    #[error("malformed sort term '{0}'")]
    MalformedSort(String),

    /// `limit` value could not be parsed as a non-negative integer.
    #[error("invalid limit value '{0}'")]
    InvalidLimit(String),

    /// `fields[<resource>]=...` parameter was malformed.
    #[error("malformed fields parameter '{0}'")]
    MalformedFields(String),

    /// Catch-all for parameters in unrecognised shape.
    #[error("malformed parameter '{0}'")]
    Malformed(String),
}

/// Reasons a structurally-valid query failed validation against [`crate::ResourceMetadata`].
#[derive(Debug, Error, PartialEq, Eq)]
pub enum ValidationError {
    /// Filter / sort / expand referenced a field the resource doesn't expose.
    #[error("unknown field '{0}'")]
    UnknownField(String),

    /// Field exists but is not declared `filterable`.
    #[error("field '{0}' is not filterable")]
    FieldNotFilterable(String),

    /// Field exists but is not declared `sortable`.
    #[error("field '{0}' is not sortable")]
    FieldNotSortable(String),

    /// Field exists but is not declared `expandable`.
    #[error("field '{0}' is not expandable")]
    FieldNotExpandable(String),

    /// Operator was structurally valid but cannot be used with this field's type.
    #[error("operator '{op}' is not supported for field '{field}'")]
    UnsupportedOperator {
        /// Field being filtered.
        field: String,
        /// Operator that wasn't allowed for it.
        op: String,
    },

    /// `fields[<resource>]=...` referenced an unknown resource.
    #[error("unknown resource '{0}' in fields selector")]
    UnknownFieldsResource(String),

    /// Cursor pagination request requested a limit above [`crate::pagination::MAX_LIMIT`].
    #[error("limit {got} exceeds maximum {max}")]
    LimitTooLarge {
        /// Limit the client requested.
        got: u32,
        /// Hard maximum.
        max: u32,
    },
}

/// Top-level error type returned by parse + validate operations.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum CadraError {
    /// Failed to parse the raw query string into a structural AST.
    #[error(transparent)]
    Parse(#[from] QueryParseError),

    /// Parsed fine but validation against resource metadata failed.
    #[error(transparent)]
    Validation(#[from] ValidationError),
}
