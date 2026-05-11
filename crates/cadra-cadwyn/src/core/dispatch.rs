//! Version resolution from request parts.
//!
//! A [`VersionResolver`] inspects incoming request parts (typically headers, URL path, or
//! query string) and returns either the requested version or `None` (signalling the
//! bundle's HEAD should apply).
//!
//! Built-in resolvers: [`HeaderResolver`], [`PathResolver`], [`QueryResolver`].

use std::marker::PhantomData;

use http::header::HeaderName;
use http::request::Parts;
use http::Uri;
use thiserror::Error;

use super::version::VersionId;

/// Error returned by [`VersionResolver::resolve`].
#[derive(Debug, Error)]
pub enum ResolveError {
    /// Version present but could not be parsed.
    #[error("malformed version `{value}`: {detail}")]
    Malformed {
        /// Raw value (truncated to 64 chars).
        value: String,
        /// Parse error detail.
        detail: String,
    },

    /// Required source was not present.
    #[error("missing required version source: {0}")]
    MissingRequired(&'static str),

    /// Header value was not valid UTF-8.
    #[error("header `{0}` contained non-UTF-8 bytes")]
    NonUtf8(&'static str),
}

/// Resolves the API version a request is targeting.
///
/// Implementors may also *mutate* the request parts to strip the version from the URI
/// (path-based or query-based dispatch). The [`VersionResolver::resolve_mut`] method
/// is what the axum layer calls; the default delegates to the read-only
/// [`VersionResolver::resolve`].
pub trait VersionResolver<V: VersionId>: Clone + Send + Sync + 'static {
    /// Inspect request parts (read-only) and return the requested version.
    fn resolve(&self, parts: &Parts) -> Result<Option<V>, ResolveError>;

    /// Mutating variant. Default: delegates to [`Self::resolve`].
    ///
    /// Override when the version source needs to be stripped from the URI (e.g.,
    /// [`PathResolver`] removes the `/v{date}` prefix before routing happens).
    fn resolve_mut(&self, parts: &mut Parts) -> Result<Option<V>, ResolveError> {
        self.resolve(parts)
    }
}

/// What to do when no version header is present.
#[derive(Clone, Debug)]
pub enum VersionFallback<V> {
    /// Use the most recent (HEAD) version. Default.
    Latest,
    /// Pin to a specific version.
    Pinned(V),
    /// Reject with 400.
    Reject,
}

// ─── HeaderResolver ─────────────────────────────────────────────────────────────

/// Header-based resolver. Default header: `API-Version`.
#[derive(Clone, Debug)]
pub struct HeaderResolver<V: VersionId> {
    header: HeaderName,
    require: bool,
    _v: PhantomData<V>,
}

impl<V: VersionId> Default for HeaderResolver<V> {
    fn default() -> Self {
        Self { header: HeaderName::from_static("api-version"), require: false, _v: PhantomData }
    }
}

impl<V: VersionId> HeaderResolver<V> {
    /// New resolver with a custom header name (case-insensitive).
    pub fn with_header(header: HeaderName) -> Self {
        Self { header, require: false, _v: PhantomData }
    }
    /// Reject requests that omit the header.
    pub fn require(mut self) -> Self {
        self.require = true;
        self
    }
}

impl<V: VersionId> VersionResolver<V> for HeaderResolver<V> {
    fn resolve(&self, parts: &Parts) -> Result<Option<V>, ResolveError> {
        match parts.headers.get(&self.header) {
            None if self.require => Err(ResolveError::MissingRequired(static_str(self.header.as_str()))),
            None => Ok(None),
            Some(raw) => {
                let s = raw.to_str().map_err(|_| ResolveError::NonUtf8(static_str(self.header.as_str())))?;
                let v = V::parse(s).map_err(|e| ResolveError::Malformed {
                    value: s.chars().take(64).collect(),
                    detail: e.to_string(),
                })?;
                Ok(Some(v))
            }
        }
    }
}

// ─── PathResolver ───────────────────────────────────────────────────────────────

/// Path-prefix resolver. Matches `/{prefix}{version}/...` (default prefix: `v`) and strips
/// the matched segment from the URI so downstream routing sees the bare path.
///
/// ```ignore
/// // GET /v2026-05-11/invoices  →  version = 2026-05-11, path becomes /invoices
/// let r: PathResolver<chrono::NaiveDate> = PathResolver::default();
/// ```
#[derive(Clone, Debug)]
pub struct PathResolver<V: VersionId> {
    prefix: String,
    require: bool,
    _v: PhantomData<V>,
}

impl<V: VersionId> Default for PathResolver<V> {
    fn default() -> Self {
        Self { prefix: "v".to_owned(), require: false, _v: PhantomData }
    }
}

impl<V: VersionId> PathResolver<V> {
    /// Custom prefix (e.g. `""` for `/2026-05-11/...` with no leading letter).
    pub fn with_prefix(prefix: impl Into<String>) -> Self {
        Self { prefix: prefix.into(), require: false, _v: PhantomData }
    }
    /// Reject requests that don't begin with the version segment.
    pub fn require(mut self) -> Self {
        self.require = true;
        self
    }

