//! low-level Clang bindings wrapper
//! this is just a minimal wrapper around libclang for parsing C source files

mod cursor;
mod cursor_children;
mod cursor_tokens;
mod diagnostic;
mod translation_unit;

use clang_sys::*;

pub use cursor::ClangCursor;
pub use cursor_children::CursorChildren;
pub use diagnostic::ClangDiagnostic;
pub use translation_unit::ClangTranslationUnit;

/// clang index wrapper
pub struct ClangIndex {
    pub index: CXIndex,
}

impl ClangIndex {
    /// create a new Clang index
    pub fn new() -> Result<Self, String> {
        let index = unsafe { clang_createIndex(0, 0) };
        if index.is_null() {
            return Err("failed to create clang index".to_string());
        }
        Ok(ClangIndex { index })
    }
}

impl Drop for ClangIndex {
    fn drop(&mut self) {
        unsafe {
            clang_disposeIndex(self.index);
        }
    }
}

/// helper to get string from CXString
pub fn cxstring_to_string(cxstr: CXString) -> String {
    unsafe {
        let c_str = clang_getCString(cxstr);
        if c_str.is_null() {
            return String::new();
        }
        let c_str_ref = std::ffi::CStr::from_ptr(c_str);
        let result = c_str_ref.to_string_lossy().into_owned();
        clang_disposeString(cxstr);
        result
    }
}

/// Extract location from CXSourceLocation
pub(super) fn extract_location(location: CXSourceLocation) -> (String, u32, u32) {
    unsafe {
        let mut file: CXFile = std::ptr::null_mut();
        let mut line: std::os::raw::c_uint = 0;
        let mut column: std::os::raw::c_uint = 0;
        let mut offset: std::os::raw::c_uint = 0;

        clang_getFileLocation(location, &mut file, &mut line, &mut column, &mut offset);

        let filename = if !file.is_null() {
            let cxstr = clang_getFileName(file);
            let result = cxstring_to_string(cxstr);
            result
        } else {
            String::new()
        };

        (filename, line, column)
    }
}
