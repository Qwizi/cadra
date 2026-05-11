//! [`VersionContext`] — handler-side access to the resolved version and active side-effects.

use crate::core::side_effect::AppliedSideEffects;
use crate::core::{CadwynError, Version, VersionId};
use axum::extract::FromRequestParts;
use http::request::Parts;

use super::error::render;

/// Per-request handle to the resolved API version and the set of side-effect changes
/// active for that version.
///
/// Inserted into request extensions by [`crate::CadwynLayer`]; extracted in handlers via
/// the axum `FromRequestParts` machinery.
///
/// # Example
///
/// ```ignore
/// async fn handler(ctx: VersionContext, Json(payload): Json<HeadModel>) -> Json<HeadModel> {
///     if ctx.has_change::<MyBehavioralChange>() {
///         // new-behavior branch
///     }
///     Json(payload)
/// }
/// ```
#[derive(Clone, Debug)]
pub struct VersionContext<V: VersionId = Version> {
    version: V,
    applied: AppliedSideEffects,
}

impl<V: VersionId> VersionContext<V> {
    /// Construct directly. Normally only the layer does this.
    pub fn new(version: V, applied: AppliedSideEffects) -> Self {
        Self { version, applied }
    }

    /// Version the client requested (after fallback resolution).
    pub fn version(&self) -> &V {
        &self.version
    }

    /// Whether a particular side-effect-bearing change is active for this request.
    pub fn has_change<C: 'static>(&self) -> bool {
        self.applied.has::<C>()
    }
}

impl<S, V> FromRequestParts<S> for VersionContext<V>
where
    S: Send + Sync,
    V: VersionId,
{
    type Rejection = Response;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        parts.extensions.get::<VersionContext<V>>().cloned().ok_or_else(|| render(CadwynError::LayerMissing))
    }
}

// re-export here for cleaner doc paths
use axum::response::Response;
