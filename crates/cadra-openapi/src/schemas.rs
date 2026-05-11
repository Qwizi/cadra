//! Schema generation: shared shapes (envelopes, error, public-ID format).

use serde_json::{json, Value};

use cadra_core::ResourceMetadata;

/// Where a parameter lives in an HTTP request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParamLocation {
    /// Query string.
    Query,
    /// URL path segment.
    Path,
    /// Header.
    Header,
}

/// Backend-agnostic description of one OpenAPI parameter. Backends translate
/// this into their concrete representation.
#[derive(Debug, Clone)]
pub struct ParamSpec {
    /// Wire-format name (`limit`, `email[eq]`, etc.).
    pub name: String,
    /// Where it appears.
    pub location: ParamLocation,
    /// JSON-Schema-shaped type description (`{"type": "string"}`, etc.).
    pub schema: Value,
    /// Whether the parameter must be present.
    pub required: bool,
    /// Free-form description.
    pub description: Option<String>,
}

impl ParamSpec {
    /// Construct a query parameter with sensible defaults.
    pub fn query(name: impl Into<String>, schema: Value) -> Self {
        Self { name: name.into(), location: ParamLocation::Query, schema, required: false, description: None }
    }

    /// Attach a description.
    pub fn with_description(mut self, text: impl Into<String>) -> Self {
        self.description = Some(text.into());
        self
    }
}

/// Standard envelope, list-envelope, and error-envelope schemas, plus the
/// public-ID format string. Returns `(name, schema)` pairs.
pub fn schema_specs(meta: &ResourceMetadata) -> Vec<(String, Value)> {
    vec![
        (
            "PublicId".into(),
            json!({
                "type": "string",
                "pattern": "^[a-z]+_[0-9A-Za-z]{22}$",
                "example": format!("{}_0000000000000000000000", meta.prefix),
            }),
        ),
        (
            format!("{}Envelope", capitalize(meta.object)),
            json!({
                "type": "object",
                "required": ["id", "object"],
                "properties": {
                    "id":     {"$ref": "#/components/schemas/PublicId"},
                    "object": {"type": "string", "enum": [meta.object]},
                },
            }),
        ),
        (
            format!("{}List", capitalize(meta.object)),
            json!({
                "type": "object",
                "required": ["object", "data", "has_more"],
                "properties": {
                    "object":      {"type": "string", "enum": ["list"]},
                    "data":        {"type": "array", "items": {"$ref": format!("#/components/schemas/{}Envelope", capitalize(meta.object))}},
                    "has_more":    {"type": "boolean"},
                    "next_cursor": {"type": "string", "nullable": true},
                },
            }),
        ),
        (
            "ApiError".into(),
            json!({
                "type": "object",
                "required": ["object", "code", "message"],
                "properties": {
                    "object":  {"type": "string", "enum": ["error"]},
                    "code":    {"type": "string"},
                    "message": {"type": "string"},
                    "details": {"nullable": true},
                },
            }),
        ),
    ]
}

fn capitalize(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(first) => first.to_uppercase().chain(c).collect(),
        None => String::new(),
    }
}
