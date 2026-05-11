//! Axum integration for Cadra.
//!
//! Provides:
//!
//! - [`CadraQuery<R>`] — extracts a validated query AST from `?foo[bar]=baz` parameters.
//! - [`PublicIdPath<K>`] — extracts a path segment, decoding it as a public ID.
//! - [`PublicIdQuery<K>`] — extracts a query parameter, decoding it as a public ID.
//! - [`CadraJson<T>`] — IntoResponse wrapper that serialises any Serialize value as JSON.
//! - [`ApiError`] — stable error envelope (`{object: "error", code, message, details}`).

#![deny(missing_docs)]
#![warn(rust_2018_idioms)]

pub mod extract;
pub mod prelude;
pub mod response;

pub use extract::{CadraQuery, PublicIdPath, PublicIdQuery};
pub use response::{ApiError, CadraJson};
