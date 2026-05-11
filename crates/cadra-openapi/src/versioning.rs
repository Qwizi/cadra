//! Per-version OpenAPI generation — pulls in `cadra-cadwyn` when the `versioning`
//! feature is enabled.
//!
//! Walks the bundle's backward chain for each registered version, running
//! `VersionChange::openapi_delta(&mut Value)` to derive a per-version spec from HEAD.

#![cfg(feature = "versioning")]

use std::collections::HashMap;
use std::sync::Arc;

use cadra_cadwyn::{Version, VersionBundle, VersionId};
use serde::Serialize;
use serde_json::Value;

/// Pre-computed OpenAPI documents, one per known version.
#[derive(Clone)]
pub struct OpenApiPerVersion<V: VersionId = Version> {
    by_version: Arc<HashMap<V, Arc<Value>>>,
}

impl<V: VersionId> OpenApiPerVersion<V> {
    /// Build the per-version map from a HEAD `head_spec`.
    pub fn build<H: Serialize>(head_spec: &H, bundle: &VersionBundle<V>) -> Self {
        let head_value = serde_json::to_value(head_spec).expect("OpenAPI spec must serialise");
        let mut by_version: HashMap<V, Arc<Value>> = HashMap::new();
        for v in bundle.versions() {
            let mut spec = head_value.clone();
            for change in bundle.backward_chain(v) {
                change.openapi_delta(&mut spec);
            }
            by_version.insert(v.clone(), Arc::new(spec));
        }
        Self { by_version: Arc::new(by_version) }
    }

    /// Look up the spec for a given version.
    pub fn for_version(&self, v: &V) -> Option<Arc<Value>> {
        self.by_version.get(v).cloned()
    }
}
