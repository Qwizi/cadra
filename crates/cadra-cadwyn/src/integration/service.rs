//! [`CadwynService`] — the Tower `Service` that performs version dispatch and JSON migration.

use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context, Poll};

use crate::core::{
    CadwynError, RequestMigration, ResponseMigration, Version, VersionBundle, VersionId, VersionResolver,
};
use axum::body::{to_bytes, Body};
use axum::response::Response;
use http::Request;
use serde_json::Value;
use tower::Service;

use super::body::{parse_query, rebuild_uri, should_skip_body};
use super::config::CadwynConfig;
use super::error::render;
use super::extractor::VersionContext;

/// Tower service that wraps an inner axum service with cadwyn versioning.
#[derive(Clone)]
pub struct CadwynService<S, V: VersionId = Version, R: VersionResolver<V> = crate::core::HeaderResolver<V>> {
    pub(crate) inner: S,
    pub(crate) bundle: Arc<VersionBundle<V>>,
    pub(crate) resolver: R,
    pub(crate) config: Arc<CadwynConfig>,
}

impl<S, V, R> Service<Request<Body>> for CadwynService<S, V, R>
where
    S: Service<Request<Body>, Response = Response> + Clone + Send + 'static,
    S::Future: Send + 'static,
    S::Error: Send,
    V: VersionId,
    R: VersionResolver<V>,
{
    type Response = Response;
    type Error = S::Error;
    type Future = Pin<Box<dyn Future<Output = Result<Response, S::Error>> + Send>>;

    fn poll_ready(&mut self, cx: &mut Context<'_>) -> Poll<Result<(), Self::Error>> {
        self.inner.poll_ready(cx)
    }

    fn call(&mut self, req: Request<Body>) -> Self::Future {
        let bundle = self.bundle.clone();
        let resolver = self.resolver.clone();
        let config = self.config.clone();
        let clone = self.inner.clone();
        let mut inner = std::mem::replace(&mut self.inner, clone);

        Box::pin(async move {
            let (mut parts, body) = req.into_parts();

            // 1. resolve version
            let version = match resolver.resolve_mut(&mut parts) {
                Err(e) => return Ok(render(e_to_core(e))),
                Ok(Some(v)) if !bundle.has(&v) => {
                    return Ok(render(CadwynError::UnknownVersion(v.to_string())));
                }
                Ok(Some(v)) => v,
                Ok(None) => bundle.head().clone(),
            };

            // 2. inject context
            let ctx: VersionContext<V> =
                VersionContext::new(version.clone(), bundle.applied_side_effects(&version));
            parts.extensions.insert(ctx);

            // 3. fast path
            if bundle.is_head(&version) {
                return inner.call(Request::from_parts(parts, body)).await;
            }

            // 4. forward-migrate request body (if applicable)
            let migrate_body = !should_skip_body(&parts.headers, &config);
            let resp = if migrate_body {
                let bytes = match to_bytes(body, config.max_buffer_bytes).await {
                    Ok(b) => b,
                    Err(e) => {
                        return Ok(render(CadwynError::MigrationFailed(
                            crate::core::MigrationError::custom(format!("body read failed: {e}")),
                        )));
                    }
                };

                if bytes.is_empty() {
                    // No request body to migrate (e.g. GET/HEAD/DELETE): pass through and
                    // jump straight to response migration.
                    let upstream = inner
                        .call(Request::from_parts(parts, Body::empty()))
                        .await?;
                    return migrate_response(upstream, bundle.as_ref(), &version, config.as_ref())
                        .await;
                }

                let mut value: Value = match serde_json::from_slice(&bytes) {
                    Ok(v) => v,
                    Err(e) => return Ok(render(CadwynError::from(e))),
                };

                let mut headers = parts.headers.clone();
                let mut query = parse_query(parts.uri.query().unwrap_or(""));
                let path = parts.uri.path().to_owned();
                let method = parts.method.clone();

                for change in bundle.forward_chain(&version) {
                    if !change.applies_to(&path, &method) {
                        continue;
                    }
                    let mut m = RequestMigration {
                        body: &mut value,
                        headers: &mut headers,
                        query: &mut query,
                        path: &path,
                        method: &method,
                    };
                    if let Err(e) = change.migrate_request(&mut m) {
                        return Ok(render(CadwynError::from(e)));
                    }
                }

                parts.headers = headers;
                if let Some(new_uri) = rebuild_uri(&parts.uri, &query) {
                    parts.uri = new_uri;
                }

                let new_body_bytes = match serde_json::to_vec(&value) {
                    Ok(b) => b,
                    Err(e) => return Ok(render(CadwynError::from(e))),
                };
                if parts.headers.contains_key(http::header::CONTENT_LENGTH) {
                    parts.headers.insert(http::header::CONTENT_LENGTH, new_body_bytes.len().into());
                }

                inner.call(Request::from_parts(parts, Body::from(new_body_bytes))).await?
            } else {
                inner.call(Request::from_parts(parts, body)).await?
            };

            // 5. backward-migrate response body
            migrate_response(resp, bundle.as_ref(), &version, config.as_ref()).await
        })
    }
}

async fn migrate_response<V: VersionId, E>(
    resp: Response,
    bundle: &VersionBundle<V>,
    version: &V,
    config: &CadwynConfig,
) -> Result<Response, E> {
    let (mut parts, body) = resp.into_parts();

    if should_skip_body(&parts.headers, config) {
        return Ok(Response::from_parts(parts, body));
    }

    let bytes = match to_bytes(body, config.max_buffer_bytes).await {
        Ok(b) => b,
        Err(e) => {
            return Ok(render(CadwynError::MigrationFailed(crate::core::MigrationError::custom(format!(
                "response body read failed: {e}"
            )))));
        }
    };

    let mut value: Value = if bytes.is_empty() {
        Value::Null
    } else {
        match serde_json::from_slice(&bytes) {
            Ok(v) => v,
            Err(_) => {
                // Non-JSON response — pass through unchanged.
                return Ok(Response::from_parts(parts, Body::from(bytes)));
            }
        }
    };

    let is_err = parts.status.is_client_error() || parts.status.is_server_error();

    for change in bundle.backward_chain(version) {
        if is_err && !change.migrate_http_errors() {
            continue;
        }
        let mut m =
            ResponseMigration { body: &mut value, status: &mut parts.status, headers: &mut parts.headers };
        if let Err(e) = change.migrate_response(&mut m) {
            return Ok(render(CadwynError::from(e)));
        }
    }

    let new_bytes = match serde_json::to_vec(&value) {
        Ok(b) => b,
        Err(e) => return Ok(render(CadwynError::from(e))),
    };
    if parts.headers.contains_key(http::header::CONTENT_LENGTH) {
        parts.headers.insert(http::header::CONTENT_LENGTH, new_bytes.len().into());
    }
    Ok(Response::from_parts(parts, Body::from(new_bytes)))
}

// Bridge from dispatch::ResolveError into CadwynError (CadwynError has no From impl by default).
fn e_to_core(e: crate::core::ResolveError) -> CadwynError {
    match e {
        crate::core::ResolveError::Malformed { value, detail } => {
            CadwynError::MalformedHeader { header: "version", detail: format!("`{value}`: {detail}") }
        }
        crate::core::ResolveError::MissingRequired(h) => CadwynError::MissingHeader(h),
        crate::core::ResolveError::NonUtf8(h) => {
            CadwynError::MalformedHeader { header: h, detail: "non-UTF-8 bytes".into() }
        }
    }
}
