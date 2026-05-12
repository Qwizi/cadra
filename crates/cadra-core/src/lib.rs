//! `cadra-core` — query AST, metadata, envelopes, and cursor codec for Cadra.
//!
//! Two layers worth knowing about:
//!
//! - **[`QueryAst`]** — produced by the query parser from raw `?foo[bar]=baz` pairs.
//!   Carries no knowledge of any specific resource.
//! - **[`ValidQueryAst`]** — produced by [`QueryAst::validate`] against a
//!   [`ResourceMetadata`]. Backend integrations (e.g. `cadra-seaorm`) only accept this
//!   type, so unvalidated input cannot reach the database.
//!
//! Response shapes — [`ApiEnvelope`] for single objects, [`ApiPageEnvelope`] for lists —
//! are stable wire types and follow Stripe's conventions.

#![deny(missing_docs)]
#![warn(rust_2018_idioms)]

pub mod cursor;
pub mod envelope;
pub mod error;
pub mod filter;
pub mod include;
pub mod metadata;
pub mod pagination;
pub mod query;
pub mod registry;
pub mod sort;
pub mod value;

pub use cursor::{CursorError, CursorPayload, Direction};
pub use envelope::{ApiEnvelope, ApiObject, ApiPageEnvelope, ApiResource};
pub use error::{CadraError, QueryParseError, ValidationError};
pub use filter::{FilterExpr, FilterOp};
pub use include::{ExpandPath, FieldSet, IncludePath};
pub use metadata::{FieldType, RelationMetadata, ResourceField, ResourceMetadata};
pub use pagination::{CursorPage, CursorPageRequest, DEFAULT_LIMIT, MAX_LIMIT};
pub use query::{parser::parse as parse_query, QueryAst, ValidQueryAst};
pub use registry::{registered, RegisteredResource};
pub use sort::{SortDir, SortExpr};
pub use value::ScalarValue;

/// Re-export so derive macros can write `::cadra_core::inventory::submit!` without
/// forcing downstream crates to depend on `inventory` directly.
pub use inventory;
