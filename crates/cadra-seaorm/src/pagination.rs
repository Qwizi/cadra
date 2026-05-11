//! Cursor-pagination helpers.
//!
//! Encoding: a cursor is the opaque `cadra_core::cursor` payload, capturing the row's
//! sort-key tuple plus its public-ID tie-breaker.
//!
//! Decoding: applies `WHERE` predicates so the next page strictly follows (or precedes)
//! the cursor row, in the active sort order.
//!
//! For the MVP a *single* sort key is fully supported. Multi-key tuple comparisons land
//! in a follow-up PR.

use cadra_core::cursor::{decode as cursor_decode, CursorPayload, Direction};
use cadra_core::{ScalarValue, SortDir, SortExpr};
use sea_orm::{QueryFilter, Select};
use sea_query::{Condition, Expr};

use crate::entity::CadraEntity;
use crate::error::CadraSeaormError;
use crate::value::scalar_to_value;

/// Decode a cursor and apply its `WHERE` predicates to `select`.
///
/// `direction` should match the URL parameter (`After` for `starting_after`,
/// `Before` for `ending_before`).
pub fn decode_cursor_into_filter<E: CadraEntity>(
    select: Select<E>,
    cursor: &str,
    direction: Direction,
    sort: &[SortExpr],
) -> Result<Select<E>, CadraSeaormError> {
    let payload = cursor_decode(cursor)?;
    let id_col = E::column_for("id").ok_or_else(|| CadraSeaormError::UnknownField("id".into()))?;

    // Walk the active sort. For MVP only the FIRST sort key is honoured for the WHERE
    // clause; subsequent keys are still passed to ORDER BY by the sort module.
    let primary_sort = sort.first();
    let primary_value = payload.sort.first();

    let cond = match (primary_sort, primary_value) {
        (Some(s), Some(v)) => primary_filter::<E>(s, v, &payload, direction, id_col)?,
        _ => id_only_filter::<E>(&payload, direction, id_col),
    };
    Ok(select.filter(cond))
}

fn primary_filter<E: CadraEntity>(
    sort: &SortExpr,
    value: &ScalarValue,
    payload: &CursorPayload,
    direction: Direction,
    id_col: E::Column,
) -> Result<Condition, CadraSeaormError> {
    let col = E::column_for(&sort.field)
        .ok_or_else(|| CadraSeaormError::UnknownField(sort.field.clone()))?;
    let v = scalar_to_value(value);

    let strict_cmp = match (sort.dir, direction) {
        (SortDir::Asc, Direction::After) | (SortDir::Desc, Direction::Before) => {
            Expr::col(col).gt(v.clone())
        }
        (SortDir::Desc, Direction::After) | (SortDir::Asc, Direction::Before) => {
            Expr::col(col).lt(v.clone())
        }
    };
    let id_cmp = id_only_filter::<E>(payload, direction, id_col);
    let eq_with_id = Condition::all().add(Expr::col(col).eq(v)).add(id_cmp);

    Ok(Condition::any().add(strict_cmp).add(eq_with_id))
}

fn id_only_filter<E: CadraEntity>(payload: &CursorPayload, direction: Direction, id_col: E::Column) -> Condition {
    // Cursor.id holds the public-ID wire string; comparing against a UUID column needs
    // decoding. For MVP the cursor stores the bare UUID string form, kept simple.
    let id_value = sea_query::Value::String(Some(Box::new(payload.id.clone())));
    let cmp = match direction {
        Direction::After => Expr::col(id_col).gt(id_value),
        Direction::Before => Expr::col(id_col).lt(id_value),
    };
    Condition::all().add(cmp)
}

/// Build the cursor for a row: capture the active sort-key values + the row's public ID.
pub fn encode_cursor_for_row(
    sort_values: Vec<ScalarValue>,
    id: String,
    direction: Direction,
) -> String {
    let payload =
        CursorPayload { v: cadra_core::cursor::CURRENT_VERSION, sort: sort_values, id, dir: direction };
    cadra_core::cursor::encode(&payload)
}
