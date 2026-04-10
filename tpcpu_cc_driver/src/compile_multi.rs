//! Multi-file compilation pipeline.

use c32_frontend_clang::{FrontendConfig, FrontendDiagnostic, FrontendSession};
use c32_ir::validate::validate_program;
use c32_lowering::lower_translation_unit;

use crate::compile::{add_default_include_path, compile};
use crate::compile_types::{extract_pragmas, merge_pragmas, CompileResult, TpcpuPragmas};

pub type ProgressCallback = Box<dyn Fn(usize, usize, &str, &[String])>;

pub fn compile_multi(input_files: &[String], defines: &[String], includes: &[String]) -> CompileResult {
    compile_multi_with_progress(input_files, defines, includes, None)
}

pub fn compile_multi_with_progress(
    input_files: &[String],
    defines: &[String],
    includes: &[String],
    on_progress: Option<ProgressCallback>,
) -> CompileResult {
    if input_files.len() == 1 {
        let result = compile(&input_files[0], defines, includes);
        if let Some(cb) = &on_progress {
            if let Some(prog) = &result.program {
                let fns: Vec<String> = prog.functions.iter().map(|f| f.name.clone()).collect();
                cb(1, 1, &input_files[0], &fns);
            } else {
                cb(1, 1, &input_files[0], &[]);
            }
        }
        return result;
    }

    let total = input_files.len();
    let mut programs: Vec<(String, c32_ir::Program)> = Vec::new();
    let mut all_decls: Vec<c32_frontend_clang::TopLevelDecl> = Vec::new();
    let mut all_diagnostics: Vec<FrontendDiagnostic> = Vec::new();
    let mut all_pragmas: Vec<TpcpuPragmas> = Vec::new();

    for (idx, input_file) in input_files.iter().enumerate() {
        if let Ok(src) = std::fs::read_to_string(input_file) {
            let (p, errors) = extract_pragmas(&src, input_file);
            if !errors.is_empty() {
                for e in errors {
                    all_diagnostics.push(FrontendDiagnostic::new(
                        c32_frontend_clang::Severity::Error,
                        e,
                        input_file,
                        0,
                        0,
                    ));
                }
                return CompileResult::failure(all_diagnostics);
            }
            all_pragmas.push(p);
        }
        let mut config = FrontendConfig::new(input_file.as_str());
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
                all_diagnostics.extend(diagnostics.iter().cloned());

                if diagnostics
                    .iter()
                    .any(|d| d.severity == c32_frontend_clang::Severity::Error)
                {
                    return CompileResult::failure(all_diagnostics);
                }

                all_decls.extend(session.collect_top_level_decls());

                match session.analyze() {
                    Ok(_) => {
                        if let Some(parsed) = session.parsed() {
                            match lower_translation_unit(parsed) {
                                Ok(program) => {
                                    if let Some(cb) = &on_progress {
                                        let fns: Vec<String> = program.functions.iter().map(|f| f.name.clone()).collect();
                                        cb(idx + 1, total, input_file, &fns);
                                    }
                                    programs.push((input_file.clone(), program));
                                }
                                Err(e) => {
                                    let (file, line, col) = e
                                        .source_location()
                                        .map(|l| (l.file.clone(), l.line, l.column))
                                        .unwrap_or_else(|| (input_file.to_string(), 0, 0));
                                    all_diagnostics.push(FrontendDiagnostic::new(
                                        c32_frontend_clang::Severity::Error,
                                        e.unwrapped_message(),
                                        file,
                                        line,
                                        col,
                                    ));
                                    return CompileResult::failure(all_diagnostics);
                                }
                            }
                        }
                    }
                    Err(e) => {
                        all_diagnostics.push(FrontendDiagnostic::new(
                            c32_frontend_clang::Severity::Error,
                            e.to_string(),
                            input_file,
                            0,
                            0,
                        ));
                        return CompileResult::failure(all_diagnostics);
                    }
                }
            }
            Err(e) => {
                all_diagnostics.push(FrontendDiagnostic::new(
                    c32_frontend_clang::Severity::Error,
                    e.to_string(),
                    input_file,
                    0,
                    0,
                ));
                return CompileResult::failure(all_diagnostics);
            }
        }
    }

    let program_refs: Vec<(String, &c32_ir::Program)> =
        programs.iter().map(|(f, p)| (f.clone(), p)).collect();
    if let Err(errors) = crate::reconcile::reconcile(&program_refs) {
        for e in &errors {
            all_diagnostics.push(FrontendDiagnostic::new(
                c32_frontend_clang::Severity::Error,
                e.to_string(),
                &input_files[0],
                0,
                0,
            ));
        }
        return CompileResult::failure(all_diagnostics);
    }

    let owned_programs: Vec<c32_ir::Program> = programs.into_iter().map(|(_, p)| p).collect();
    let merged = crate::merge::merge_programs(owned_programs);

    let validation_errors = validate_program(&merged);
    if !validation_errors.is_empty() {
        for ve in &validation_errors {
            all_diagnostics.push(FrontendDiagnostic::new(
                c32_frontend_clang::Severity::Error,
                ve.to_string(),
                &input_files[0],
                0,
                0,
            ));
        }
        return CompileResult::failure(all_diagnostics);
    }

    let pragmas = merge_pragmas(&all_pragmas);
    CompileResult::success_with_program(all_decls, all_diagnostics, merged, pragmas)
}
