//! Parse a flat `Vec<(String, String)>` of query-string key/value pairs into a [`QueryAst`].
//!
//! Recognised parameter shapes:
//!
//! | Form | Meaning |
//! |---|---|
//! | `field[op]=value` | Filter expression. |
//! | `sort=±a,±b` | Comma-separated sort terms, `-` prefix = descending. |
//! | `limit=<u32>` | Bound page size. |
//! | `starting_after=<cursor>` / `ending_before=<cursor>` | Pagination anchors. |
//! | `expand[]=path` or `expand=path` | Add an expand path. |
//! | `include[]=path` or `include=path` | Add an include path. |
//! | `fields[<resource>]=a,b,c` | Sparse fieldset. |
//!
//! Repeated keys are accumulated. Unknown top-level params are rejected via
//! [`QueryParseError::Malformed`] so typos don't silently disappear.

use crate::error::QueryParseError;
use crate::filter::FilterExpr;
use crate::include::{ExpandPath, IncludePath};
use crate::pagination::CursorPageRequest;
use crate::sort::SortExpr;

use super::QueryAst;

/// Parse a list of `(key, value)` pairs into a [`QueryAst`].
pub fn parse(pairs: impl IntoIterator<Item = (String, String)>) -> Result<QueryAst, QueryParseError> {
    let mut ast = QueryAst::default();
    let mut page = CursorPageRequest::default();

    for (key, value) in pairs {
        match classify(&key) {
            ParamKind::Limit => {
                let n: u32 = value.parse().map_err(|_| QueryParseError::InvalidLimit(value.clone()))?;
                page.limit = Some(n);
            }
            ParamKind::StartingAfter => page.starting_after = Some(value),
            ParamKind::EndingBefore => page.ending_before = Some(value),
            ParamKind::Sort => ast.sort.extend(SortExpr::parse_list(&value)?),
            ParamKind::Expand => ast.expand.push(ExpandPath(value)),
            ParamKind::Include => ast.include.push(IncludePath(value)),
            ParamKind::Fields(resource) => ast.fields.parse_into(&resource, &value)?,
            ParamKind::Filter { field, op } => {
                ast.filters.push(FilterExpr::from_raw(&field, &op, &value)?);
            }
            ParamKind::Unknown => return Err(QueryParseError::Malformed(key)),
        }
    }
    ast.page = page;
    Ok(ast)
}

enum ParamKind {
    Limit,
    StartingAfter,
    EndingBefore,
    Sort,
    Expand,
    Include,
    Fields(String),
    Filter { field: String, op: String },
    Unknown,
}

fn classify(key: &str) -> ParamKind {
    match key {
        "limit" => return ParamKind::Limit,
        "starting_after" => return ParamKind::StartingAfter,
        "ending_before" => return ParamKind::EndingBefore,
        "sort" => return ParamKind::Sort,
        "expand" | "expand[]" => return ParamKind::Expand,
        "include" | "include[]" => return ParamKind::Include,
        _ => {}
    }
    if let Some(inner) = key.strip_prefix("fields[").and_then(|s| s.strip_suffix(']')) {
        return ParamKind::Fields(inner.to_owned());
    }
    if let Some((field, op)) = parse_bracket(key) {
        return ParamKind::Filter { field: field.to_owned(), op: op.to_owned() };
    }
    ParamKind::Unknown
}

/// `email[eq]` → Some(("email", "eq")); anything else → None.
fn parse_bracket(s: &str) -> Option<(&str, &str)> {
    let open = s.find('[')?;
    if !s.ends_with(']') {
        return None;
    }
    let field = &s[..open];
    let op = &s[open + 1..s.len() - 1];
    if field.is_empty() || op.is_empty() {
        return None;
    }
    Some((field, op))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::filter::FilterOp;
    use crate::sort::SortDir;
    use crate::value::ScalarValue;

    fn p(pairs: &[(&str, &str)]) -> Result<QueryAst, QueryParseError> {
        parse(pairs.iter().map(|(k, v)| (k.to_string(), v.to_string())))
    }

    #[test]
    fn parses_filters() {
        let ast = p(&[("email[eq]", "a@b.com"), ("created_at[gte]", "2026-01-01T00:00:00Z")]).unwrap();
        assert_eq!(ast.filters.len(), 2);
        assert_eq!(ast.filters[0].field, "email");
        assert_eq!(ast.filters[0].op, FilterOp::Eq);
        assert_eq!(ast.filters[1].op, FilterOp::Gte);
    }

    #[test]
    fn parses_in_list() {
        let ast = p(&[("status[in]", "active,pending")]).unwrap();
        assert_eq!(ast.filters[0].op, FilterOp::In);
        match &ast.filters[0].value {
            ScalarValue::List(items) => assert_eq!(items.len(), 2),
            _ => panic!("expected list"),
        }
    }

    #[test]
    fn parses_sort_with_minus() {
        let ast = p(&[("sort", "-created_at,email")]).unwrap();
        assert_eq!(ast.sort.len(), 2);
        assert_eq!(ast.sort[0].field, "created_at");
        assert_eq!(ast.sort[0].dir, SortDir::Desc);
        assert_eq!(ast.sort[1].dir, SortDir::Asc);
    }

    #[test]
    fn parses_pagination() {
        let ast =
            p(&[("limit", "50"), ("starting_after", "tok-after"), ("ending_before", "tok-before")]).unwrap();
        assert_eq!(ast.page.limit, Some(50));
        assert_eq!(ast.page.starting_after.as_deref(), Some("tok-after"));
        assert_eq!(ast.page.ending_before.as_deref(), Some("tok-before"));
    }

    #[test]
    fn parses_expand_include_both_shapes() {
        let ast = p(&[("expand[]", "organization"), ("include", "team")]).unwrap();
        assert_eq!(ast.expand.len(), 1);
        assert_eq!(ast.expand[0].0, "organization");
        assert_eq!(ast.include.len(), 1);
        assert_eq!(ast.include[0].0, "team");
    }

    #[test]
    fn parses_fields_per_resource() {
        let ast = p(&[("fields[users]", "id,email"), ("fields[orgs]", "name")]).unwrap();
        assert_eq!(ast.fields.for_resource("users"), Some(&["id".to_owned(), "email".into()][..]));
        assert_eq!(ast.fields.for_resource("orgs"), Some(&["name".to_owned()][..]));
    }

    #[test]
    fn unknown_param_rejected() {
        assert!(matches!(p(&[("totally_unknown", "x")]), Err(QueryParseError::Malformed(_))));
    }

    #[test]
    fn bad_limit_rejected() {
        assert!(matches!(p(&[("limit", "notanumber")]), Err(QueryParseError::InvalidLimit(_))));
    }

    #[test]
    fn unknown_op_rejected() {
        let r = p(&[("email[wat]", "x")]);
        assert!(matches!(r, Err(QueryParseError::UnknownOperator { .. })));
    }

    #[test]
    fn end_to_end_target_example() {
        let ast = p(&[
            ("email[eq]", "a@b.com"),
            ("status[in]", "active,pending"),
            ("sort", "-created_at"),
            ("limit", "20"),
            ("expand[]", "organization"),
        ])
        .unwrap();
        assert_eq!(ast.filters.len(), 2);
        assert_eq!(ast.sort.len(), 1);
        assert_eq!(ast.page.limit, Some(20));
        assert_eq!(ast.expand.len(), 1);
    }
}
