//! Proc-macros for Cadra.
//!
//! - `#[derive(CadraResourceKind)]` on an enum — implements `cadra_id::ResourceKind` plus a
//!   `from_prefix(&str) -> Option<Self>` helper and an `ALL_RESOURCE_KINDS` constant.
//! - `#[derive(CadraResource)]` on a struct — implements `cadra_core::ApiResource` and emits
//!   a static `ResourceMetadata`.

#![deny(missing_docs)]

use proc_macro::TokenStream;

mod resource;
mod resource_kind;

/// Derive `cadra_id::ResourceKind` (+ helpers) for an enum.
///
/// ```ignore
/// use cadra_id::ResourceKind;
/// use cadra_macros::CadraResourceKind;
///
/// #[derive(Copy, Clone, Debug, Eq, PartialEq, CadraResourceKind)]
/// pub enum AppResourceKind {
///     #[cadra(prefix = "usr", object = "user")]
///     User,
///     #[cadra(prefix = "org", object = "organization")]
///     Organization,
/// }
/// ```
#[proc_macro_derive(CadraResourceKind, attributes(cadra))]
pub fn derive_cadra_resource_kind(input: TokenStream) -> TokenStream {
    resource_kind::expand(input.into()).unwrap_or_else(|e| e.to_compile_error()).into()
}

/// Derive `cadra_core::ApiResource` for a struct.
///
/// ```ignore
/// use cadra_macros::CadraResource;
/// use cadra_id::PublicId;
/// use serde::Serialize;
///
/// #[derive(Serialize, CadraResource)]
/// #[cadra(object = "user", prefix = "usr")]
/// pub struct UserResource {
///     #[cadra(id)]
///     pub id: PublicId,
///     #[cadra(filterable, sortable)]
///     pub email: String,
/// }
/// ```
#[proc_macro_derive(CadraResource, attributes(cadra))]
pub fn derive_cadra_resource(input: TokenStream) -> TokenStream {
    resource::expand(input.into()).unwrap_or_else(|e| e.to_compile_error()).into()
}
