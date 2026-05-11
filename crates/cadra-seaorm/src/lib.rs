//! SeaORM backend for Cadra.
//!
//! Translates a validated [`cadra_core::ValidQueryAst`] into a [`sea_orm::Select`] over a
//! [`CadraEntity`]. Handles filters, sort, limit, and cursor pagination.
//!
//! Users keep direct access to the underlying SeaORM types — [`apply_query`] takes a
//! `Select<E>` *in*, applies the query, and returns the modified `Select<E>` *out*. Joins,
//! preloads, and other SeaORM features remain composable.

#![deny(missing_docs)]
#![warn(rust_2018_idioms)]

pub mod apply;
pub mod entity;
pub mod error;
pub mod filter;
pub mod pagination;
pub mod sort;
pub mod value;

pub use apply::{apply_query, list_paginated};
pub use entity::CadraEntity;
pub use error::CadraSeaormError;
pub use filter::filter_to_condition;
pub use pagination::{decode_cursor_into_filter, encode_cursor_for_row};
pub use sort::apply_sort;
