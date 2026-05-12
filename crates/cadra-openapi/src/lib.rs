//! OpenAPI generation for Cadra.
//!
//! All output flows from [`cadra_core::ResourceMetadata`] — the same metadata used at
//! runtime by the validator. Docs and runtime cannot drift.
//!
//! Backend defaults to `utoipa`. A future `aide` backend can plug in via the same
//! [`backend::OpenApiBackend`] trait.

#![deny(missing_docs)]
#![warn(rust_2018_idioms)]

pub mod backend;
pub mod builder;
pub mod params;
pub mod schemas;

#[cfg(feature = "versioning")]
pub mod versioning;

#[cfg(feature = "axum")]
pub mod route;

pub use backend::OpenApiBackend;
pub use builder::SpecBuilder;
pub use params::parameter_specs;
pub use schemas::{schema_specs, ParamLocation, ParamSpec};
