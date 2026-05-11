//! [`QueryAst`] and its validated counterpart [`ValidQueryAst`].

pub mod parser;
pub mod validator;

use crate::filter::FilterExpr;
use crate::include::{ExpandPath, FieldSet, IncludePath};
use crate::pagination::CursorPageRequest;
use crate::sort::SortExpr;

/// Structurally-parsed query: passed validation against the URL grammar, **not** against
/// the resource's metadata. To get a [`ValidQueryAst`], call [`QueryAst::validate`].
#[derive(Debug, Clone, Default, PartialEq)]
pub struct QueryAst {
    /// Filters in declaration order.
    pub filters: Vec<FilterExpr>,
    /// Sort terms in declaration order.
    pub sort: Vec<SortExpr>,
    /// `include[]=...` paths.
    pub include: Vec<IncludePath>,
    /// `expand[]=...` paths.
    pub expand: Vec<ExpandPath>,
    /// `fields[<resource>]=...` selectors.
    pub fields: FieldSet,
    /// Cursor-pagination parameters.
    pub page: CursorPageRequest,
}

/// Validated query AST — same shape as [`QueryAst`], but every field/operator has been
/// checked against [`crate::ResourceMetadata`]. Backend integrations (e.g. SeaORM) must
/// only accept this type, never raw [`QueryAst`], to prevent unvalidated input slipping
/// through to the database layer.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ValidQueryAst {
    pub(crate) inner: QueryAst,
}

impl ValidQueryAst {
    /// Borrow the underlying AST.
    pub fn ast(&self) -> &QueryAst {
        &self.inner
    }

    /// Consume the wrapper, returning the inner AST.
    pub fn into_inner(self) -> QueryAst {
        self.inner
    }
}
