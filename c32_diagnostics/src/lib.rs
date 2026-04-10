pub mod codes;
pub mod color;
pub mod diagnostic;
pub mod render;
pub mod severity;
pub mod source;
pub mod span;

pub use codes::ErrorCode;
pub use color::ColorConfig;
pub use diagnostic::{Diagnostic, Label};
pub use render::{render_diagnostic, render_summary};
pub use severity::Severity;
pub use source::Source;
pub use span::Span;
