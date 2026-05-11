//! Translate [`cadra_core::SortExpr`] into SeaORM `order_by`.

use cadra_core::{SortDir, SortExpr};
use sea_orm::{Order, QueryOrder, Select};

use crate::entity::CadraEntity;
use crate::error::CadraSeaormError;

/// Apply each [`SortExpr`] to `select` in declaration order.
pub fn apply_sort<E: CadraEntity>(
    mut select: Select<E>,
    sort: &[SortExpr],
) -> Result<Select<E>, CadraSeaormError> {
    for s in sort {
        let col = E::column_for(&s.field).ok_or_else(|| CadraSeaormError::UnknownField(s.field.clone()))?;
        let order = match s.dir {
            SortDir::Asc => Order::Asc,
            SortDir::Desc => Order::Desc,
        };
        select = QueryOrder::order_by(select, col, order);
    }
    Ok(select)
}
