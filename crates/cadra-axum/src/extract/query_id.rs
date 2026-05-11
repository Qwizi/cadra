//! `PublicIdQuery<K>` — extract a specific `?<param>=...` value and decode as a public ID.

use std::marker::PhantomData;

use axum::extract::FromRequestParts;
use cadra_id::{decode_expected, ResourceKind};
use http::request::Parts;
use uuid::Uuid;

use crate::response::ApiError;

/// Reads `?<param>=<public-id>` and yields its UUID. Configurable param via the
/// [`PublicIdQuery::with_param`] builder; defaults to `"id"`.
pub struct PublicIdQuery<K: ResourceKind + Default> {
    /// Decoded UUID.
    pub uuid: Uuid,
    _kind: PhantomData<K>,
}

impl<K: ResourceKind + Default> PublicIdQuery<K> {
    fn decode_from(query: &str, param: &str) -> Result<Self, ApiError> {
        let pairs: Vec<(String, String)> = serde_urlencoded::from_str(query)
            .map_err(|e| ApiError::bad_request("invalid_query", e.to_string()))?;
        let value = pairs
            .into_iter()
            .find_map(|(k, v)| if k == param { Some(v) } else { None })
            .ok_or_else(|| ApiError::bad_request("missing_id", format!("missing `{param}` query parameter")))?;
        let uuid = decode_expected(&value, K::default()).map_err(ApiError::from)?;
        Ok(Self { uuid, _kind: PhantomData })
    }
}

impl<S, K> FromRequestParts<S> for PublicIdQuery<K>
where
    S: Send + Sync,
    K: ResourceKind + Default,
{
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        let q = parts.uri.query().unwrap_or("");
        Self::decode_from(q, "id")
    }
}
