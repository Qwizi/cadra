//! Implementation of `#[derive(CadraResourceKind)]`.

use std::collections::HashSet;

use proc_macro2::TokenStream;
use quote::quote;
use syn::{parse2, Data, DataEnum, DeriveInput, Fields, LitStr};

pub fn expand(input: TokenStream) -> syn::Result<TokenStream> {
    let input: DeriveInput = parse2(input)?;
    let name = &input.ident;

    let Data::Enum(DataEnum { variants, .. }) = &input.data else {
        return Err(syn::Error::new_spanned(
            &input,
            "CadraResourceKind can only be derived on enums",
        ));
    };

    let mut entries: Vec<(syn::Ident, String, String)> = Vec::with_capacity(variants.len());
    let mut seen_prefixes: HashSet<String> = HashSet::new();
    let mut seen_objects: HashSet<String> = HashSet::new();

    for variant in variants {
        if !matches!(variant.fields, Fields::Unit) {
            return Err(syn::Error::new_spanned(
                &variant.fields,
                "CadraResourceKind variants must be unit variants",
            ));
        }
        let (prefix, object) = parse_variant_attrs(variant)?;
        if prefix.contains('_') {
            return Err(syn::Error::new_spanned(
                variant,
                "prefix must not contain '_' (used as separator in public IDs)",
            ));
        }
        if !seen_prefixes.insert(prefix.clone()) {
            return Err(syn::Error::new_spanned(
                variant,
                format!("duplicate prefix `{prefix}`"),
            ));
        }
        if !seen_objects.insert(object.clone()) {
            return Err(syn::Error::new_spanned(
                variant,
                format!("duplicate object `{object}`"),
            ));
        }
        entries.push((variant.ident.clone(), prefix, object));
    }

    let count = entries.len();
    let prefix_arms = entries.iter().map(|(id, p, _)| quote! { Self::#id => #p });
    let object_arms = entries.iter().map(|(id, _, o)| quote! { Self::#id => #o });
    let from_prefix_arms =
        entries.iter().map(|(id, p, _)| quote! { #p => ::core::option::Option::Some(Self::#id) });
    let all_kinds = entries.iter().map(|(id, _, _)| quote! { Self::#id });

    Ok(quote! {
        impl ::cadra_id::ResourceKind for #name {
            fn prefix(&self) -> &'static str {
                match self {
                    #(#prefix_arms,)*
                }
            }
            fn object(&self) -> &'static str {
                match self {
                    #(#object_arms,)*
                }
            }
        }

        impl #name {
            /// Reverse lookup: find the kind for a given wire-format prefix.
            pub fn from_prefix(prefix: &str) -> ::core::option::Option<Self> {
                match prefix {
                    #(#from_prefix_arms,)*
                    _ => ::core::option::Option::None,
                }
            }

            /// All resource kinds in declaration order.
            pub const ALL_RESOURCE_KINDS: [Self; #count] = [
                #(#all_kinds,)*
            ];
        }
    })
}

fn parse_variant_attrs(variant: &syn::Variant) -> syn::Result<(String, String)> {
    let mut prefix: Option<String> = None;
    let mut object: Option<String> = None;

    for attr in &variant.attrs {
        if !attr.path().is_ident("cadra") {
            continue;
        }
        attr.parse_nested_meta(|meta| {
            if meta.path.is_ident("prefix") {
                let lit: LitStr = meta.value()?.parse()?;
                prefix = Some(lit.value());
            } else if meta.path.is_ident("object") {
                let lit: LitStr = meta.value()?.parse()?;
                object = Some(lit.value());
            } else {
                return Err(meta.error("expected `prefix = \"...\"` or `object = \"...\"`"));
            }
            Ok(())
        })?;
    }

    let prefix = prefix
        .ok_or_else(|| syn::Error::new_spanned(variant, "missing #[cadra(prefix = \"...\")]"))?;
    let object = object
        .ok_or_else(|| syn::Error::new_spanned(variant, "missing #[cadra(object = \"...\")]"))?;
    Ok((prefix, object))
}
