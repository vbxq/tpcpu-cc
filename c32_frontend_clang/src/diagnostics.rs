//! frontend diagnostics

/// Severity level for diagnostics
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    /// Fatal
    Error,
    Warning,
    Note,
    Ignored,
}

/// A frontend diagnostic
#[derive(Debug, Clone)]
pub struct FrontendDiagnostic {
    pub severity: Severity,
    /// Diagnostic message
    pub message: String,
    /// Source file
    pub file: String,
    /// Line number (1-indexed)
    pub line: u32,
    /// Column number (1-indexed)
    pub column: u32,
}

impl FrontendDiagnostic {
    /// Create a new diagnostic
    pub fn new(
        severity: Severity,
        message: impl Into<String>,
        file: impl Into<String>,
        line: u32,
        column: u32,
    ) -> Self {
        Self {
            severity,
            message: message.into(),
            file: file.into(),
            line,
            column,
        }
    }

    /// Format for display
    pub fn format(&self) -> String {
        if self.file.is_empty() {
            format!("{:?}: {}", self.severity, self.message)
        } else {
            format!(
                "{}:{}: {:?}: {}",
                self.file, self.line, self.severity, self.message
            )
        }
    }
}
