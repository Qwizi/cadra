//! `include[]`, `expand[]` and `fields[<resource>]=...` parameter parsing.

use std::collections::BTreeMap;

use crate::error::QueryParseError;

/// A single path supplied via `include[]=foo.bar`. Currently stored verbatim;
/// nested dot-paths are routed by backend integrations.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct IncludePath(pub String);

/// A single path supplied via `expand[]=foo.bar`. Distinct from include so callers
/// can express "fetch but don't embed" vs "fetch and embed inline".
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ExpandPath(pub String);

/// Per-resource sparse-fieldset map: `fields[users]=id,email` →
/// `{"users" => ["id", "email"]}`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FieldSet(pub BTreeMap<String, Vec<String>>);

impl FieldSet {
    /// Returns the requested field list for a resource, or `None` if no selector was supplied.
    pub fn for_resource(&self, resource: &str) -> Option<&[String]> {
        self.0.get(resource).map(|v| v.as_slice())
    }

    /// Insert or replace the field list for a resource.
    pub fn set(&mut self, resource: &str, fields: Vec<String>) {
        self.0.insert(resource.to_owned(), fields);
    }

    /// Parse a `fields[<resource>]=a,b,c` key + value pair.
    ///
    /// `key` must already be the inner resource name (parameter parsing strips the
    /// `fields[...]` wrapping); `value` is the comma-separated field list.
    pub fn parse_into(&mut self, resource: &str, value: &str) -> Result<(), QueryParseError> {
        if resource.is_empty() {
            return Err(QueryParseError::MalformedFields(format!("fields[]={value}")));
        }
        let fields: Vec<String> =
            value.split(',').map(|s| s.trim()).filter(|s| !s.is_empty()).map(str::to_owned).collect();
        if fields.is_empty() {
            return Err(QueryParseError::MalformedFields(format!("fields[{resource}]={value}")));
        }
        self.set(resource, fields);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fieldset_parses_csv() {
        let mut s = FieldSet::default();
        s.parse_into("users", "id,email,name").unwrap();
        assert_eq!(s.for_resource("users"), Some(&["id".to_owned(), "email".into(), "name".into()][..]));
    }

    #[test]
    fn fieldset_rejects_empty_list() {
        let mut s = FieldSet::default();
        assert!(s.parse_into("users", "").is_err());
    }

    #[test]
    fn fieldset_rejects_empty_resource() {
        let mut s = FieldSet::default();
        assert!(s.parse_into("", "id,email").is_err());
    }

    #[test]
    fn fieldset_trims_whitespace() {
        let mut s = FieldSet::default();
        s.parse_into("users", " id , email ").unwrap();
        assert_eq!(s.for_resource("users"), Some(&["id".to_owned(), "email".into()][..]));
    }
}
