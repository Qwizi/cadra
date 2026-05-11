//! Cadwyn — Stripe-style API versioning, absorbed into Cadra.
//!
//! Two submodules:
//!
//! - [`core`]: framework-agnostic versioning runtime — `VersionBundle`, `VersionChange`,
//!   `VersionResolver`, request/response migrations, side effects, declarative
//!   `version_change!` macro.
//! - [`integration`]: axum-specific layer/extractor/router built on `core`.
//!
//! End users typically import from [`prelude`] or directly from `integration::prelude`.

#![deny(missing_docs)]
#![warn(rust_2018_idioms)]

pub mod bridge;
pub mod core;
pub mod integration;

pub use bridge::CadraVersionedQuery;

pub use crate::core::{
    change, CadwynError, HeaderResolver, MigrationError, PathResolver, QueryResolver, RequestMigration,
    ResolveError, ResponseMigration, Version, VersionBundle, VersionBundleBuilder, VersionChange,
    VersionFallback, VersionId, VersionResolver,
};

pub use crate::integration::{CadwynConfig, CadwynLayer, CadwynRouter, CadwynService, VersionContext};

/// Common re-exports for downstream users.
pub mod prelude {
    pub use crate::core::{
        change, CadwynError, HeaderResolver, MigrationError, RequestMigration, ResponseMigration, Version,
        VersionBundle, VersionChange, VersionId, VersionResolver,
    };
    pub use crate::integration::prelude::*;
}
