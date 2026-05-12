//! Auto-build the full OpenAPI document from a list of registered resources,
//! and optionally mount it as an axum sub-router in one call.
//!
//! ```ignore
//! use cadra_openapi::SpecBuilder;
//!
//! // No cadwyn:
//! let openapi = SpecBuilder::new("my-api", "0.1.0")
//!     .resource("/users", UserResource::metadata())
//!     .into_router::<AppState>();
//!
//! // With cadwyn — just chain `.versioned(bundle)`. Same final call:
//! let openapi = SpecBuilder::new("my-api", "0.1.0")
//!     .resource("/users", UserResource::metadata())
//!     .versioned(bundle.clone())
//!     .into_router::<AppState>();
//! ```
//!
//! The builder emits:
//! - One `GET <path>` operation per resource with all filter/sort/pagination params.
//! - Shared schema components (`PublicId`, per-resource envelope + list, `ApiError`).
//! - With `.versioned(bundle)`: a single `GET /openapi.json?v=YYYY-MM-DD` endpoint
//!   that backward-migrates the HEAD spec per cadwyn version.
//! - Without `.versioned(...)`: a plain `GET /openapi.json` serving the HEAD spec.

use cadra_core::ResourceMetadata;
use serde_json::{json, Map, Value};

use crate::params::parameter_specs;
use crate::schemas::{schema_specs, ParamSpec};

/// Aggregates resources into a full OpenAPI 3.0.3 document.
pub struct SpecBuilder {
    title: String,
    version: String,
    description: Option<String>,
    resources: Vec<(String, &'static ResourceMetadata)>,
    #[cfg(feature = "versioning")]
    bundle: Option<std::sync::Arc<cadra_cadwyn::VersionBundle>>,
}

impl SpecBuilder {
    /// Begin building a spec with the supplied API title + version.
    pub fn new(title: impl Into<String>, version: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            version: version.into(),
            description: None,
            resources: Vec::new(),
            #[cfg(feature = "versioning")]
            bundle: None,
        }
    }

    /// Build a spec pre-populated with every resource registered through
    /// `#[derive(CadraResource)]` + `#[cadra(path = "...")]`.
    ///
    /// Identical to calling [`Self::new`] then `.resource(path, meta)` for each
    /// registered entry — no manual list needed. Order is unspecified, so don't
    /// rely on insertion order in the resulting spec.
    pub fn auto(title: impl Into<String>, version: impl Into<String>) -> Self {
        let mut s = Self::new(title, version);
        for r in cadra_core::registered() {
            s.resources.push((r.path.to_owned(), r.meta));
        }
        s
    }

    /// Attach a cadwyn [`cadra_cadwyn::VersionBundle`]. Only available with the
    /// `versioning` feature. When set, [`Self::into_router`] mounts a per-version
    /// `GET /openapi.json?v=YYYY-MM-DD` endpoint.
    #[cfg(feature = "versioning")]
    pub fn versioned(mut self, bundle: std::sync::Arc<cadra_cadwyn::VersionBundle>) -> Self {
        self.bundle = Some(bundle);
        self
    }

    /// Set the `info.description` field.
    pub fn description(mut self, text: impl Into<String>) -> Self {
        self.description = Some(text.into());
        self
    }

    /// Register a resource. `path` is the collection URL (e.g. `/users`).
    pub fn resource(mut self, path: impl Into<String>, meta: &'static ResourceMetadata) -> Self {
        self.resources.push((path.into(), meta));
        self
    }

