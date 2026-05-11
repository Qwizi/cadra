//! End-to-end translator: `ValidQueryAst → Select<E>` and `list_paginated`.

use cadra_core::cursor::Direction;
use cadra_core::{ApiResource, CursorPage, ValidQueryAst};
use sea_orm::{DatabaseConnection, QueryFilter, QuerySelect, Select};

use crate::entity::CadraEntity;
use crate::error::CadraSeaormError;
use crate::filter::filter_to_condition;
use crate::pagination::decode_cursor_into_filter;
use crate::sort::apply_sort;

/// Apply filters + sort + cursor anchor to a `Select`. Does **not** add a `LIMIT`;
/// pass the result to [`list_paginated`] (which appends `LIMIT n+1`) for the full pipeline.
pub fn apply_query<E: CadraEntity>(
    mut select: Select<E>,
    valid: &ValidQueryAst,
) -> Result<Select<E>, CadraSeaormError> {
    let ast = valid.ast();

    for f in &ast.filters {
        let col = E::column_for(&f.field).ok_or_else(|| CadraSeaormError::UnknownField(f.field.clone()))?;
        let cond = filter_to_condition(col, f, &f.field)?;
        select = select.filter(cond);
    }

    select = apply_sort(select, &ast.sort)?;

    if let Some(after) = ast.page.starting_after.as_deref() {
        select = decode_cursor_into_filter::<E>(select, after, Direction::After, &ast.sort)?;
    } else if let Some(before) = ast.page.ending_before.as_deref() {
        select = decode_cursor_into_filter::<E>(select, before, Direction::Before, &ast.sort)?;
    }

    Ok(select)
}

/// Run a paginated `SELECT` and return a [`CursorPage`].
///
/// Adds `LIMIT n+1` to detect `has_more`. **MVP cursor**: encodes the last row's
/// public-ID tie-breaker only; multi-key sort cursor encoding lands later.
pub async fn list_paginated<E: CadraEntity>(
    select: Select<E>,
    valid: &ValidQueryAst,
    db: &DatabaseConnection,
) -> Result<CursorPage<E::Model>, CadraSeaormError>
where
    E::Model: Clone,
{
    let ast = valid.ast();
    let limit = ast.page.effective_limit();
    let select = QuerySelect::limit(select, (limit as u64) + 1);

    let mut rows: Vec<E::Model> = select.all(db).await?;
    let has_more = rows.len() > limit as usize;
    if has_more {
        rows.truncate(limit as usize);
    }

    // MVP: leave `next_cursor` empty — implementations will set it from row data when
    // a row-keying strategy is added (Phase 5e follow-up).
    Ok(CursorPage { data: rows, has_more, next_cursor: None })
}

// Compile-time guard: `E::Resource` must be a Cadra resource.
#[allow(dead_code)]
fn _resource_marker<E: CadraEntity>() {
    fn _check<R: ApiResource>() {}
    _check::<E::Resource>();
}