    fn split_first_segment<'a>(&self, path: &'a str) -> Option<(&'a str, &'a str)> {
        let trimmed = path.strip_prefix('/').unwrap_or(path);
        let (first, rest) = match trimmed.find('/') {
            Some(i) => (&trimmed[..i], &trimmed[i..]),
            None => (trimmed, ""),
        };
        let version_str = first.strip_prefix(&self.prefix)?;
        Some((version_str, rest))
    }
}

impl<V: VersionId> VersionResolver<V> for PathResolver<V> {
    fn resolve(&self, parts: &Parts) -> Result<Option<V>, ResolveError> {
        let path = parts.uri.path();
        let Some((vstr, _)) = self.split_first_segment(path) else {
            return if self.require {
                Err(ResolveError::MissingRequired("path version segment"))
            } else {
                Ok(None)
            };
        };
        let v = V::parse(vstr).map_err(|e| ResolveError::Malformed {
            value: vstr.chars().take(64).collect(),
            detail: e.to_string(),
        })?;
        Ok(Some(v))
    }

    fn resolve_mut(&self, parts: &mut Parts) -> Result<Option<V>, ResolveError> {
        let path = parts.uri.path().to_owned();
        let Some((vstr, rest)) = self.split_first_segment(&path) else {
            return if self.require {
                Err(ResolveError::MissingRequired("path version segment"))
            } else {
                Ok(None)
            };
        };
        let v = V::parse(vstr).map_err(|e| ResolveError::Malformed {
            value: vstr.chars().take(64).collect(),
            detail: e.to_string(),
        })?;

        let new_path = if rest.is_empty() { "/" } else { rest };
        let new_pq = match parts.uri.query() {
            Some(q) => format!("{new_path}?{q}"),
            None => new_path.to_owned(),
        };
        let mut builder = Uri::builder();
        if let Some(scheme) = parts.uri.scheme() {
            builder = builder.scheme(scheme.clone());
        }
        if let Some(authority) = parts.uri.authority() {
            builder = builder.authority(authority.clone());
        }
        if let Ok(new_uri) = builder.path_and_query(new_pq).build() {
            parts.uri = new_uri;
        }
        Ok(Some(v))
    }
}

// ─── QueryResolver ──────────────────────────────────────────────────────────────

/// Query-parameter resolver. Reads `?<param>=<version>` (default param: `api_version`)
/// and removes that param from the URI so handlers don't see it.
#[derive(Clone, Debug)]
pub struct QueryResolver<V: VersionId> {
    param: String,
    require: bool,
    _v: PhantomData<V>,
}

impl<V: VersionId> Default for QueryResolver<V> {
    fn default() -> Self {
        Self { param: "api_version".to_owned(), require: false, _v: PhantomData }
    }
}

