//! Compile-time collected registry of resources.
//!
//! `#[derive(CadraResource)]` with a `#[cadra(path = "/users")]` attribute submits
//! an entry to the [`inventory`] collection below. Consumers (e.g. `cadra-openapi`'s
//! `SpecBuilder`) can iterate the registry to auto-mount everything without naming
//! resources twice.

use crate::metadata::ResourceMetadata;

/// One registered resource: the API path it lives at + its metadata.
pub struct RegisteredResource {
    /// Collection URL (e.g. `/users`). Used to derive both `<path>` and `<path>/{id}`
    /// OpenAPI operations.
    pub path: &'static str,
    /// Resource metadata produced by the derive.
    pub meta: &'static ResourceMetadata,
}

inventory::collect!(RegisteredResource);

/// Iterate every resource that has been registered into the global collection.
///
/// Order is unspecified.
pub fn registered() -> impl Iterator<Item = &'static RegisteredResource> {
    inventory::iter::<RegisteredResource>.into_iter()
}
