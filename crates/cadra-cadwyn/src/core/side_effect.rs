//! Side-effect machinery — exposes the set of `TypeId`s of side-effect changes
//! applied at a given client version.

use std::any::TypeId;
use std::collections::HashSet;
use std::sync::Arc;

/// Set of side-effect changes whose behavior is active for a particular request version.
///
/// Constructed by [`crate::VersionBundle`] and surfaced to handlers via the axum
/// `VersionContext` extractor (in `cadwyn-axum`).
#[derive(Clone, Debug, Default)]
pub struct AppliedSideEffects(pub(crate) Arc<HashSet<TypeId>>);

impl AppliedSideEffects {
    /// Check whether a given side-effect change is active.
    pub fn has<C: 'static>(&self) -> bool {
        self.0.contains(&TypeId::of::<C>())
    }

    /// Number of active side-effects.
    pub fn len(&self) -> usize {
        self.0.len()
    }

    /// Whether the applied set is empty.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

impl From<HashSet<TypeId>> for AppliedSideEffects {
    fn from(set: HashSet<TypeId>) -> Self {
        Self(Arc::new(set))
    }
}
