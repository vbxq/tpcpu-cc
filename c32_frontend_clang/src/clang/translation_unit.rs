//! ClangTranslationUnit: parse and inspect a translation unit

use clang_sys::*;
use std::ffi::CString;
use std::os::raw::c_int;

use super::cursor::ClangCursor;
use super::diagnostic::ClangDiagnostic;
use super::ClangIndex;

/// Result of parsing a translation unit
pub struct ClangTranslationUnit {
    pub tu: CXTranslationUnit,
}

impl std::fmt::Debug for ClangTranslationUnit {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ClangTranslationUnit")
            .field("tu", &format!("{:p}", self.tu))
            .finish()
    }
}

impl ClangTranslationUnit {
    /// Parse a translation unit from arguments
    pub fn parse(index: &ClangIndex, args: &[String]) -> Result<Self, String> {
        if args.is_empty() {
            return Err("no arguments provided to clang_parseTranslationUnit2".to_string());
        }

        // find the source file (last argument)
        let source_file = args.last().ok_or("No source file")?;
        let source_cstr = CString::new(source_file.as_str()).unwrap();

        // build command line arguments (excluding the source file)
        let cstrings: Vec<CString> = args[..args.len() - 1]
            .iter()
            .filter(|s| !s.is_empty())
            .map(|s| CString::new(s.as_str()).unwrap())
            .collect();

        let cxargs: Vec<*const std::os::raw::c_char> =
            cstrings.iter().map(|s| s.as_ptr()).collect();

        let mut tu: CXTranslationUnit = std::ptr::null_mut();
        let error = unsafe {
            clang_parseTranslationUnit2(
                index.index,
                source_cstr.as_ptr(),
                if !cxargs.is_empty() {
                    cxargs.as_ptr()
                } else {
                    std::ptr::null()
                },
                cxargs.len() as c_int,
                std::ptr::null_mut(),
                0,
                0,
                &mut tu,
            )
        };

        if error != CXError_Success && tu.is_null() {
            return Err(format!(
                "[err] failed to parse translation unit: {:?}",
                error
            ));
        }

        Ok(ClangTranslationUnit { tu })
    }

    /// get the number of diagnostics
    pub fn num_diagnostics(&self) -> usize {
        unsafe { clang_getNumDiagnostics(self.tu) as usize }
    }

    /// get a diagnostic by index
    pub fn get_diagnostic(&self, index: usize) -> Option<ClangDiagnostic> {
        if index < self.num_diagnostics() {
            unsafe {
                let diag = clang_getDiagnostic(self.tu, index as u32);
                Some(ClangDiagnostic::new(diag))
            }
        } else {
            None
        }
    }

    /// get the cursor for the translation unit
    pub fn get_cursor(&self) -> ClangCursor {
        unsafe {
            ClangCursor::from_raw(clang_getTranslationUnitCursor(self.tu))
        }
    }
}

impl Drop for ClangTranslationUnit {
    fn drop(&mut self) {
        unsafe {
            clang_disposeTranslationUnit(self.tu);
        }
    }
}
