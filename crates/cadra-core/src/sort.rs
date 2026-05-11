//! Sort expressions.

use std::fmt;

use crate::error::QueryParseError;

/// A single sort term: a field with a direction.
#[derive(Debug, Clone, PartialEq)]
pub struct SortExpr {
    /// Resource field being sorted on.
    pub field: String,
    /// Direction.
    pub dir: SortDir,
}

/// Sort direction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortDir {
    /// Ascending.
    Asc,
    /// Descending.
    Desc,
}

impl fmt::Display for SortDir {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Asc => "asc",
            Self::Desc => "desc",
        })
    }
}

impl SortExpr {
    /// Parse one sort term. A `-` prefix on the field means descending; otherwise ascending.
    pub fn parse_term(term: &str) -> Result<Self, QueryParseError> {
        let t = term.trim();
        if t.is_empty() {
            return Err(QueryParseError::MalformedSort(term.to_owned()));
        }
        let (dir, name) = if let Some(rest) = t.strip_prefix('-') {
            (SortDir::Desc, rest)
        } else if let Some(rest) = t.strip_prefix('+') {
            (SortDir::Asc, rest)
        } else {
            (SortDir::Asc, t)
        };
        if name.is_empty() {
            return Err(QueryParseError::MalformedSort(term.to_owned()));
        }
        Ok(Self { field: name.to_owned(), dir })
    }

    /// Parse a `sort=` query value containing one or more comma-separated terms.
    pub fn parse_list(raw: &str) -> Result<Vec<Self>, QueryParseError> {
        raw.split(',').filter(|t| !t.is_empty()).map(Self::parse_term).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_ascending_default() {
        let s = SortExpr::parse_term("created_at").unwrap();
        assert_eq!(s.field, "created_at");
        assert_eq!(s.dir, SortDir::Asc);
    }

    #[test]
    fn parse_descending_minus() {
        let s = SortExpr::parse_term("-created_at").unwrap();
        assert_eq!(s.field, "created_at");
        assert_eq!(s.dir, SortDir::Desc);
    }

    #[test]
    fn parse_explicit_plus() {
        let s = SortExpr::parse_term("+name").unwrap();
        assert_eq!(s.dir, SortDir::Asc);
    }

    #[test]
    fn parse_list_multi() {
        let xs = SortExpr::parse_list("-created_at,email").unwrap();
        assert_eq!(xs.len(), 2);
        assert_eq!(xs[0].field, "created_at");
        assert_eq!(xs[0].dir, SortDir::Desc);
        assert_eq!(xs[1].field, "email");
        assert_eq!(xs[1].dir, SortDir::Asc);
    }

    #[test]
    fn empty_term_rejected() {
        assert!(SortExpr::parse_term("").is_err());
        assert!(SortExpr::parse_term("-").is_err());
    }
}
