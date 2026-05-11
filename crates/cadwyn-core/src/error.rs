//! Error types.

use thiserror::Error;

/// Top-level error for the cadwyn pipeline.
///
/// Returned from request resolution and migration; implementations of [`crate::VersionChange`]
/// return [`MigrationError`] which is converted via `From`.
#[derive(Debug, Error)]
pub enum CadwynError {
    /// Client requested a version that the [`crate::VersionBundle`] does not know about.
    #[error("unknown API version: {0}")]
    UnknownVersion(String),

    /// Required header missing from the request.
    #[error("missing required header: {0}")]
    MissingHeader(&'static str),

    /// Header present but not parseable as a [`crate::VersionId`].
    #[error("malformed version header `{header}`: {detail}")]
    MalformedHeader {
        /// Header name.
        header: &'static str,
        /// Parse error detail.
        detail: String,
    },

    /// Request or response body was not valid JSON.
    #[error("body is not valid JSON: {0}")]
    MalformedBody(#[from] serde_json::Error),

    /// One of the version changes failed during migration.
    #[error("migration failed: {0}")]
    MigrationFailed(#[from] MigrationError),

    /// `VersionContext` extractor used without `CadwynLayer` installed upstream.
    #[error("cadwyn layer not installed — VersionContext unavailable")]
    LayerMissing,
}

/// Error returned by [`crate::VersionChange::migrate_request`] / `migrate_response`.
#[derive(Debug, Error)]
pub enum MigrationError {
    /// Expected a JSON object at the path but found something else.
    #[error("expected JSON object at {path}, found {actual}")]
    ExpectedObject {
        /// JSON pointer-ish path or field name being addressed.
        path: String,
        /// Actual JSON type encountered.
        actual: &'static str,
    },

    /// Required field absent during migration.
    #[error("required field missing: {0}")]
    MissingField(String),

    /// Custom message from a user-supplied migration.
    #[error("{0}")]
    Custom(String),
}

impl MigrationError {
    /// Convenience constructor for the common "expected object" case.
    pub fn not_object() -> Self {
        Self::ExpectedObject { path: "$".into(), actual: "non-object" }
    }

    /// Construct a custom error from any displayable type.
    pub fn custom(msg: impl Into<String>) -> Self {
        Self::Custom(msg.into())
    }
}
