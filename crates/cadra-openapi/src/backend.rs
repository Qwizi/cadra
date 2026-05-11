//! Backend abstraction so multiple OpenAPI libraries can plug in.

use crate::schemas::ParamSpec;
use cadra_core::ResourceMetadata;

/// Implemented by an OpenAPI backend (e.g. utoipa, aide). MVP only ships utoipa.
pub trait OpenApiBackend {
    /// Backend's OpenAPI document type.
    type Spec;

    /// Append per-resource query parameters to a spec.
    fn add_resource_parameters(&self, spec: &mut Self::Spec, meta: &ResourceMetadata, params: &[ParamSpec]);
}
