//! Cursor-style pagination request + page result.

use serde::{Deserialize, Serialize};

/// Default page size when the client doesn't specify one.
pub const DEFAULT_LIMIT: u32 = 20;

/// Hard upper bound on `limit`. Validation rejects anything above this.
pub const MAX_LIMIT: u32 = 100;

/// Pagination parameters from the client.
///
/// Mirrors Stripe's API: cursor-based with `starting_after` / `ending_before` and a bounded
/// `limit`. Cursors are opaque base64 payloads — see [`crate::cursor`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CursorPageRequest {
    /// Page size. `None` means use [`DEFAULT_LIMIT`].
    pub limit: Option<u32>,
    /// Anchor cursor for "next" pagination.
    pub starting_after: Option<String>,
    /// Anchor cursor for "previous" pagination.
    pub ending_before: Option<String>,
}

#[allow(clippy::derivable_impls)]
impl Default for CursorPageRequest {
    fn default() -> Self {
        Self { limit: None, starting_after: None, ending_before: None }
    }
}

impl CursorPageRequest {
    /// Effective limit, falling back to [`DEFAULT_LIMIT`].
    pub fn effective_limit(&self) -> u32 {
        self.limit.unwrap_or(DEFAULT_LIMIT)
    }
}

/// A page of results plus pagination metadata, before envelope wrapping.
///
/// SeaORM and other backends build this type; the axum / response layer converts it
/// into a [`crate::ApiPageEnvelope`].
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CursorPage<T> {
    /// Rows on this page.
    pub data: Vec<T>,
    /// Whether there are more rows after this page (in the requested direction).
    pub has_more: bool,
    /// Opaque cursor to fetch the next page, if any.
    pub next_cursor: Option<String>,
}

impl<T> CursorPage<T> {
    /// Empty page constructor.
    pub fn empty() -> Self {
        Self { data: Vec::new(), has_more: false, next_cursor: None }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn effective_limit_uses_default() {
        let p = CursorPageRequest::default();
        assert_eq!(p.effective_limit(), DEFAULT_LIMIT);
    }

    #[test]
    fn effective_limit_uses_explicit() {
        let p = CursorPageRequest { limit: Some(50), ..Default::default() };
        assert_eq!(p.effective_limit(), 50);
    }

    #[test]
    fn empty_constructor() {
        let p: CursorPage<i32> = CursorPage::empty();
        assert!(p.data.is_empty());
        assert!(!p.has_more);
        assert!(p.next_cursor.is_none());
    }
}
