//! Translate [`cadra_core::FilterExpr`] into [`sea_query::SimpleExpr`] / `Condition`.

use cadra_core::{FilterExpr, FilterOp, ScalarValue};
use sea_orm::ColumnTrait;
use sea_query::SimpleExpr;

use crate::error::CadraSeaormError;
use crate::value::scalar_to_value;

/// Convert a single [`FilterExpr`] into a `SimpleExpr` against `column`.
///
/// `field_name` is used in error messages.
pub fn filter_to_condition<C: ColumnTrait>(
    column: C,
    expr: &FilterExpr,
    field_name: &str,
) -> Result<SimpleExpr, CadraSeaormError> {
    use sea_query::Expr;

    let col_expr = Expr::col(column);

    match expr.op {
        FilterOp::Eq => Ok(col_expr.eq(scalar_to_value(&expr.value))),
        FilterOp::Ne => Ok(col_expr.ne(scalar_to_value(&expr.value))),
        FilterOp::Gt => Ok(col_expr.gt(scalar_to_value(&expr.value))),
        FilterOp::Gte => Ok(col_expr.gte(scalar_to_value(&expr.value))),
        FilterOp::Lt => Ok(col_expr.lt(scalar_to_value(&expr.value))),
        FilterOp::Lte => Ok(col_expr.lte(scalar_to_value(&expr.value))),
        FilterOp::In => match &expr.value {
            ScalarValue::List(items) => {
                let values: Vec<sea_query::Value> = items.iter().map(scalar_to_value).collect();
                Ok(col_expr.is_in(values))
            }
            _ => Err(CadraSeaormError::TypeMismatch {
                field: field_name.to_owned(),
                detail: "`in` requires a list value".into(),
            }),
        },
        FilterOp::Contains => match &expr.value {
            ScalarValue::String(s) => Ok(col_expr.like(format!("%{}%", escape_like(s)))),
            other => Err(CadraSeaormError::TypeMismatch {
                field: field_name.to_owned(),
                detail: format!("`contains` requires a string, got {}", other.type_name()),
            }),
        },
    }
}

/// Escape `%` and `_` for SQL `LIKE` so user input can't widen a `contains` match.
fn escape_like(s: &str) -> String {
    s.replace('\\', "\\\\").replace('%', "\\%").replace('_', "\\_")
}
