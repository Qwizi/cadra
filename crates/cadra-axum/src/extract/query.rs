//! `CadraQuery<R>` — extract + validate a query string for a resource.

use std::marker::PhantomData;

use axum::extract::FromRequestParts;
use cadra_core::{parse_query, ApiResource, ValidQueryAst};
use http::request::Parts;

use crate::response::ApiError;

/// Extracts the request's `?...` query string, parses it, and validates it against
/// `R::metadata()`. Yields a [`ValidQueryAst`] ready for backend translation.
///
/// On any failure (malformed string, unknown filter, unsupported operator, limit too large)
/// the request is rejected with a 400 [`ApiError`] in the stable JSON envelope shape.
pub struct CadraQuery<R: ApiResource> {
    /// Validated query AST.
    pub ast: ValidQueryAst,
    _marker: PhantomData<R>,
}

impl<R: ApiResource> CadraQuery<R> {
    /// Borrow the validated AST.
    pub fn ast(&self) -> &ValidQueryAst {
        &self.ast
    }

    /// Consume the wrapper and yield the AST.
    pub fn into_ast(self) -> ValidQueryAst {
        self.ast
    }
}

impl<S, R> FromRequestParts<S> for CadraQuery<R>
where
    S: Send + Sync,
    R: ApiResource,
{
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        let raw = parts.uri.query().unwrap_or("");
        let pairs: Vec<(String, String)> = serde_urlencoded::from_str(raw)
            .map_err(|e| ApiError::bad_request("invalid_query", e.to_string()))?;
        let ast = parse_query(pairs).map_err(ApiError::from)?;
        let valid = ast.validate(R::metadata()).map_err(ApiError::from)?;
        Ok(Self { ast: valid, _marker: PhantomData })
    }
}
