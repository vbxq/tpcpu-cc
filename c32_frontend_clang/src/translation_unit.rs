//! translation unit handling
//! high-level access to parsed translation unit data

use super::clang::{cxstring_to_string, ClangCursor, ClangIndex, ClangTranslationUnit};
use super::config::FrontendConfig;
use super::diagnostics::{FrontendDiagnostic, Severity};
use super::error::FrontendResult;
use super::pipeline::{DeclKind, TopLevelDecl};

/// a parsed translation unit
pub struct ParsedTranslationUnit {
    /// the underlying Clang translation unit
    pub(crate) tu: ClangTranslationUnit,
    pub(crate) root_cursor: ClangCursor,
    /// Diagnostics collected during parsing
    pub(crate) diagnostics: Vec<FrontendDiagnostic>,
}

impl ParsedTranslationUnit {
    /// get diagnostics
    pub fn diagnostics(&self) -> &[FrontendDiagnostic] {
        &self.diagnostics
    }

    pub fn has_errors(&self) -> bool {
        self.diagnostics
            .iter()
            .any(|d| d.severity == Severity::Error)
    }

    /// get the root cursor
    pub fn root_cursor(&self) -> &ClangCursor {
        &self.root_cursor
    }

    /// get the number of child cursors
    pub fn num_children(&self) -> usize {
        let mut children = self.root_cursor.children();
        children.collect_all().len()
    }

    /// extract all top-level declarations from the translation unit
    pub fn top_level_decls(&self) -> Vec<TopLevelDecl> {
        let mut result = Vec::new();
        let mut children = self.root_cursor.children();
        // collect all top-level children
        while let Some(cursor) = children.next() {
            let kind = DeclKind::from(cursor.kind());
            // skip unsupported kinds (only keep what we can handle)
            if kind == DeclKind::Unsupported {
                continue;
            }

            let name = if cursor.spelling().is_empty() {
                None
            } else {
                Some(cursor.spelling())
            };

            // try to get type information
            let type_spelling = Self::get_type_spelling(&cursor);

            result.push(TopLevelDecl {
                kind,
                name,
                type_spelling,
                location: cursor.location(),
                is_definition: true, // simplified: assume definition
                is_extern: false,    // simplified: check not easily available
            });
        }

        result
    }

    /// get type spelling for a cursor, canonical type to get actual type
    fn get_type_spelling(cursor: &ClangCursor) -> Option<String> {
        use clang_sys::*;

        unsafe {
            let cx_type = clang_getCursorType(cursor.as_cxcursor());
            if cx_type.kind == CXType_Invalid {
                return None;
            }
            // get the= real underlying type here
            let canonical = clang_getCanonicalType(cx_type);
            let cxstr = clang_getTypeSpelling(canonical);
            let result = cxstring_to_string(cxstr);
            if result.is_empty() {
                None
            } else {
                Some(result)
            }
        }
    }

    /// get function parameters from a function cursor
    pub fn function_params(cursor: &ClangCursor) -> Vec<(String, Option<String>)> {
        let mut params = Vec::new();
        let mut children = cursor.children();

        while let Some(child) = children.next() {
            if child.kind() == clang_sys::CXCursor_ParmDecl {
                let name = if child.spelling().is_empty() {
                    None
                } else {
                    Some(child.spelling())
                };
                let type_spelling = Self::get_type_spelling(&child);
                params.push((type_spelling.unwrap_or_else(|| "int".to_string()), name));
            }
        }

        params
    }

    /// get the input file path
    pub fn input_file(&self) -> Option<String> {
        use clang_sys::*;
        unsafe {
            let file = clang_getFile(self.tu.tu, std::ptr::null());
            if file.is_null() {
                return None;
            }
            let cxstr = clang_getFileName(file);
            let result = cxstring_to_string(cxstr);
            if result.is_empty() {
                None
            } else {
                Some(result)
            }
        }
    }
}

fn is_fatal_warning(option: &str) -> bool {
    matches!(
        option,
        "-Wint-conversion"
            | "-Wincompatible-pointer-types"
            | "-Wimplicit-function-declaration"
            | "-Wreturn-type"
            | "-Wimplicit-int"
            | "-Wformat"
            | "-Wformat-extra-args"
            | "-Wformat-insufficient-args"
            | "-Wnonnull"
            | "-Wpointer-integer-compare"
            | "-Wbool-conversion"
            | "-Wint-in-bool-context"
            | "-Wvoid-pointer-to-int-cast"
            | "-Wvoid-pointer-to-enum-cast"
            | "-Wnull-dereference"
            | "-Warray-bounds"
            | "-Wdivision-by-zero"
            | "-Wshift-overflow"
            | "-Winitialization"
    )
}

pub struct TranslationUnit;

impl TranslationUnit {
    /// Create a new translation unit from config
    pub fn from_config(config: &FrontendConfig) -> FrontendResult<ParsedTranslationUnit> {
        let index =
            ClangIndex::new().map_err(|e| super::error::FrontendError::ClangInitFailed(e))?;

        let args = config.build_clang_args();
        let tu = ClangTranslationUnit::parse(&index, &args)
            .map_err(|e| super::error::FrontendError::ParseFailed(e))?;

        let root_cursor = tu.get_cursor();

        let mut diagnostics = Vec::new();
        for i in 0..tu.num_diagnostics() {
            if let Some(diag) = tu.get_diagnostic(i) {
                let severity_val = diag.severity();
                let severity = if severity_val >= 3 {
                    Severity::Error
                } else if severity_val == 2 {
                    let option = diag.warning_option();
                    if is_fatal_warning(&option) {
                        Severity::Error
                    } else {
                        Severity::Warning
                    }
                } else if severity_val == 1 {
                    Severity::Note
                } else {
                    Severity::Ignored
                };

                if severity != Severity::Ignored {
                    let (file, line, col) = diag.location();
                    diagnostics.push(FrontendDiagnostic {
                        severity,
                        message: diag.message(),
                        file,
                        line,
                        column: col,
                    });
                }
            }
        }

        Ok(ParsedTranslationUnit {
            tu,
            root_cursor,
            diagnostics,
        })
    }
}
