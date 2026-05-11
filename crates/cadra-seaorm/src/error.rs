//! Errors raised by the cadra-seaorm translator.

use thiserror::Error;

/// Errors raised when applying a Cadra query to a SeaORM `Select`.
#[derive(Debug, Error)]
pub enum CadraSeaormError {
    /// Query referenced a field the entity doesn't expose via [`crate::CadraEntity::column_for`].
    #[error("unknown column for field '{0}'")]
    UnknownField(String),

    /// Filter value was not compatible with the column's type.
    #[error("type mismatch on field '{field}': {detail}")]
    TypeMismatch {
        /// Field that failed coercion.
        field: String,
        /// Human-readable reason.
        detail: String,
    },

    /// Cursor decoding failed at the cadra-core layer.
    #[error(transparent)]
    Cursor(#[from] cadra_core::CursorError),

    /// Underlying SeaORM error.
    #[error(transparent)]
    Db(#[from] sea_orm::DbErr),
}
