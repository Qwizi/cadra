//! Versioning runtime — ported from the standalone `cadwyn-core` crate.

#![allow(missing_docs)]

pub mod bundle;
mod change; // private to dodge name clash with the `change` fn re-export below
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
