//! [`CadwynLayer`] — the Tower `Layer` factory that wraps any axum service with cadwyn.

use std::sync::Arc;

use crate::core::{HeaderResolver, Version, VersionBundle, VersionId, VersionResolver};
use tower::Layer;

use super::config::CadwynConfig;
use super::service::CadwynService;

/// Tower [`Layer`] that adds version dispatch + request/response migration to any axum service.
///
/// Build once at startup, share via `Arc`, apply with [`axum::Router::layer`].
#[derive(Clone)]
pub struct CadwynLayer<V: VersionId = Version, R: VersionResolver<V> = HeaderResolver<V>> {
    bundle: Arc<VersionBundle<V>>,
    resolver: R,
    config: Arc<CadwynConfig>,
}

impl<V: VersionId> CadwynLayer<V, HeaderResolver<V>> {
    /// Construct with the default [`HeaderResolver`] (`API-Version` header, optional).
    pub fn new(bundle: Arc<VersionBundle<V>>) -> Self {
        Self { bundle, resolver: HeaderResolver::default(), config: Arc::new(CadwynConfig::default()) }
    }
}

impl<V: VersionId, R: VersionResolver<V>> CadwynLayer<V, R> {
    /// Construct with a custom resolver.
    pub fn with_resolver(bundle: Arc<VersionBundle<V>>, resolver: R) -> Self {
        Self { bundle, resolver, config: Arc::new(CadwynConfig::default()) }
    }

    /// Override the runtime config.
    pub fn with_config(mut self, config: CadwynConfig) -> Self {
        self.config = Arc::new(config);
        self
    }
}

impl<S, V: VersionId, R: VersionResolver<V>> Layer<S> for CadwynLayer<V, R> {
    type Service = CadwynService<S, V, R>;

    fn layer(&self, inner: S) -> Self::Service {
        CadwynService {
            inner,
            bundle: self.bundle.clone(),
            resolver: self.resolver.clone(),
            config: self.config.clone(),
        }
    }
}
