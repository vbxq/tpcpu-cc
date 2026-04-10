//! frontend error types

use thiserror::Error;

/// Frontend-level errors
#[derive(Debug, Error)]
pub enum FrontendError {
    #[error("Failed to initialize Clang: {0}")]
    ClangInitFailed(String),
    #[error("Failed to parse translation unit: {0}")]
    ParseFailed(String),
    #[error("Invalid input file: {0}")]
    InvalidInput(String),
    #[error("Clang produced errors during compilation")]
    CompilationErrors,
    #[error("Internal frontend error: {0}")]
    Internal(String),
    #[error("Unsupported feature: {0}")]
    Unsupported(String),
}

/// Result type for frontend operations
pub type FrontendResult<T> = Result<T, FrontendError>;
