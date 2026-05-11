//! Mutable views over request/response data passed to each [`crate::VersionChange`].

use std::collections::HashMap;

use http::{HeaderMap, Method, StatusCode};
use serde_json::Value;

/// Mutable view of a request being migrated *forward* from a client's version toward HEAD.
///
/// Each [`crate::VersionChange`] in the forward chain receives this and may rewrite the body,
/// headers, query parameters, etc. The path and method are read-only — routing has already
/// happened before migrations run.
pub struct RequestMigration<'a> {
    /// JSON request body. `Value::Null` if the request had no body or non-JSON content.
    pub body: &'a mut Value,
    /// Request headers.
    pub headers: &'a mut HeaderMap,
    /// Parsed query string.
    pub query: &'a mut HashMap<String, String>,
    /// Request path (read-only).
    pub path: &'a str,
    /// HTTP method (read-only).
    pub method: &'a Method,
}

/// Mutable view of a response being migrated *backward* from HEAD toward a client's version.
pub struct ResponseMigration<'a> {
    /// JSON response body.
    pub body: &'a mut Value,
    /// Response status code.
    pub status: &'a mut StatusCode,
    /// Response headers.
    pub headers: &'a mut HeaderMap,
}
