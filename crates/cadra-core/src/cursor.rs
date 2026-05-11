//! Opaque cursor codec.
//!
//! A cursor encodes the sort-key tuple of a row plus a tie-breaker ID (and a direction
//! marker), wrapped as `base64url(serde_json::to_vec(...))`. Clients should treat the
//! returned strings as opaque tokens.

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::value::ScalarValue;

/// Whether the cursor points to the row *after* (next page) or *before* (previous page)
/// the encoded position.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Direction {
    /// `?starting_after=<cursor>`.
    After,
    /// `?ending_before=<cursor>`.
    Before,
}

/// Decoded cursor payload.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CursorPayload {
    /// Schema version; bump when the payload shape changes.
    pub v: u8,
    /// Sort-key tuple captured at encode time; must align with the active sort order.
    pub sort: Vec<ScalarValue>,
    /// Tie-breaker — the public-ID wire string of the row.
    pub id: String,
    /// Direction the consumer should walk from this anchor.
    pub dir: Direction,
}

/// Errors raised by [`decode`].
#[derive(Debug, Error, PartialEq, Eq)]
pub enum CursorError {
    /// Base64 decoding failed.
    #[error("malformed cursor base64: {0}")]
    Base64(String),

    /// JSON deserialisation failed.
    #[error("malformed cursor JSON: {0}")]
    Json(String),

    /// Cursor schema version is newer than this build supports.
    #[error("unsupported cursor version {0}")]
    UnsupportedVersion(u8),
}

/// Schema version emitted by [`encode`].
pub const CURRENT_VERSION: u8 = 1;

/// Encode a cursor payload to its opaque string form.
pub fn encode(p: &CursorPayload) -> String {
    let json = serde_json::to_vec(p).expect("CursorPayload always serialisable");
    URL_SAFE_NO_PAD.encode(json)
}

/// Decode an opaque cursor string back to a [`CursorPayload`].
pub fn decode(s: &str) -> Result<CursorPayload, CursorError> {
    let bytes = URL_SAFE_NO_PAD.decode(s).map_err(|e| CursorError::Base64(e.to_string()))?;
    let p: CursorPayload = serde_json::from_slice(&bytes).map_err(|e| CursorError::Json(e.to_string()))?;
    if p.v > CURRENT_VERSION {
        return Err(CursorError::UnsupportedVersion(p.v));
    }
    Ok(p)
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{TimeZone, Utc};

    #[test]
    fn roundtrip() {
        let p = CursorPayload {
            v: 1,
            sort: vec![
                ScalarValue::DateTime(Utc.with_ymd_and_hms(2026, 5, 11, 10, 0, 0).unwrap()),
                ScalarValue::String("alice@example.com".into()),
            ],
            id: "usr_0000000000000000000000".into(),
            dir: Direction::After,
        };
        let s = encode(&p);
        // base64url payload must not contain '=' / '+' / '/'
        assert!(!s.contains('='));
        assert!(!s.contains('+'));
        assert!(!s.contains('/'));
        let decoded = decode(&s).unwrap();
        assert_eq!(decoded, p);
    }

    #[test]
    fn rejects_malformed_base64() {
        assert!(matches!(decode("not!base64"), Err(CursorError::Base64(_))));
    }

    #[test]
    fn rejects_malformed_json() {
        // Valid base64 of garbage bytes.
        let raw = URL_SAFE_NO_PAD.encode(b"not-json");
        assert!(matches!(decode(&raw), Err(CursorError::Json(_))));
    }

    #[test]
    fn rejects_unsupported_version() {
        let p = CursorPayload { v: 99, sort: vec![], id: "x".into(), dir: Direction::After };
        let s = encode(&p);
        assert!(matches!(decode(&s), Err(CursorError::UnsupportedVersion(99))));
    }
}
