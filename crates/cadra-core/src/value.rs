//! Typed filter values.
//!
//! [`ScalarValue`] is the union of literal values that can appear on the right-hand side
//! of a filter expression. The query parser produces values of these types from the raw
//! query string; the validator coerces them to the field's declared [`crate::metadata::FieldType`]
//! and rejects mismatches with a clear error.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Typed scalar value used in filter expressions.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]

pub enum ScalarValue {
    /// SQL NULL — used for `field[eq]=null` style filters.
    Null,
    /// Boolean literal.
    Bool(bool),
    /// Signed 64-bit integer.
    Int(i64),
    /// 64-bit float.
    Float(f64),
    /// String literal.
    String(String),
    /// ISO-8601 / RFC-3339 timestamp.
    DateTime(DateTime<Utc>),
    /// Raw UUID — used internally after decoding public IDs.
    Uuid(Uuid),
    /// List of scalars — used by the `in` operator.
    List(Vec<ScalarValue>),
}

impl ScalarValue {
    /// Try to parse a single token from a query string into the most-specific scalar type.
    ///
    /// Resolution order:
    /// 1. `"null"` → [`ScalarValue::Null`]
    /// 2. `"true"` / `"false"` → [`ScalarValue::Bool`]
    /// 3. integer that fits in `i64` → [`ScalarValue::Int`]
    /// 4. float → [`ScalarValue::Float`]
    /// 5. RFC-3339 timestamp → [`ScalarValue::DateTime`]
    /// 6. UUID → [`ScalarValue::Uuid`]
    /// 7. anything else → [`ScalarValue::String`]
    pub fn parse_token(raw: &str) -> Self {
        let t = raw.trim();
        if t.eq_ignore_ascii_case("null") {
            return Self::Null;
        }
        if t.eq_ignore_ascii_case("true") {
            return Self::Bool(true);
        }
        if t.eq_ignore_ascii_case("false") {
            return Self::Bool(false);
        }
        if let Ok(i) = t.parse::<i64>() {
            return Self::Int(i);
        }
        if let Ok(f) = t.parse::<f64>() {
            if f.is_finite() {
                return Self::Float(f);
            }
        }
        if let Ok(dt) = DateTime::parse_from_rfc3339(t) {
            return Self::DateTime(dt.with_timezone(&Utc));
        }
        if let Ok(u) = Uuid::parse_str(t) {
            return Self::Uuid(u);
        }
        Self::String(t.to_owned())
    }

    /// Best-effort string form, used by error messages.
    pub fn type_name(&self) -> &'static str {
        match self {
            Self::Null => "null",
            Self::Bool(_) => "bool",
            Self::Int(_) => "int",
            Self::Float(_) => "float",
            Self::String(_) => "string",
            Self::DateTime(_) => "datetime",
            Self::Uuid(_) => "uuid",
            Self::List(_) => "list",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_null() {
        assert_eq!(ScalarValue::parse_token("null"), ScalarValue::Null);
        assert_eq!(ScalarValue::parse_token("NULL"), ScalarValue::Null);
    }

    #[test]
    fn parses_bools() {
        assert_eq!(ScalarValue::parse_token("true"), ScalarValue::Bool(true));
        assert_eq!(ScalarValue::parse_token("False"), ScalarValue::Bool(false));
    }

    #[test]
    fn parses_int_before_float() {
        assert_eq!(ScalarValue::parse_token("42"), ScalarValue::Int(42));
        assert_eq!(ScalarValue::parse_token("2.5"), ScalarValue::Float(2.5));
    }

    #[test]
    fn parses_datetime_rfc3339() {
        let v = ScalarValue::parse_token("2026-05-11T10:00:00Z");
        assert!(matches!(v, ScalarValue::DateTime(_)));
    }

    #[test]
    fn parses_uuid() {
        let u = Uuid::new_v4();
        assert_eq!(ScalarValue::parse_token(&u.to_string()), ScalarValue::Uuid(u));
    }

    #[test]
    fn falls_back_to_string() {
        assert_eq!(ScalarValue::parse_token("hello world"), ScalarValue::String("hello world".into()));
    }

    #[test]
    fn rejects_non_finite_float() {
        // `inf` parses as f64 but isn't finite — fall through to UUID/string.
        let v = ScalarValue::parse_token("inf");
        assert_eq!(v, ScalarValue::String("inf".into()));
    }
}
