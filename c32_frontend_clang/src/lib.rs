//! C32 Frontend Clang
//!
//! this is the frontend for the TPCPU C compiler, integration with libclang clang-sys, translation unit parsing/analysis, and preparation for lowering to C32 IR

pub mod clang;
pub mod config;
pub mod diagnostics;
pub mod error;
pub mod pipeline;
pub mod translation_unit;

pub use config::FrontendConfig;
pub use diagnostics::{FrontendDiagnostic, Severity};
pub use error::{FrontendError, FrontendResult};
pub use pipeline::{AnalysisResult, DeclKind, FrontendSession, TopLevelDecl};
pub use translation_unit::{ParsedTranslationUnit, TranslationUnit};

fn init_libclang() {
    use std::sync::OnceLock;
    static INITIALIZED: OnceLock<()> = OnceLock::new();
    INITIALIZED.get_or_init(|| {
        if let Err(e) = clang_sys::load() {
            eprintln!("warning: failed to load libclang: {}", e);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_init() {
        init_libclang();
    }
}
