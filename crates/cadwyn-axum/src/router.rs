//! [`CadwynRouter`] — thin ergonomic wrapper around `axum::Router` with [`CadwynLayer`] applied.

use std::sync::Arc;

use axum::routing::MethodRouter;
use axum::Router;
use cadwyn_core::{HeaderResolver, Version, VersionBundle, VersionId, VersionResolver};

use crate::config::CadwynConfig;
use crate::layer::CadwynLayer;

/// Builder for a version-aware axum router.
///
/// ```ignore
/// let app = CadwynRouter::new(bundle.clone())
///     .route("/invoices", post(create_invoice))
///     .build(HeaderResolver::default())
///     .with_state(app_state);
/// ```
pub struct CadwynRouter<S = (), V: VersionId = Version> {
    inner: Router<S>,
    bundle: Arc<VersionBundle<V>>,
    config: CadwynConfig,
}

impl<S, V> CadwynRouter<S, V>
where
    S: Clone + Send + Sync + 'static,
    V: VersionId,
{
    /// Start a new versioned router around the given bundle.
    pub fn new(bundle: Arc<VersionBundle<V>>) -> Self {
        Self { inner: Router::new(), bundle, config: CadwynConfig::default() }
    }

    /// Add a route. Forwarded to [`axum::Router::route`].
    pub fn route(mut self, path: &str, method: MethodRouter<S>) -> Self {
        self.inner = self.inner.route(path, method);
        self
    }

    /// Nest a sub-router. Forwarded to [`axum::Router::nest`].
    pub fn nest(mut self, path: &str, router: Router<S>) -> Self {
        self.inner = self.inner.nest(path, router);
        self
    }

    /// Merge another router. Forwarded to [`axum::Router::merge`].
    pub fn merge<R: Into<Router<S>>>(mut self, other: R) -> Self {
        self.inner = self.inner.merge(other);
        self
    }

    /// Override migration config.
    pub fn with_config(mut self, config: CadwynConfig) -> Self {
        self.config = config;
        self
    }

    /// Finalize. Returns a plain `axum::Router` with [`CadwynLayer`] wrapping every handler
    /// **post-routing**. Suitable for [`HeaderResolver`] and [`cadwyn_core::QueryResolver`]
    /// (neither modifies the URI path).
    ///
    /// For [`cadwyn_core::PathResolver`] (which strips the `/v{date}` prefix), use
    /// [`Self::into_service`] — that wraps the router *pre-routing* so axum's matcher sees
    /// the stripped path.
    pub fn build<R: VersionResolver<V>>(self, resolver: R) -> Router<S> {
        let layer = CadwynLayer::with_resolver(self.bundle, resolver).with_config(self.config);
        self.inner.layer(layer)
    }

    /// Finalize into a Tower service with [`CadwynLayer`] applied **pre-routing**. Use this
    /// when your resolver mutates the URI (e.g. [`cadwyn_core::PathResolver`]).
    ///
    /// To serve with `axum::serve`, wrap the result in a fallback router:
    ///
    /// ```ignore
    /// let svc = CadwynRouter::new(bundle).route("/x", get(h)).into_service(PathResolver::default());
    /// let app = axum::Router::<()>::new().fallback_service(svc);
    /// axum::serve(listener, app).await?;
    /// ```
    pub fn into_service<R: VersionResolver<V>>(
        self,
        resolver: R,
    ) -> crate::service::CadwynService<Router<S>, V, R> {
        use tower::Layer;
        let layer = CadwynLayer::with_resolver(self.bundle, resolver).with_config(self.config);
        layer.layer(self.inner)
    }
}

impl<S> CadwynRouter<S, Version>
where
    S: Clone + Send + Sync + 'static,
{
    /// Finalize using the default [`HeaderResolver`] (`API-Version` header).
    pub fn build_with_default_resolver(self) -> Router<S> {
        self.build(HeaderResolver::<Version>::default())
    }
}
