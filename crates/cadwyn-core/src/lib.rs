//! Core types for `cadwyn-rs`: framework-agnostic version graph + migration plumbing.
//!
//! No `axum` dependency — used by `cadwyn-axum` and any future framework adapters.

#![deny(missing_docs)]
#![warn(rust_2018_idioms)]

pub mod bundle;
pub mod change;
pub mod dispatch;
pub mod error;
#[macro_use]
pub mod macros;
pub mod migration;
pub mod ops;
pub mod side_effect;
pub mod version;

pub use bundle::{change, VersionBundle, VersionBundleBuilder};
pub use change::VersionChange;
pub use dispatch::{
    HeaderResolver, PathResolver, QueryResolver, ResolveError, VersionFallback, VersionResolver,
};
pub use error::{CadwynError, MigrationError};
pub use migration::{RequestMigration, ResponseMigration};
pub use version::{Version, VersionId};
