//! Stripe-style response envelopes.
//!
//! Every single-object response is wrapped in [`ApiEnvelope`], every list is wrapped in
//! [`ApiPageEnvelope`]. The `object` field comes from the resource's [`ApiResource::OBJECT`].
//! Both shapes are stable wire types — adding fields is fine, removing them is breaking.

use serde::Serialize;

use crate::metadata::ResourceMetadata;

/// Implemented by every type exposed as a Cadra resource. Provides the metadata + identity
/// hooks the response layer needs to wrap rows in envelopes.
pub trait ApiResource: Serialize {
    /// Compile-time `object` name, e.g. `"user"`.
    const OBJECT: &'static str;

    /// Compile-time public-ID prefix, e.g. `"usr"`.
    const PREFIX: &'static str;

    /// Resource metadata used by validator + OpenAPI generator.
    fn metadata() -> &'static ResourceMetadata;
}

/// Type-level marker that gives a stable `object` string. Implemented by `#[derive(CadraResource)]`.
pub trait ApiObject {
    /// `object` value used in response envelopes.
    const OBJECT: &'static str;
}

impl<T: ApiResource> ApiObject for T {
    const OBJECT: &'static str = T::OBJECT;
}

/// Single-object response envelope.
#[derive(Debug, Clone, Serialize)]
pub struct ApiEnvelope<T: ApiResource> {
    /// Encoded public ID, e.g. `"usr_0000…"`.
    pub id: String,
    /// `object` discriminator from [`ApiResource::OBJECT`].
    pub object: &'static str,
    /// The resource fields, flattened.
    #[serde(flatten)]
    pub data: T,
}

impl<T: ApiResource> ApiEnvelope<T> {
    /// Build an envelope from a resource value and its encoded ID.
    pub fn new(id: String, data: T) -> Self {
        Self { id, object: T::OBJECT, data }
    }
}

/// List response envelope.
///
/// The static `"list"` value is reused across all resource kinds (Stripe-style); per-row
/// envelopes inside `data` retain the resource-specific `object` discriminator.
#[derive(Debug, Clone, Serialize)]
pub struct ApiPageEnvelope<T: ApiResource> {
    /// Always `"list"`.
    pub object: &'static str,
    /// Wrapped rows. Each entry carries its own per-resource envelope.
    pub data: Vec<ApiEnvelope<T>>,
    /// Whether there are more rows after this page in the queried direction.
    pub has_more: bool,
    /// Opaque cursor to fetch the next page, or `None` if this was the last page.
    pub next_cursor: Option<String>,
}

impl<T: ApiResource> ApiPageEnvelope<T> {
    /// Constant returned by `ApiPageEnvelope::OBJECT_NAME` and used at construction time.
    pub const OBJECT_NAME: &'static str = "list";

    /// Build a list envelope.
    pub fn new(rows: Vec<ApiEnvelope<T>>, has_more: bool, next_cursor: Option<String>) -> Self {
        Self { object: Self::OBJECT_NAME, data: rows, has_more, next_cursor }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::metadata::ResourceField;
    use serde::Serialize;

    static USER_FIELDS: &[ResourceField] = &[];
    static USER_META: ResourceMetadata =
        ResourceMetadata { name: "user", object: "user", prefix: "usr", id_field: "id", fields: USER_FIELDS };

    #[derive(Serialize)]
    struct User {
        email: String,
    }

    impl ApiResource for User {
        const OBJECT: &'static str = "user";
        const PREFIX: &'static str = "usr";
        fn metadata() -> &'static ResourceMetadata {
            &USER_META
        }
    }

    #[test]
    fn envelope_serializes_with_object_and_flattened_fields() {
        let env = ApiEnvelope::new("usr_0000000000000000000000".into(), User { email: "a@b.com".into() });
        let json = serde_json::to_value(env).unwrap();
        assert_eq!(json["id"], "usr_0000000000000000000000");
        assert_eq!(json["object"], "user");
        assert_eq!(json["email"], "a@b.com");
    }

    #[test]
    fn page_envelope_serializes() {
        let row = ApiEnvelope::new("usr_0000000000000000000000".into(), User { email: "a@b.com".into() });
        let page = ApiPageEnvelope::new(vec![row], true, Some("cursor-token".into()));
        let json = serde_json::to_value(page).unwrap();
        assert_eq!(json["object"], "list");
        assert!(json["data"].is_array());
        assert_eq!(json["data"][0]["email"], "a@b.com");
        assert_eq!(json["has_more"], true);
        assert_eq!(json["next_cursor"], "cursor-token");
    }

    // Compile-only test: the generic must hold over arbitrary T: ApiResource.
    fn _generic_works<T: ApiResource>(envs: Vec<ApiEnvelope<T>>) -> ApiPageEnvelope<T> {
        ApiPageEnvelope::new(envs, false, None)
    }
}
