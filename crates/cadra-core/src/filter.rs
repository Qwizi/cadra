//! Filter expressions on a resource field.

use std::fmt;
use std::str::FromStr;

use crate::error::QueryParseError;
use crate::value::ScalarValue;

/// A single filter expression: `<field>[<op>]=<value>`.
#[derive(Debug, Clone, PartialEq)]
pub struct FilterExpr {
    /// Resource field this filter targets.
    pub field: String,
    /// Operator applied.
    pub op: FilterOp,
    /// Right-hand side value.
    pub value: ScalarValue,
}

/// Operator used in a filter expression.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FilterOp {
    /// `=` — equality.
    Eq,
    /// `!=` — inequality.
    Ne,
    /// `>` — greater than.
    Gt,
    /// `>=` — greater than or equal.
    Gte,
    /// `<` — less than.
    Lt,
    /// `<=` — less than or equal.
    Lte,
    /// Membership; right-hand side is a comma-separated list.
    In,
    /// Substring match (`LIKE %v%`); strings only.
    Contains,
}

impl FilterOp {
    /// Wire-form name of the operator.
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Eq => "eq",
            Self::Ne => "ne",
            Self::Gt => "gt",
            Self::Gte => "gte",
            Self::Lt => "lt",
            Self::Lte => "lte",
            Self::In => "in",
            Self::Contains => "contains",
        }
    }

    /// Whether the operator's RHS is a comma-separated list of scalars.
    pub const fn is_list(&self) -> bool {
        matches!(self, Self::In)
    }
}

impl fmt::Display for FilterOp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for FilterOp {
    type Err = ();
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(match s {
            "eq" => Self::Eq,
            "ne" => Self::Ne,
            "gt" => Self::Gt,
            "gte" => Self::Gte,
            "lt" => Self::Lt,
            "lte" => Self::Lte,
            "in" => Self::In,
            "contains" => Self::Contains,
            _ => return Err(()),
        })
    }
}

impl FilterExpr {
    /// Build a [`FilterExpr`] from a parsed `<field>[<op>]` key plus raw RHS string.
    pub fn from_raw(field: &str, op_token: &str, raw_value: &str) -> Result<Self, QueryParseError> {
        let op: FilterOp = op_token.parse().map_err(|_| QueryParseError::UnknownOperator {
            field: field.to_owned(),
            op: op_token.to_owned(),
        })?;
        let value = if op.is_list() {
            let items: Vec<ScalarValue> = raw_value.split(',').map(ScalarValue::parse_token).collect();
            if items.is_empty() {
                return Err(QueryParseError::MalformedIn { field: field.to_owned() });
            }
            ScalarValue::List(items)
        } else {
            ScalarValue::parse_token(raw_value)
        };
        Ok(Self { field: field.to_owned(), op, value })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn op_roundtrip_via_str() {
        for op in [
            FilterOp::Eq,
            FilterOp::Ne,
            FilterOp::Gt,
            FilterOp::Gte,
            FilterOp::Lt,
            FilterOp::Lte,
            FilterOp::In,
            FilterOp::Contains,
        ] {
            assert_eq!(op.as_str().parse::<FilterOp>().unwrap(), op);
        }
    }

    #[test]
    fn from_raw_scalar() {
        let f = FilterExpr::from_raw("email", "eq", "a@b.com").unwrap();
        assert_eq!(f.field, "email");
        assert_eq!(f.op, FilterOp::Eq);
        assert_eq!(f.value, ScalarValue::String("a@b.com".into()));
    }

    #[test]
    fn from_raw_in_splits_list() {
        let f = FilterExpr::from_raw("status", "in", "active,pending").unwrap();
        assert_eq!(f.op, FilterOp::In);
        match f.value {
            ScalarValue::List(items) => {
                assert_eq!(items.len(), 2);
                assert_eq!(items[0], ScalarValue::String("active".into()));
                assert_eq!(items[1], ScalarValue::String("pending".into()));
            }
            _ => panic!("expected list"),
        }
    }

    #[test]
    fn unknown_op_rejected() {
        let err = FilterExpr::from_raw("x", "wat", "y").unwrap_err();
        assert!(matches!(err, QueryParseError::UnknownOperator { .. }));
    }
}
