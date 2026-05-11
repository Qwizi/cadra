//! The [`VersionChange`] trait — describes one breaking change between two consecutive versions.

use std::any::TypeId;

use http::Method;
use serde_json::Value;

use crate::error::MigrationError;
use crate::migration::{RequestMigration, ResponseMigration};

/// Describes one breaking change between two consecutive API versions.
///
/// Each change knows how to:
/// - migrate a request *forward* (older schema → newer schema)
/// - migrate a response *backward* (newer schema → older schema)
/// - optionally rewrite OpenAPI per version
/// - optionally signal a *side effect* — a behavioral change handlers can branch on
///
/// All methods have sensible defaults so an `impl VersionChange` can be as terse as
/// providing only the methods that actually do something.
pub trait VersionChange: Send + Sync + 'static {
    /// Stable identifier — used in logs and side-effect lookups. Convention: PascalCase.
    fn id(&self) -> &'static str;

    /// Human-readable description for changelogs and OpenAPI extensions.
    fn description(&self) -> &'static str {
        ""
    }

    /// Migrate request data forward (older schema → newer schema). Default: no-op.
    fn migrate_request(&self, _req: &mut RequestMigration<'_>) -> Result<(), MigrationError> {
        Ok(())
    }

    /// Migrate response data backward (newer schema → older schema). Default: no-op.
    fn migrate_response(&self, _resp: &mut ResponseMigration<'_>) -> Result<(), MigrationError> {
        Ok(())
    }

    /// Whether this change applies to the given path + method. Default: applies everywhere.
    ///
    /// Override for endpoint-scoped migrations like `endpoint!("/v1/invoices", [POST], ...)`.
    fn applies_to(&self, _path: &str, _method: &Method) -> bool {
        true
    }

    /// Whether `migrate_response` should run on 4xx/5xx responses. Default: skip errors.
    ///
    /// Mirrors Cadwyn's `migrate_http_errors=True` flag.
    fn migrate_http_errors(&self) -> bool {
        false
    }

    /// Side-effect marker. Return `Some(TypeId::of::<Self>())` to make this change visible
    /// to handlers via `VersionContext::has_change::<Self>()`.
    fn side_effect(&self) -> Option<TypeId> {
        None
    }

    /// Apply this change's transformation to the OpenAPI spec (in backward direction).
    /// Default: no-op. Macros generate this for declarative schema instructions.
    fn openapi_delta(&self, _spec: &mut Value) {}
}
