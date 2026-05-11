//! Proc-macros for Cadra. **Phase 3** — current state is a stub. Real impl arrives
//! in a later PR. The macros are declared here so the facade crate's re-export compiles.

use proc_macro::TokenStream;

/// Placeholder: `#[derive(CadraResource)]`.
#[proc_macro_derive(CadraResource, attributes(cadra))]
pub fn derive_cadra_resource(_input: TokenStream) -> TokenStream {
    TokenStream::new()
}

/// Placeholder: `#[derive(CadraResourceKind)]`.
#[proc_macro_derive(CadraResourceKind, attributes(cadra))]
pub fn derive_cadra_resource_kind(_input: TokenStream) -> TokenStream {
    TokenStream::new()
}
