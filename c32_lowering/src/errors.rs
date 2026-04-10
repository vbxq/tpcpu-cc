//! lowering errors with optional source location.

use std::fmt;
use thiserror::Error;

/// Source location for diagnostics.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceLocation {
    pub file: String,
    pub line: u32,
    pub column: u32,
}

impl fmt::Display for SourceLocation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.file.is_empty() {
            write!(f, "<unknown>:{}:{}", self.line, self.column)
        } else {
            write!(f, "{}:{}:{}", self.file, self.line, self.column)
        }
    }
}

#[derive(Debug, Error)]
pub enum LoweringError {
    #[error("{0}")]
    UnsupportedType(String),
    #[error("{0}")]
    UnsupportedExpr(String),
    #[error("{0}")]
    UnsupportedStmt(String),
    #[error("{0}")]
    UnsupportedOp(String),
    #[error("{0}")]
    TypeMismatch(String),
    #[error("{0}")]
    NotFound(String),
    #[error("internal compiler error: {0}")]
    Internal(String),
    #[error("{location}: {inner}")]
    Located {
        location: SourceLocation,
        inner: Box<LoweringError>,
    },
}

impl LoweringError {
    /// Attach a source location to this error.
    pub fn with_location(self, file: String, line: u32, column: u32) -> Self {
        // Don't double-wrap Located errors.
        if matches!(self, LoweringError::Located { .. }) {
            return self;
        }
        LoweringError::Located {
            location: SourceLocation { file, line, column },
            inner: Box::new(self),
        }
    }

    /// Attach a source location from a cursor tuple `(file, line, col)`.
    pub fn at(self, loc: (String, u32, u32)) -> Self {
        self.with_location(loc.0, loc.1, loc.2)
    }

    pub fn source_location(&self) -> Option<&SourceLocation> {
        match self {
            LoweringError::Located { location, .. } => Some(location),
            _ => None,
        }
    }

    pub fn unwrapped_message(&self) -> String {
        match self {
            LoweringError::Located { inner, .. } => inner.to_string(),
            _ => self.to_string(),
        }
    }
}

/// Result type for lowering operations
pub type LoweringResult<T> = Result<T, LoweringError>;

/// Extension trait to attach location to `Result<T, LoweringError>`.
pub trait ResultExt<T> {
    /// Attach a source location to the error, if any.
    fn with_loc(self, file: &str, line: u32, column: u32) -> LoweringResult<T>;
    /// Attach source location from a cursor tuple.
    fn at_cursor(self, loc: Option<(String, u32, u32)>) -> LoweringResult<T>;
}

impl<T> ResultExt<T> for LoweringResult<T> {
    fn with_loc(self, file: &str, line: u32, column: u32) -> LoweringResult<T> {
        self.map_err(|e| e.with_location(file.to_string(), line, column))
    }

    fn at_cursor(self, loc: Option<(String, u32, u32)>) -> LoweringResult<T> {
        match loc {
            Some((file, line, col)) => self.map_err(|e| e.with_location(file, line, col)),
            None => self,
        }
    }
}