impl<V: VersionId> QueryResolver<V> {
    /// Custom parameter name.
    pub fn with_param(param: impl Into<String>) -> Self {
        Self { param: param.into(), require: false, _v: PhantomData }
    }
    /// Reject requests that omit the parameter.
    pub fn require(mut self) -> Self {
        self.require = true;
        self
    }

    fn extract<'a>(&self, query: &'a str) -> (Option<&'a str>, String) {
        let mut value: Option<&str> = None;
        let mut kept: Vec<&str> = Vec::new();
        for pair in query.split('&').filter(|s| !s.is_empty()) {
            let mut it = pair.splitn(2, '=');
            let k = it.next().unwrap_or("");
            let v = it.next().unwrap_or("");
            if k == self.param {
                value = Some(v);
            } else {
                kept.push(pair);
            }
        }
        (value, kept.join("&"))
    }
}

impl<V: VersionId> VersionResolver<V> for QueryResolver<V> {
    fn resolve(&self, parts: &Parts) -> Result<Option<V>, ResolveError> {
        let query = parts.uri.query().unwrap_or("");
        let (value, _) = self.extract(query);
        match value {
            None if self.require => Err(ResolveError::MissingRequired("api_version query param")),
            None => Ok(None),
            Some(s) => {
                let v = V::parse(s).map_err(|e| ResolveError::Malformed {
                    value: s.chars().take(64).collect(),
                    detail: e.to_string(),
                })?;
                Ok(Some(v))
            }
        }
    }

    fn resolve_mut(&self, parts: &mut Parts) -> Result<Option<V>, ResolveError> {
        let query = parts.uri.query().unwrap_or("").to_owned();
        let (value, remaining) = self.extract(&query);
        let v = match value {
            None if self.require => return Err(ResolveError::MissingRequired("api_version query param")),
            None => return Ok(None),
            Some(s) => V::parse(s).map_err(|e| ResolveError::Malformed {
                value: s.chars().take(64).collect(),
                detail: e.to_string(),
            })?,
        };

        let new_pq = if remaining.is_empty() {
            parts.uri.path().to_owned()
        } else {
            format!("{}?{}", parts.uri.path(), remaining)
        };
        let mut builder = Uri::builder();
        if let Some(scheme) = parts.uri.scheme() {
            builder = builder.scheme(scheme.clone());
        }
        if let Some(authority) = parts.uri.authority() {
            builder = builder.authority(authority.clone());
        }
        if let Ok(new_uri) = builder.path_and_query(new_pq).build() {
            parts.uri = new_uri;
        }
        Ok(Some(v))
    }
}

fn static_str(s: &str) -> &'static str {
    Box::leak(s.to_owned().into_boxed_str())
}

#[cfg(test)]
mod tests {
    use super::*;
    use http::Request;

    fn parts_with_header(name: &'static str, val: &str) -> Parts {
        Request::builder().header(name, val).body(()).unwrap().into_parts().0
    }
    fn parts_with_uri(uri: &str) -> Parts {
        Request::builder().uri(uri).body(()).unwrap().into_parts().0
    }

    // HeaderResolver -----------------------------------------------------------
    #[test]
    fn header_resolver_default() {
        let r: HeaderResolver<chrono::NaiveDate> = HeaderResolver::default();
        let parts = parts_with_header("api-version", "2026-05-11");
        let v = r.resolve(&parts).unwrap().unwrap();
        assert_eq!(v, chrono::NaiveDate::from_ymd_opt(2026, 5, 11).unwrap());
    }

    #[test]
    fn header_resolver_absent_optional() {
        let r: HeaderResolver<chrono::NaiveDate> = HeaderResolver::default();
        let parts = Request::builder().body(()).unwrap().into_parts().0;
        assert!(r.resolve(&parts).unwrap().is_none());
    }

    #[test]
    fn header_resolver_required_missing() {
        let r: HeaderResolver<chrono::NaiveDate> = HeaderResolver::default().require();
        let parts = Request::builder().body(()).unwrap().into_parts().0;
        assert!(matches!(r.resolve(&parts), Err(ResolveError::MissingRequired(_))));
    }

