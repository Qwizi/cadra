//! [`VersionBundle`] — the central registry of versions and the changes between them.
//!
//! Built once with [`VersionBundle::builder`], frozen, then `Arc`-shared across requests.
//! Forward and backward migration chains are precomputed per known version so lookups
//! during request handling are O(1).

use std::any::TypeId;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use thiserror::Error;

use crate::change::VersionChange;
use crate::side_effect::AppliedSideEffects;
use crate::version::{Version, VersionId};

/// Set of versions + ordered changes between them.
///
/// `HEAD` is implicit — it is the newest version inserted via [`VersionBundleBuilder::version`].
pub struct VersionBundle<V: VersionId = Version> {
    versions: Vec<V>,
    forward: HashMap<V, Vec<Arc<dyn VersionChange>>>,
    backward: HashMap<V, Vec<Arc<dyn VersionChange>>>,
    side_effects: HashMap<V, AppliedSideEffects>,
}

impl<V: VersionId> VersionBundle<V> {
    /// Begin building a bundle.
    pub fn builder() -> VersionBundleBuilder<V> {
        VersionBundleBuilder::default()
    }

    /// Sorted (oldest → newest) list of known versions.
    pub fn versions(&self) -> &[V] {
        &self.versions
    }

    /// The newest version (`HEAD`).
    pub fn head(&self) -> &V {
        self.versions.last().expect("bundle has at least one version")
    }

    /// True if `v` is the HEAD version.
    pub fn is_head(&self, v: &V) -> bool {
        self.head() == v
    }

    /// True if `v` is registered.
    pub fn has(&self, v: &V) -> bool {
        self.versions.contains(v)
    }

    /// Forward chain for requests pinned at `v`: changes to apply in order
    /// to lift their body up to HEAD. Empty when `v == HEAD`.
    pub fn forward_chain(&self, v: &V) -> &[Arc<dyn VersionChange>] {
        self.forward.get(v).map(Vec::as_slice).unwrap_or(&[])
    }

    /// Backward chain for responses targeted at `v`: changes to apply in order
    /// to lower HEAD response back to `v`. Empty when `v == HEAD`.
    pub fn backward_chain(&self, v: &V) -> &[Arc<dyn VersionChange>] {
        self.backward.get(v).map(Vec::as_slice).unwrap_or(&[])
    }

    /// Set of side-effect-bearing changes active at `v`.
    pub fn applied_side_effects(&self, v: &V) -> AppliedSideEffects {
        self.side_effects.get(v).cloned().unwrap_or_default()
    }
}

/// Builder errors.
#[derive(Debug, Error)]
pub enum BundleBuildError {
    /// No versions were registered.
    #[error("bundle must contain at least one version")]
    Empty,

    /// A version was registered twice.
    #[error("duplicate version: {0}")]
    DuplicateVersion(String),

    /// Two version-change items share an identifier.
    #[error("duplicate change id: {0}")]
    DuplicateChangeId(String),
}

/// Builder for [`VersionBundle`]. Versions can be added in any order; they are sorted on `build`.
pub struct VersionBundleBuilder<V: VersionId = Version> {
    entries: Vec<(V, Vec<Arc<dyn VersionChange>>)>,
}

impl<V: VersionId> Default for VersionBundleBuilder<V> {
    fn default() -> Self {
        Self { entries: Vec::new() }
    }
}

impl<V: VersionId> VersionBundleBuilder<V> {
    /// Register a version with the changes introduced *at* that version
    /// (i.e. the changes that the previous version did NOT have).
    ///
    /// Pass an empty iterator for the very first (oldest) version. To list heterogeneous change
    /// types together, wrap each one via [`change`].
    pub fn version<I>(mut self, version: V, changes: I) -> Self
    where
        I: IntoIterator<Item = Arc<dyn VersionChange>>,
    {
        self.entries.push((version, changes.into_iter().collect()));
        self
    }

    /// Finalize. Validates uniqueness and precomputes all migration chains.
    pub fn build(mut self) -> Result<VersionBundle<V>, BundleBuildError> {
        if self.entries.is_empty() {
            return Err(BundleBuildError::Empty);
        }
        self.entries.sort_by(|a, b| a.0.cmp(&b.0));

        // duplicate-version check after sort
        for w in self.entries.windows(2) {
            if w[0].0 == w[1].0 {
                return Err(BundleBuildError::DuplicateVersion(w[0].0.to_string()));
            }
        }

        // duplicate change-id check across the entire bundle
        let mut seen_ids: HashSet<&str> = HashSet::new();
        for (_, changes) in &self.entries {
            for c in changes {
                if !seen_ids.insert(c.id()) {
                    return Err(BundleBuildError::DuplicateChangeId(c.id().to_string()));
                }
            }
        }

        let versions: Vec<V> = self.entries.iter().map(|(v, _)| v.clone()).collect();

        // For version at index i, forward chain = concat(changes introduced at i+1, i+2, ..., HEAD)
        //   in chronological order (oldest-newest), because they describe diffs introduced after i.
        // Backward chain = same list reversed so we walk HEAD → i.
        let n = self.entries.len();
        let mut forward: HashMap<V, Vec<Arc<dyn VersionChange>>> = HashMap::with_capacity(n);
        let mut backward: HashMap<V, Vec<Arc<dyn VersionChange>>> = HashMap::with_capacity(n);

        for i in 0..n {
            let mut fwd = Vec::new();
            for entry in &self.entries[i + 1..] {
                for c in &entry.1 {
                    fwd.push(Arc::clone(c));
                }
            }
            let mut bwd = fwd.clone();
            bwd.reverse();
            forward.insert(self.entries[i].0.clone(), fwd);
            backward.insert(self.entries[i].0.clone(), bwd);
        }

        // Side-effect set at version v = changes with side_effect()==Some(_) NOT in forward_chain(v).
        // Equivalently: changes introduced at versions <= v that bear a side-effect.
        let mut all_side_effects: Vec<TypeId> = Vec::new();
        for (_, changes) in &self.entries {
            for c in changes {
                if let Some(tid) = c.side_effect() {
                    all_side_effects.push(tid);
                }
            }
        }

        let mut side_effects: HashMap<V, AppliedSideEffects> = HashMap::with_capacity(n);
        for i in 0..n {
            let mut active: HashSet<TypeId> = HashSet::new();
            for entry in &self.entries[..=i] {
                for c in &entry.1 {
                    if let Some(tid) = c.side_effect() {
                        active.insert(tid);
                    }
                }
            }
            side_effects.insert(self.entries[i].0.clone(), AppliedSideEffects::from(active));
        }
        let _ = all_side_effects; // kept for future debug introspection

        Ok(VersionBundle { versions, forward, backward, side_effects })
    }
}

