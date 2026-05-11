//! Cadwyn bridge — optional API versioning for Cadra.
//!
//! Depends on the sibling [`cadwyn`](https://github.com/Qwizi/cadwyn-rs) workspace.
//! Real integration arrives after the cadra MVP lands; this file documents the design.
//!
//! ## Planned surface
//!
//! - `CadraVersionedQuery<R>` — extractor combining `CadraQuery<R>` + `cadwyn::VersionContext`.
//! - `apply_query_migrations(ctx, ast)` — runs cadwyn forward migrations over query params.
//! - `migrate_envelope(env, ctx)` — runs cadwyn backward migrations over response envelopes.
//! - `openapi::register_per_version(spec, bundle, metadatas)` — per-version OpenAPI deltas.
//!
//! Until then this crate compiles to nothing.

#![warn(rust_2018_idioms)]
