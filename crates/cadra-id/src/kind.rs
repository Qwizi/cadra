//! [`ResourceKind`] trait — describes a kind of resource (e.g. `User`, `Organization`)
//! and supplies the prefix that identifies its public IDs (`usr_…`, `org_…`).

use std::fmt::Debug;

/// Marker for application resource kinds. Each variant of an application's resource enum
/// provides a stable wire-format prefix and an "object" name used in response envelopes.
pub trait ResourceKind: Copy + Eq + Debug + 'static {
    /// Wire-format prefix, e.g. `"usr"`. Must be unique per resource kind.
    fn prefix(&self) -> &'static str;

    /// Display name used in single-object envelopes, e.g. `"user"`.
    fn object(&self) -> &'static str;
}