    #[test]
    fn header_resolver_malformed() {
        let r: HeaderResolver<chrono::NaiveDate> = HeaderResolver::default();
        let parts = parts_with_header("api-version", "garbage");
        assert!(matches!(r.resolve(&parts), Err(ResolveError::Malformed { .. })));
    }

    // PathResolver -------------------------------------------------------------
    #[test]
    fn path_resolver_basic() {
        let r: PathResolver<chrono::NaiveDate> = PathResolver::default();
        let parts = parts_with_uri("/v2026-05-11/invoices");
        let v = r.resolve(&parts).unwrap().unwrap();
        assert_eq!(v, chrono::NaiveDate::from_ymd_opt(2026, 5, 11).unwrap());
    }

    #[test]
    fn path_resolver_strips_prefix() {
        let r: PathResolver<chrono::NaiveDate> = PathResolver::default();
        let mut parts = parts_with_uri("/v2026-05-11/invoices/42");
        let v = r.resolve_mut(&mut parts).unwrap().unwrap();
        assert_eq!(v, chrono::NaiveDate::from_ymd_opt(2026, 5, 11).unwrap());
        assert_eq!(parts.uri.path(), "/invoices/42");
    }

    #[test]
    fn path_resolver_preserves_query() {
        let r: PathResolver<chrono::NaiveDate> = PathResolver::default();
        let mut parts = parts_with_uri("/v2026-05-11/invoices?limit=10");
        let _ = r.resolve_mut(&mut parts).unwrap();
        assert_eq!(parts.uri.path(), "/invoices");
        assert_eq!(parts.uri.query(), Some("limit=10"));
    }

    #[test]
    fn path_resolver_no_match_optional() {
        let r: PathResolver<chrono::NaiveDate> = PathResolver::default();
        let parts = parts_with_uri("/invoices");
        assert!(r.resolve(&parts).unwrap().is_none());
    }

    #[test]
    fn path_resolver_custom_prefix_empty() {
        let r: PathResolver<chrono::NaiveDate> = PathResolver::with_prefix("");
        let parts = parts_with_uri("/2026-05-11/invoices");
        let v = r.resolve(&parts).unwrap().unwrap();
        assert_eq!(v, chrono::NaiveDate::from_ymd_opt(2026, 5, 11).unwrap());
    }

    // QueryResolver ------------------------------------------------------------
    #[test]
    fn query_resolver_basic() {
        let r: QueryResolver<chrono::NaiveDate> = QueryResolver::default();
        let parts = parts_with_uri("/invoices?api_version=2026-05-11&limit=10");
        let v = r.resolve(&parts).unwrap().unwrap();
        assert_eq!(v, chrono::NaiveDate::from_ymd_opt(2026, 5, 11).unwrap());
    }

    #[test]
    fn query_resolver_strips_param() {
        let r: QueryResolver<chrono::NaiveDate> = QueryResolver::default();
        let mut parts = parts_with_uri("/invoices?api_version=2026-05-11&limit=10");
        let _ = r.resolve_mut(&mut parts).unwrap();
        assert_eq!(parts.uri.path(), "/invoices");
        assert_eq!(parts.uri.query(), Some("limit=10"));
    }

    #[test]
    fn query_resolver_only_param() {
        let r: QueryResolver<chrono::NaiveDate> = QueryResolver::default();
        let mut parts = parts_with_uri("/invoices?api_version=2026-05-11");
        let _ = r.resolve_mut(&mut parts).unwrap();
        assert_eq!(parts.uri.path(), "/invoices");
        assert_eq!(parts.uri.query(), None);
    }

    #[test]
    fn query_resolver_absent_optional() {
        let r: QueryResolver<chrono::NaiveDate> = QueryResolver::default();
        let parts = parts_with_uri("/invoices");
        assert!(r.resolve(&parts).unwrap().is_none());
    }
}