    /// Finalise. Returns the OpenAPI document as `serde_json::Value`.
    pub fn build(self) -> Value {
        let mut paths = Map::new();
        let mut schemas = Map::new();

        for (path, meta) in &self.resources {
            let params: Vec<Value> = parameter_specs(meta).into_iter().map(param_to_json).collect();
            let item_path = format!("{path}/{{id}}");
            let object_cap = capitalize(meta.object);

            paths.insert(
                path.clone(),
                json!({
                    "get": {
                        "summary": format!("List {} objects", meta.object),
                        "parameters": params,
                        "responses": {
                            "200": {
                                "description": "Paginated list",
                                "content": {
                                    "application/json": {
                                        "schema": {
                                            "$ref": format!("#/components/schemas/{object_cap}List"),
                                        },
                                    },
                                },
                            },
                            "400": error_response_ref(),
                        },
                    },
                }),
            );

            paths.insert(
                item_path,
                json!({
                    "get": {
                        "summary": format!("Retrieve a {}", meta.object),
                        "parameters": [{
                            "name": "id",
                            "in": "path",
                            "required": true,
                            "schema": {"$ref": "#/components/schemas/PublicId"},
                        }],
                        "responses": {
                            "200": {
                                "description": "Object",
                                "content": {
                                    "application/json": {
                                        "schema": {
                                            "$ref": format!("#/components/schemas/{object_cap}Envelope"),
                                        },
                                    },
                                },
                            },
                            "404": error_response_ref(),
                        },
                    },
                }),
            );

            for (name, schema) in schema_specs(meta) {
                schemas.insert(name, schema);
            }
        }

        let mut info = Map::new();
        info.insert("title".into(), Value::String(self.title));
        info.insert("version".into(), Value::String(self.version));
        if let Some(d) = self.description {
            info.insert("description".into(), Value::String(d));
        }

        json!({
            "openapi": "3.0.3",
            "info": Value::Object(info),
            "paths": Value::Object(paths),
            "components": { "schemas": Value::Object(schemas) },
        })
    }

    /// Mount the spec as an axum sub-router at `GET /openapi.json`.
    ///
    /// When a [`cadra_cadwyn::VersionBundle`] was attached via [`Self::versioned`],
    /// the endpoint accepts `?v=YYYY-MM-DD` to fetch per-version specs (HEAD when
    /// the query param is omitted). Otherwise the HEAD spec is served directly.
    ///
    /// Consumers never need to pick between two route helpers — the cadwyn / no-cadwyn
    /// branches converge here.
    #[cfg(feature = "axum")]
    pub fn into_router<S>(self) -> ::axum::Router<S>
    where
        S: Clone + Send + Sync + 'static,
    {
        #[cfg(feature = "versioning")]
        let bundle = self.bundle.clone();
        let spec = self.build();
        #[cfg(feature = "versioning")]
        {
            if let Some(b) = bundle {
                return crate::route::routes_versioned::<S>(spec, b);
            }
        }
        crate::route::routes::<S>(spec)
    }
}

fn param_to_json(p: ParamSpec) -> Value {
    let location = match p.location {
        crate::ParamLocation::Query => "query",
        crate::ParamLocation::Path => "path",
        crate::ParamLocation::Header => "header",
    };
    json!({
        "name": p.name,
        "in": location,
        "required": p.required,
        "description": p.description,
        "schema": p.schema,
    })
}

fn error_response_ref() -> Value {
    json!({
        "description": "Error",
        "content": {
            "application/json": {
                "schema": {"$ref": "#/components/schemas/ApiError"},
            },
        },
    })
}

fn capitalize(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(first) => first.to_uppercase().chain(c).collect(),
        None => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cadra_core::{FieldType, ResourceField};

    static FIELDS: &[ResourceField] = &[ResourceField {
        name: "id",
        ty: FieldType::PublicId,
        filterable: true,
        sortable: false,
        expandable: false,
        includable: false,
        relation: None,
    }];
    static META: ResourceMetadata =
        ResourceMetadata { name: "user", object: "user", prefix: "usr", id_field: "id", fields: FIELDS };

    #[test]
    fn builds_minimal_spec() {
        let s = SpecBuilder::new("api", "0.1").resource("/users", &META).build();
        assert_eq!(s["openapi"], "3.0.3");
        assert_eq!(s["info"]["title"], "api");
        assert!(s["paths"]["/users"]["get"].is_object());
        assert!(s["paths"]["/users/{id}"]["get"].is_object());
        assert!(s["components"]["schemas"]["PublicId"].is_object());
        assert!(s["components"]["schemas"]["UserEnvelope"].is_object());
        assert!(s["components"]["schemas"]["UserList"].is_object());
        assert!(s["components"]["schemas"]["ApiError"].is_object());
    }

    #[test]
    fn description_is_emitted() {
        let s = SpecBuilder::new("api", "0.1").description("hello").resource("/u", &META).build();
        assert_eq!(s["info"]["description"], "hello");
    }
}
