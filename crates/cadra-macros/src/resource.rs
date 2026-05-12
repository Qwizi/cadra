//! Implementation of `#[derive(CadraResource)]`.

use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::{parse2, Data, DataStruct, DeriveInput, Fields, GenericArgument, LitStr, PathArguments, Type};

pub fn expand(input: TokenStream) -> syn::Result<TokenStream> {
    let input: DeriveInput = parse2(input)?;
    let struct_name = &input.ident;

    let Data::Struct(DataStruct { fields: Fields::Named(named), .. }) = &input.data else {
        return Err(syn::Error::new_spanned(
            &input,
            "CadraResource can only be derived on structs with named fields",
        ));
    };

    let StructAttrs { object, prefix, name, path } = parse_struct_attrs(&input)?;

    let mut id_field: Option<String> = None;
    let mut field_entries: Vec<TokenStream> = Vec::with_capacity(named.named.len());

    for field in &named.named {
        let ident = field.ident.as_ref().expect("named struct").to_string();
        let attrs = parse_field_attrs(field)?;
        if attrs.is_id {
            if id_field.is_some() {
                return Err(syn::Error::new_spanned(field, "duplicate #[cadra(id)] field"));
            }
            id_field = Some(attrs.rename.clone().unwrap_or_else(|| ident.clone()));
        }
        let wire = attrs.rename.clone().unwrap_or_else(|| ident.clone());
        let ty = infer_field_type(&field.ty, attrs.is_id);
        let filterable = attrs.filterable;
        let sortable = attrs.sortable;
        let expandable = attrs.expandable;
        let includable = attrs.includable;
        let relation_tokens = match attrs.relation {
            Some(rel) => quote! { ::core::option::Option::Some(#rel) },
            None => quote! { ::core::option::Option::None },
        };
        field_entries.push(quote! {
            ::cadra_core::ResourceField {
                name: #wire,
                ty: ::cadra_core::FieldType::#ty,
                filterable: #filterable,
                sortable: #sortable,
                expandable: #expandable,
                includable: #includable,
                relation: #relation_tokens,
            }
        });
    }

    let id_field = id_field.ok_or_else(|| {
        syn::Error::new_spanned(&input, "CadraResource needs exactly one field annotated #[cadra(id)]")
    })?;

    let meta_const = format_ident!("__CADRA_META_{}", struct_name);
    let fields_const = format_ident!("__CADRA_FIELDS_{}", struct_name);
    let name_str = name.unwrap_or_else(|| struct_name.to_string().to_lowercase());
    let field_count = field_entries.len();

    let registration = match path.as_deref() {
        Some(p) => quote! {
            ::cadra_core::inventory::submit! {
                ::cadra_core::RegisteredResource {
                    path: #p,
                    meta: & #meta_const,
                }
            }
        },
        None => quote! {},
    };

    Ok(quote! {
        #[allow(non_upper_case_globals)]
        const #fields_const: &[::cadra_core::ResourceField; #field_count] = &[
            #(#field_entries),*
        ];

        #[allow(non_upper_case_globals)]
        const #meta_const: ::cadra_core::ResourceMetadata = ::cadra_core::ResourceMetadata {
            name: #name_str,
            object: #object,
            prefix: #prefix,
            id_field: #id_field,
            fields: #fields_const,
        };

        impl ::cadra_core::ApiResource for #struct_name {
            const OBJECT: &'static str = #object;
            const PREFIX: &'static str = #prefix;
            fn metadata() -> &'static ::cadra_core::ResourceMetadata {
                & #meta_const
            }
        }

        #registration
    })
}

struct StructAttrs {
    object: String,
    prefix: String,
    name: Option<String>,
    path: Option<String>,
}

