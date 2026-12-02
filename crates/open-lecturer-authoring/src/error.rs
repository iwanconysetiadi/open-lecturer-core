#![allow(clippy::disallowed_types)]

use open_lecturer_common::ApiError;

#[derive(Debug, thiserror::Error)]
pub enum AuthoringError {
    #[error("no LaTeX engine is installed")]
    EngineNotFound,
    #[error("LaTeX engine '{0}' is not installed")]
    EngineUnavailable(String),
    #[error("LaTeX source exceeds the {0} byte limit")]
    SourceTooLarge(usize),
    #[error("LaTeX compilation timed out")]
    Timeout,
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
}

impl From<AuthoringError> for ApiError {
    fn from(err: AuthoringError) -> Self {
        match err {
            AuthoringError::EngineNotFound | AuthoringError::EngineUnavailable(_) => {
                ApiError::BadRequest(err.to_string())
            }
            AuthoringError::SourceTooLarge(_) => ApiError::BadRequest(err.to_string()),
            AuthoringError::Timeout => ApiError::Timeout(err.to_string()),
            AuthoringError::Io(e) => ApiError::Internal(format!("authoring IO error: {e}")),
        }
    }
}
