use clang_sys::*;
use super::cxstring_to_string;
use super::extract_location;

pub struct ClangDiagnostic {
    diag: CXDiagnostic,
}

impl ClangDiagnostic {
    pub(super) fn new(diag: CXDiagnostic) -> Self {
        ClangDiagnostic { diag }
    }

    pub fn severity(&self) -> CXDiagnosticSeverity {
        unsafe { clang_getDiagnosticSeverity(self.diag) }
    }

    pub fn message(&self) -> String {
        unsafe {
            let cxstr = clang_getDiagnosticSpelling(self.diag);
            cxstring_to_string(cxstr)
        }
    }

    pub fn location(&self) -> (String, u32, u32) {
        unsafe {
            let location = clang_getDiagnosticLocation(self.diag);
            extract_location(location)
        }
    }

    pub fn warning_option(&self) -> String {
        unsafe {
            let cxstr = clang_getDiagnosticOption(self.diag, std::ptr::null_mut());
            cxstring_to_string(cxstr)
        }
    }
}

impl Drop for ClangDiagnostic {
    fn drop(&mut self) {
        unsafe {
            clang_disposeDiagnostic(self.diag);
        }
    }
}
