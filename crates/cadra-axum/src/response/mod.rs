//! Response types for Cadra-axum handlers.

mod error;
mod json;

pub use error::ApiError;
pub use json::CadraJson;
