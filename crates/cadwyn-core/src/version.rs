//! Version identifier trait + default `NaiveDate` impl.

use std::fmt::{Debug, Display};
use std::hash::Hash;

/// Default version type — `chrono::NaiveDate` (Stripe-style date versions like `2026-05-11`).
pub type Version = chrono::NaiveDate;

/// Trait for types that can identify an API version.
///
/// Must be totally ordered (oldest → newest), hashable, cloneable, parseable from a header value,
/// and displayable for error messages and OpenAPI specs.
pub trait VersionId: Clone + Eq + Ord + Hash + Debug + Display + Send + Sync + 'static {
    /// Error returned by [`VersionId::parse`].
    type ParseErr: Display + Send + Sync + 'static;

    /// Parse a version from its string representation (typically the header value).
    fn parse(s: &str) -> Result<Self, Self::ParseErr>;
}

impl VersionId for chrono::NaiveDate {
    type ParseErr = chrono::ParseError;

    fn parse(s: &str) -> Result<Self, Self::ParseErr> {
        chrono::NaiveDate::parse_from_str(s.trim(), "%Y-%m-%d")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_date() {
        let v = <chrono::NaiveDate as VersionId>::parse("2026-05-11").unwrap();
        assert_eq!(v, chrono::NaiveDate::from_ymd_opt(2026, 5, 11).unwrap());
    }

    #[test]
    fn parse_date_trim() {
        let v = <chrono::NaiveDate as VersionId>::parse("  2026-01-01 ").unwrap();
        assert_eq!(v, chrono::NaiveDate::from_ymd_opt(2026, 1, 1).unwrap());
    }

    #[test]
    fn parse_date_invalid() {
        assert!(<chrono::NaiveDate as VersionId>::parse("not-a-date").is_err());
    }
}
