//! Proc-macros for `cadwyn-rs`. Phase 2 — stubs.
//!
//! Public attribute/function macros:
//! - `#[version_change]` — wrap a module into an `impl VersionChange`.
//! - `schema!()` — declarative schema instructions.
//! - `endpoint!()` — endpoint-scoped migrations.

use proc_macro::TokenStream;

/// Placeholder. Real impl in Phase 2.
#[proc_macro_attribute]
pub fn version_change(_attr: TokenStream, item: TokenStream) -> TokenStream {
    item
}

/// Placeholder. Real impl in Phase 2.
#[proc_macro]
pub fn schema(_input: TokenStream) -> TokenStream {
    TokenStream::new()
}

/// Placeholder. Real impl in Phase 2.
#[proc_macro]
pub fn endpoint(_input: TokenStream) -> TokenStream {
    TokenStream::new()
}