fn parse_struct_attrs(input: &DeriveInput) -> syn::Result<StructAttrs> {
    let mut object: Option<String> = None;
    let mut prefix: Option<String> = None;
    let mut name: Option<String> = None;
    let mut path: Option<String> = None;

    for attr in &input.attrs {
        if !attr.path().is_ident("cadra") {
            continue;
        }
        attr.parse_nested_meta(|meta| {
            if meta.path.is_ident("object") {
                object = Some(meta.value()?.parse::<LitStr>()?.value());
            } else if meta.path.is_ident("prefix") {
                prefix = Some(meta.value()?.parse::<LitStr>()?.value());
            } else if meta.path.is_ident("name") {
                name = Some(meta.value()?.parse::<LitStr>()?.value());
            } else if meta.path.is_ident("path") {
                path = Some(meta.value()?.parse::<LitStr>()?.value());
            } else {
                return Err(meta.error("expected `object`, `prefix`, `name`, or `path`"));
            }
            Ok(())
        })?;
    }

    let object = object.ok_or_else(|| {
        syn::Error::new_spanned(input, "missing #[cadra(object = \"...\", prefix = \"...\")] on struct")
    })?;
    let prefix = prefix
        .ok_or_else(|| syn::Error::new_spanned(input, "missing #[cadra(prefix = \"...\")] on struct"))?;
    if prefix.contains('_') {
        return Err(syn::Error::new_spanned(input, "prefix must not contain '_'"));
    }
    Ok(StructAttrs { object, prefix, name, path })
}

#[derive(Default)]
struct FieldAttrs {
    is_id: bool,
    filterable: bool,
    sortable: bool,
    expandable: bool,
    includable: bool,
    rename: Option<String>,
    relation: Option<String>,
}

fn parse_field_attrs(field: &syn::Field) -> syn::Result<FieldAttrs> {
    let mut out = FieldAttrs::default();
    for attr in &field.attrs {
        if !attr.path().is_ident("cadra") {
            continue;
        }
        attr.parse_nested_meta(|meta| {
            if meta.path.is_ident("id") {
                out.is_id = true;
            } else if meta.path.is_ident("filterable") {
                out.filterable = true;
            } else if meta.path.is_ident("sortable") {
                out.sortable = true;
            } else if meta.path.is_ident("expandable") {
                out.expandable = true;
            } else if meta.path.is_ident("includable") {
                out.includable = true;
            } else if meta.path.is_ident("rename") {
                out.rename = Some(meta.value()?.parse::<LitStr>()?.value());
            } else if meta.path.is_ident("relation") {
                out.relation = Some(meta.value()?.parse::<LitStr>()?.value());
            } else {
                return Err(meta.error("unknown #[cadra(...)] field key"));
            }
            Ok(())
        })?;
    }
    Ok(out)
}

/// Infer a [`cadra_core::FieldType`] variant identifier from a Rust type.
///
/// Looks at the last path segment of the type. Falls back to `String` for unknown types.
fn infer_field_type(ty: &Type, is_id: bool) -> TokenStream {
    let last_segment = match ty {
        Type::Path(p) => p.path.segments.last().map(|s| s.ident.to_string()),
        _ => None,
    };
    if is_id {
        if matches!(last_segment.as_deref(), Some("PublicId")) {
            return quote!(PublicId);
        }
        if matches!(last_segment.as_deref(), Some("Uuid")) {
            return quote!(Uuid);
        }
        return quote!(PublicId);
    }
    match last_segment.as_deref() {
        Some("String" | "str" | "Cow") => quote!(String),
        Some("i8" | "i16" | "i32" | "i64" | "isize" | "u8" | "u16" | "u32" | "u64" | "usize") => quote!(Int),
        Some("f32" | "f64") => quote!(Float),
        Some("bool") => quote!(Bool),
        Some("DateTime") => quote!(DateTime),
        Some("Uuid") => quote!(Uuid),
        Some("PublicId") => quote!(PublicId),
        Some("Option") => {
            if let Type::Path(p) = ty {
                if let Some(seg) = p.path.segments.last() {
                    if let PathArguments::AngleBracketed(args) = &seg.arguments {
                        if let Some(GenericArgument::Type(inner)) = args.args.first() {
                            return infer_field_type(inner, false);
                        }
                    }
                }
            }
            quote!(String)
        }
        _ => quote!(String),
    }
}
