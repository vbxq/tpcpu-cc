//! Single-file compilation pipeline.

use c32_frontend_clang::{FrontendConfig, FrontendDiagnostic, FrontendSession};
use c32_ir::validate::validate_program;
use c32_lowering::lower_translation_unit;

// Re-export types and helpers so callers can use `tpcpu_cc_driver::compile::*` unchanged.
pub use crate::compile_multi::{compile_multi, compile_multi_with_progress, ProgressCallback};
pub use crate::compile_types::{
    extract_pragmas, merge_pragmas, CompileResult, TpcpuPragmas,
};

pub fn compile(input_file: &str, defines: &[String], includes: &[String]) -> CompileResult {
    // Extract #pragma tpcpu directives before parsing
    let pragmas = if let Ok(src) = std::fs::read_to_string(input_file) {
        let (p, errors) = extract_pragmas(&src, input_file);
        if !errors.is_empty() {
            let diags = errors
                .into_iter()
                .map(|e| {
                    FrontendDiagnostic::new(
                        c32_frontend_clang::Severity::Error,
                        e,
                        input_file,
                        0,
                        0,
                    )
                })
                .collect();
            return CompileResult::failure(diags);
        }
        p
    } else {
        TpcpuPragmas::default()
    };

    let mut config = FrontendConfig::new(input_file);
    add_default_include_path(&mut config);
    for def in defines {
        if let Some(eq) = def.find('=') {
            config.add_define(&def[..eq], Some(def[eq + 1..].to_string()));
        } else {
            config.add_define(def, None);
        }
    }
    for inc in includes {
        config.add_include(inc);
    }
    let mut session = FrontendSession::new(config);

    match session.parse() {
        Ok(()) => {
            let diagnostics = session.diagnostics();

            if diagnostics
                .iter()
                .any(|d| d.severity == c32_frontend_clang::Severity::Error)
            {
                return CompileResult::failure(diagnostics);
            }

            let decls = session.collect_top_level_decls();

            match session.analyze() {
                Ok(_analysis) => {
                    if let Some(parsed) = session.parsed() {
                        match lower_translation_unit(parsed) {
                            Ok(program) => {
                                let validation_errors = validate_program(&program);
                                if !validation_errors.is_empty() {
                                    let mut diags = diagnostics;
                                    for ve in &validation_errors {
                                        diags.push(c32_frontend_clang::FrontendDiagnostic::new(
                                            c32_frontend_clang::Severity::Error,
                                            ve.to_string(),
                                            input_file,
                                            0,
                                            0,
                                        ));
                                    }
                                    return CompileResult::failure(diags);
                                }
                                CompileResult::success_with_program(
                                    decls,
                                    diagnostics,
                                    program,
                                    pragmas,
                                )
                            }
                            Err(e) => {
                                let mut diags = diagnostics;
                                let (file, line, col) = e
                                    .source_location()
                                    .map(|l| (l.file.clone(), l.line, l.column))
                                    .unwrap_or_else(|| (input_file.to_string(), 0, 0));
                                diags.push(c32_frontend_clang::FrontendDiagnostic::new(
                                    c32_frontend_clang::Severity::Error,
                                    e.unwrapped_message(),
                                    file,
                                    line,
                                    col,
                                ));
                                CompileResult::failure(diags)
                            }
                        }
                    } else {
                        CompileResult::success(decls, diagnostics)
                    }
                }
                Err(e) => {
                    let mut diags = diagnostics;
                    diags.push(c32_frontend_clang::FrontendDiagnostic::new(
                        c32_frontend_clang::Severity::Error,
                        e.to_string(),
                        input_file,
                        0,
                        0,
                    ));
                    CompileResult::failure(diags)
                }
            }
        }
        Err(e) => {
            let diagnostics = vec![c32_frontend_clang::FrontendDiagnostic::new(
                c32_frontend_clang::Severity::Error,
                e.to_string(),
                input_file,
                0,
                0,
            )];
            CompileResult::failure(diagnostics)
        }
    }
}

pub(crate) fn add_default_include_path(config: &mut FrontendConfig) {
    if let Ok(dir) = std::env::var("TPCPU_CC_INCLUDE") {
        config.add_include(dir);
        return;
    }

    if let Ok(exe) = std::env::current_exe() {
        let mut dir = exe.parent().map(|p| p.to_path_buf());
        for _ in 0..5 {
            if let Some(ref d) = dir {
                let candidate = d.join("include");
                if candidate.join("tpcpu.h").exists() {
                    config.add_include(candidate.to_string_lossy().to_string());
                    return;
                }
                dir = d.parent().map(|p| p.to_path_buf());
            }
        }
    }

    let cwd_include = std::path::Path::new("include");
    if cwd_include.join("tpcpu.h").exists() {
        config.add_include("include");
        return;
    }
    if let Ok(data_dir) = crate::embedded::ensure_data_dir() {
        let candidate = data_dir.join("include");
        if candidate.join("tpcpu.h").exists() {
            config.add_include(candidate.to_string_lossy().to_string());
        }
    }
}
