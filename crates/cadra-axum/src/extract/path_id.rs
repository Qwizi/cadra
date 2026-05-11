//! `PublicIdPath<K>` — extract a path segment, decode as a public ID for `K`.

use std::marker::PhantomData;

use axum::extract::{FromRequestParts, Path};
use cadra_id::{decode_expected, ResourceKind};
use http::request::Parts;
use uuid::Uuid;

use crate::response::ApiError;

/// Decodes the URL path's last `:id`-style segment as a public ID for `K`, then yields
/// the underlying UUID. Mismatched prefixes return 404; structural errors return 400.
pub struct PublicIdPath<K: ResourceKind + Default> {
    /// Decoded UUID.
    pub uuid: Uuid,
    _marker: PhantomData<K>,
}

impl<K: ResourceKind + Default> PublicIdPath<K> {
    /// Borrow the inner UUID.
    pub fn uuid(&self) -> Uuid {
        self.uuid
    }
}

impl<S, K> FromRequestParts<S> for PublicIdPath<K>
where
    S: Send + Sync,
    K: ResourceKind + Default,
{
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let Path(raw): Path<String> = Path::from_request_parts(parts, state)
            .await
            .map_err(|e| ApiError::bad_request("invalid_path", e.to_string()))?;
        let uuid = decode_expected(&raw, K::default()).map_err(ApiError::from)?;
        Ok(Self { uuid, _marker: PhantomData })
    }
}
