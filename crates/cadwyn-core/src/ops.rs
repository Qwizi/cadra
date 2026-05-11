//! Low-level helpers that schema-instruction macros (and hand-written changes) call
//! to manipulate `serde_json::Value` request/response bodies.

use serde_json::Value;

use crate::error::MigrationError;

/// Rename a top-level field of a JSON object. Returns `Ok(true)` if rename happened,
/// `Ok(false)` if `from` was absent (idempotent), `Err` if body is not an object.
pub fn rename_field(body: &mut Value, from: &str, to: &str) -> Result<bool, MigrationError> {
    let obj = body.as_object_mut().ok_or_else(MigrationError::not_object)?;
    if let Some(v) = obj.remove(from) {
        obj.insert(to.to_owned(), v);
        Ok(true)
    } else {
        Ok(false)
    }
}

/// Remove a top-level field from a JSON object. Returns whether the field was present.
pub fn drop_field(body: &mut Value, field: &str) -> Result<bool, MigrationError> {
    let obj = body.as_object_mut().ok_or_else(MigrationError::not_object)?;
    Ok(obj.remove(field).is_some())
}

/// Insert a top-level field with `default` if it is not already present.
pub fn add_field_if_missing(body: &mut Value, field: &str, default: Value) -> Result<bool, MigrationError> {
    let obj = body.as_object_mut().ok_or_else(MigrationError::not_object)?;
    if obj.contains_key(field) {
        Ok(false)
    } else {
        obj.insert(field.to_owned(), default);
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn rename_present() {
        let mut v = json!({"a": 1, "b": 2});
        assert!(rename_field(&mut v, "a", "x").unwrap());
        assert_eq!(v, json!({"x": 1, "b": 2}));
    }

    #[test]
    fn rename_absent_is_noop() {
        let mut v = json!({"b": 2});
        assert!(!rename_field(&mut v, "a", "x").unwrap());
        assert_eq!(v, json!({"b": 2}));
    }

    #[test]
    fn rename_non_object_errors() {
        let mut v = json!([1, 2, 3]);
        assert!(rename_field(&mut v, "a", "x").is_err());
    }

    #[test]
    fn drop_present() {
        let mut v = json!({"a": 1});
        assert!(drop_field(&mut v, "a").unwrap());
        assert_eq!(v, json!({}));
    }

    #[test]
    fn add_if_missing_inserts() {
        let mut v = json!({});
        assert!(add_field_if_missing(&mut v, "a", json!(0)).unwrap());
        assert_eq!(v, json!({"a": 0}));
    }

    #[test]
    fn add_if_missing_preserves_existing() {
        let mut v = json!({"a": 7});
        assert!(!add_field_if_missing(&mut v, "a", json!(0)).unwrap());
        assert_eq!(v, json!({"a": 7}));
    }
}
