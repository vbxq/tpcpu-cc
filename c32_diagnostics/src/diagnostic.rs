use std::sync::Arc;
use crate::severity::Severity;
use crate::source::Source;
use crate::span::Span;

pub struct Label {
    pub span: Span,
    pub source: Arc<Source>,
    pub message: Option<String>,
    pub is_primary: bool,
}

impl Label {
    pub fn primary(source: Arc<Source>, span: Span) -> Self {
        Self { span, source, message: None, is_primary: true }
    }

    pub fn secondary(source: Arc<Source>, span: Span) -> Self {
        Self { span, source, message: None, is_primary: false }
    }

    pub fn with_message(mut self, msg: impl Into<String>) -> Self {
        self.message = Some(msg.into());
        self
    }
}

pub struct Diagnostic {
    pub severity: Severity,
    pub code: Option<String>,
    pub message: String,
    pub labels: Vec<Label>,
    pub notes: Vec<String>,
    pub helps: Vec<String>,
}

impl Diagnostic {
    pub fn new(severity: Severity, message: impl Into<String>) -> Self {
        Self {
            severity,
            code: None,
            message: message.into(),
            labels: Vec::new(),
            notes: Vec::new(),
            helps: Vec::new(),
        }
    }

    pub fn error(message: impl Into<String>) -> Self {
        Self::new(Severity::Error, message)
    }

    pub fn warning(message: impl Into<String>) -> Self {
        Self::new(Severity::Warning, message)
    }

    pub fn with_code(mut self, code: impl Into<String>) -> Self {
        self.code = Some(code.into());
        self
    }

    pub fn with_label(mut self, label: Label) -> Self {
        self.labels.push(label);
        self
    }

    pub fn with_note(mut self, note: impl Into<String>) -> Self {
        self.notes.push(note.into());
        self
    }

    pub fn with_help(mut self, help: impl Into<String>) -> Self {
        self.helps.push(help.into());
        self
    }

    pub fn main_label(&self) -> Option<&Label> {
        self.labels.iter().find(|l| l.is_primary).or_else(|| self.labels.first())
    }
}
