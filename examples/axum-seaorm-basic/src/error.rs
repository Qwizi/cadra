use cadra::axum::ApiError;
use sea_orm::DbErr;
use thiserror::Error;

#[derive(Debug, Error)]
#[allow(dead_code)]
pub enum AppError {
    #[error(transparent)]
    Cadra(#[from] cadra::axum::ApiError),
    #[error(transparent)]
    Db(#[from] DbErr),
    #[error(transparent)]
    CadraSeaorm(#[from] cadra_seaorm::CadraSeaormError),
}

impl axum::response::IntoResponse for AppError {
    fn into_response(self) -> axum::response::Response {
        match self {
            AppError::Cadra(e) => e.into_response(),
            AppError::Db(e) => ApiError::internal(e.to_string()).into_response(),
            AppError::CadraSeaorm(e) => ApiError::internal(e.to_string()).into_response(),
        }
    }
}
