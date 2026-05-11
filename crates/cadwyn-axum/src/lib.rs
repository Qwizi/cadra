//! Axum integration for `cadwyn-rs`.
//!
//! Wraps any `axum::Router` with [`CadwynLayer`] to provide Stripe-style API versioning:
//! the handler sees only HEAD types; requests from older client versions are migrated
//! *forward* before reaching the handler, responses migrated *backward* on the way out.
//!
//! See the [`prelude`] for convenience re-exports.

#![warn(missing_docs)]
#![warn(rust_2018_idioms)]

pub mod body;
pub mod config;
pub mod error;
pub mod extractor;
pub mod layer;
pub mod prelude;
pub mod router;
pub mod service;

pub use config::CadwynConfig;
pub use extractor::VersionContext;
pub use layer::CadwynLayer;
pub use router::CadwynRouter;
pub use service::CadwynService;