/// Convenience: wrap any concrete change as `Arc<dyn VersionChange>` for the builder.
///
/// ```
/// use cadwyn_core::{change, VersionChange};
///
/// struct MyChange;
/// impl VersionChange for MyChange {
///     fn id(&self) -> &'static str { "MyChange" }
/// }
/// let _: std::sync::Arc<dyn VersionChange> = change(MyChange);
/// ```
pub fn change<C: VersionChange>(c: C) -> Arc<dyn VersionChange> {
    Arc::new(c)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::change::VersionChange;
    use chrono::NaiveDate;

    struct A;
    impl VersionChange for A {
        fn id(&self) -> &'static str {
            "A"
        }
    }
    struct B;
    impl VersionChange for B {
        fn id(&self) -> &'static str {
            "B"
        }
    }
    struct C;
    impl VersionChange for C {
        fn id(&self) -> &'static str {
            "C"
        }
    }

    fn d(y: i32, m: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, day).unwrap()
    }

    #[test]
    fn empty_bundle_errors() {
        let r = VersionBundle::<NaiveDate>::builder().build();
        assert!(matches!(r, Err(BundleBuildError::Empty)));
    }

    #[test]
    fn duplicate_version_errors() {
        let r = VersionBundle::<NaiveDate>::builder()
            .version(d(2026, 1, 1), [])
            .version(d(2026, 1, 1), [])
            .build();
        assert!(matches!(r, Err(BundleBuildError::DuplicateVersion(_))));
    }

    #[test]
    fn duplicate_change_id_errors() {
        struct Dup1;
        impl VersionChange for Dup1 {
            fn id(&self) -> &'static str {
                "Same"
            }
        }
        struct Dup2;
        impl VersionChange for Dup2 {
            fn id(&self) -> &'static str {
                "Same"
            }
        }
        let r = VersionBundle::<NaiveDate>::builder()
            .version(d(2026, 1, 1), [change(Dup1)])
            .version(d(2026, 2, 1), [change(Dup2)])
            .build();
        assert!(matches!(r, Err(BundleBuildError::DuplicateChangeId(_))));
    }

    #[test]
    fn chains_in_chronological_order() {
        let b = VersionBundle::<NaiveDate>::builder()
            .version(d(2026, 1, 1), [])
            .version(d(2026, 2, 1), [change(B)])
            .version(d(2026, 3, 1), [change(C)])
            .build()
            .unwrap();

        let fwd: Vec<&str> = b.forward_chain(&d(2026, 1, 1)).iter().map(|c| c.id()).collect();
        assert_eq!(fwd, vec!["B", "C"]);

        let fwd: Vec<&str> = b.forward_chain(&d(2026, 2, 1)).iter().map(|c| c.id()).collect();
        assert_eq!(fwd, vec!["C"]);

        assert!(b.forward_chain(&d(2026, 3, 1)).is_empty());

        let bwd: Vec<&str> = b.backward_chain(&d(2026, 1, 1)).iter().map(|c| c.id()).collect();
        assert_eq!(bwd, vec!["C", "B"]);
    }

    #[test]
    fn mixed_change_types_in_one_version() {
        let b = VersionBundle::<NaiveDate>::builder()
            .version(d(2026, 1, 1), [])
            .version(d(2026, 2, 1), [change(A), change(B), change(C)])
            .build()
            .unwrap();
        let fwd: Vec<&str> = b.forward_chain(&d(2026, 1, 1)).iter().map(|c| c.id()).collect();
        assert_eq!(fwd, vec!["A", "B", "C"]);
    }

    #[test]
    fn head_detection() {
        let b = VersionBundle::<NaiveDate>::builder()
            .version(d(2026, 1, 1), [])
            .version(d(2026, 3, 1), [change(C)])
            .version(d(2026, 2, 1), [change(B)])
            .build()
            .unwrap();
        assert_eq!(b.head(), &d(2026, 3, 1));
        assert!(b.is_head(&d(2026, 3, 1)));
        assert!(!b.is_head(&d(2026, 1, 1)));
    }
}
