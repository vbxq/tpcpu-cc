//! Shared types for the compilation pipeline: pragmas, CompileResult.

use c32_frontend_clang::{FrontendDiagnostic, TopLevelDecl};
use c32_ir::Program;

#[derive(Debug, Default, Clone)]
pub struct TpcpuPragmas {
    pub mem_pow2: Option<u8>,
    pub stacksize: Option<u32>,
    pub init_fixedprec: Option<u8>,
}

pub fn extract_pragmas(source: &str, filename: &str) -> (TpcpuPragmas, Vec<String>) {
    let mut pragmas = TpcpuPragmas::default();
    let mut errors = Vec::new();
    for (line_no, line) in source.lines().enumerate() {
        let trimmed = line.trim();
        if !trimmed.starts_with("#pragma") {
            continue;
        }
        let tokens: Vec<&str> = trimmed.split_whitespace().collect();
        if tokens.len() < 4 || tokens[1] != "tpcpu" {
            continue;
        }
        let key = tokens[2];
        let val_str = tokens[3];
        match key {
            "mem_pow2" => match val_str.parse::<u8>() {
                Ok(v) if v >= 5 && v <= 32 => pragmas.mem_pow2 = Some(v),
                _ => errors.push(format!(
                    "{}:{}: invalid #pragma tpcpu mem_pow2 value '{}' (must be 5..32)",
                    filename,
                    line_no + 1,
                    val_str
                )),
            },
            "stacksize" => match val_str.parse::<u32>() {
                Ok(v) if v > 0 => pragmas.stacksize = Some(v),
                _ => errors.push(format!(
                    "{}:{}: invalid #pragma tpcpu stacksize value '{}' (must be > 0)",
                    filename,
                    line_no + 1,
                    val_str
                )),
            },
            "init_fixedprec" => match val_str.parse::<u8>() {
                Ok(v) if v <= 31 => pragmas.init_fixedprec = Some(v),
                _ => errors.push(format!(
                    "{}:{}: invalid #pragma tpcpu init_fixedprec value '{}' (must be 0..31)",
                    filename,
                    line_no + 1,
                    val_str
                )),
            },
            _ => {} // ignore unknown tpcpu pragmas
        }
    }
    (pragmas, errors)
}

pub fn merge_pragmas(all: &[TpcpuPragmas]) -> TpcpuPragmas {
    let mut merged = TpcpuPragmas::default();
    for p in all {
        if p.mem_pow2.is_some() {
            merged.mem_pow2 = p.mem_pow2;
        }
        if p.stacksize.is_some() {
            merged.stacksize = p.stacksize;
        }
        if p.init_fixedprec.is_some() {
            merged.init_fixedprec = p.init_fixedprec;
        }
    }
    merged
}

#[derive(Debug)]
pub struct CompileResult {
    pub success: bool,
    pub diagnostics: Vec<FrontendDiagnostic>,
    pub top_level_decls: Vec<TopLevelDecl>,
    pub parsed: bool,
    pub program: Option<Program>,
    pub pragmas: TpcpuPragmas,
}

impl CompileResult {
    pub fn success(
        top_level_decls: Vec<TopLevelDecl>,
        diagnostics: Vec<FrontendDiagnostic>,
    ) -> Self {
        Self {
            success: true,
            diagnostics,
            top_level_decls,
            parsed: true,
            program: None,
            pragmas: TpcpuPragmas::default(),
        }
    }

    pub fn success_with_program(
        top_level_decls: Vec<TopLevelDecl>,
        diagnostics: Vec<FrontendDiagnostic>,
        program: Program,
        pragmas: TpcpuPragmas,
    ) -> Self {
        Self {
            success: true,
            diagnostics,
            top_level_decls,
            parsed: true,
            program: Some(program),
            pragmas,
        }
    }

    pub fn failure(diagnostics: Vec<FrontendDiagnostic>) -> Self {
        Self {
            success: false,
            diagnostics: diagnostics.clone(),
            top_level_decls: Vec::new(),
            parsed: !diagnostics
                .iter()
                .any(|d| d.severity == c32_frontend_clang::Severity::Error),
            program: None,
            pragmas: TpcpuPragmas::default(),
        }
    }
}
