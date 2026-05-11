//! Axum integration — ported from the standalone `cadwyn-axum` crate.

#![allow(missing_docs)]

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
