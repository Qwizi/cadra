//! Bridge between Cadra primitives and the versioning runtime.
//!
//! [`CadraVersionedQuery<R>`] is a Cadra extractor that, when wrapped behind a
//! [`crate::CadwynLayer`], hands the handler a parsed + validated query AST AND the
//! version context the request resolved to.
//!
//! Per-parameter query migrations (e.g. renaming `expand[]=user` to `expand[]=account`
//! between versions) require `VersionChange` to expose a `migrate_query` hook — TBD
//! once a concrete need lands. For now the extractor parses pairs as-is and surfaces the
//! version so handlers can branch on `ctx.has_change::<X>()`.

use std::marker::PhantomData;

use axum::extract::FromRequestParts;
use cadra_axum::ApiError;
use cadra_core::{parse_query, ApiResource, ValidQueryAst};
use http::request::Parts;

use crate::core::Version;
use crate::integration::extractor::VersionContext;

/// Combined extractor: parses Cadra query parameters AND captures the cadwyn
/// version the request resolved to.
pub struct CadraVersionedQuery<R: ApiResource> {
    /// Validated query AST.
    pub ast: ValidQueryAst,
    /// Resolved API version.
    pub version: Version,
    _marker: PhantomData<R>,
}

impl<R: ApiResource> CadraVersionedQuery<R> {
    /// Borrow the validated AST.
    pub fn ast(&self) -> &ValidQueryAst {
        &self.ast
    }
    /// Resolved version.
    pub fn version(&self) -> &Version {
        &self.version
    }
}

impl<S, R> FromRequestParts<S> for CadraVersionedQuery<R>
where
    S: Send + Sync,
    R: ApiResource,
{
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let ctx = VersionContext::<Version>::from_request_parts(parts, state)
            .await
            .map_err(|_resp| ApiError::internal("CadwynLayer is not installed upstream"))?;

        let raw = parts.uri.query().unwrap_or("");
        let pairs: Vec<(String, String)> = serde_urlencoded::from_str(raw)
            .map_err(|e| ApiError::bad_request("invalid_query", e.to_string()))?;
        let ast = parse_query(pairs).map_err(ApiError::from)?;
        let valid = ast.validate(R::metadata()).map_err(ApiError::from)?;

        Ok(Self { ast: valid, version: *ctx.version(), _marker: PhantomData })
    }
}
