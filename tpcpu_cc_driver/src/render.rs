use c32_diagnostics::{ColorConfig, Diagnostic, Label, Severity, Source, Span};
use c32_frontend_clang::FrontendDiagnostic;

pub fn print_diagnostics(diagnostics: &[FrontendDiagnostic]) {
    let color = ColorConfig::auto();
    for diag in diagnostics {
        let sev = match diag.severity {
            c32_frontend_clang::Severity::Error => Severity::Error,
            c32_frontend_clang::Severity::Warning => Severity::Warning,
            c32_frontend_clang::Severity::Note => Severity::Note,
            c32_frontend_clang::Severity::Ignored => continue,
        };
        let mut d = Diagnostic::new(sev, &diag.message);
        if diag.line > 0 && !diag.file.is_empty() {
            let source = Source::from_file(&diag.file);
            let col = diag.column.max(1);
            let span = Span::point(diag.line, col);
            d = d.with_label(Label::primary(source, span));
        }
        eprint!("{}", c32_diagnostics::render_diagnostic(&d, &color));
    }
}
