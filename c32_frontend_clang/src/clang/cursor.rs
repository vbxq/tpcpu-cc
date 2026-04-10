//! ClangCursor: core methods (kind through is_static_storage)

use clang_sys::*;
use super::cxstring_to_string;
use super::extract_location;
use super::cursor_children::CursorChildren;

// TODO:
/// minimal clang curser implementation
#[derive(Debug, Clone)]
pub struct ClangCursor {
    pub(super) cursor: CXCursor,
}

impl ClangCursor {
    /// create from a raw CXCursor.
    pub(super) fn from_raw(cursor: CXCursor) -> Self {
        ClangCursor { cursor }
    }

    /// get the kind of the cursor
    pub fn kind(&self) -> CXCursorKind {
        unsafe { clang_getCursorKind(self.cursor) }
    }

    /// get the spelling of the cursor
    pub fn spelling(&self) -> String {
        unsafe {
            let cxstr = clang_getCursorSpelling(self.cursor);
            cxstring_to_string(cxstr)
        }
    }

    /// get the source file path
    pub fn location(&self) -> Option<(String, u32, u32)> {
        unsafe {
            let location = clang_getCursorLocation(self.cursor);
            Some(extract_location(location))
        }
    }

    /// get the source extent for this cursor.
    pub fn extent(&self) -> Option<((String, u32, u32), (String, u32, u32))> {
        unsafe {
            let range = clang_getCursorExtent(self.cursor);
            let start = clang_getRangeStart(range);
            let end = clang_getRangeEnd(range);
            Some((extract_location(start), extract_location(end)))
        }
    }

    /// Check whether this cursor is a definition
    pub fn is_definition(&self) -> bool {
        unsafe { clang_isCursorDefinition(self.cursor) != 0 }
    }

    /// linkage kind for this cursor
    pub fn linkage(&self) -> clang_sys::CXLinkageKind {
        unsafe { clang_getCursorLinkage(self.cursor) }
    }

    /// underlying CXCursor
    #[allow(dead_code)]
    pub fn as_cxcursor(&self) -> CXCursor {
        self.cursor
    }

    /// check if cursor is valid, simplified check
    pub fn is_valid(&self) -> bool {
        !self.spelling().is_empty()
    }

    /// Get type spelling for this cursor (uses canonical type to get actual type)
    pub fn type_spelling(&self) -> Option<String> {
        use clang_sys::*;
        unsafe {
            let cx_type = clang_getCursorType(self.cursor);
            if cx_type.kind == CXType_Invalid {
                return None;
            }
            // canonical type here it's obviously critical for pointers, arrays, and so on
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

    /// Check if this cursor's type is a variadic function type (has `...` parameter).
    pub fn is_function_variadic(&self) -> bool {
        unsafe {
            let cx_type = clang_getCursorType(self.cursor);
            clang_isFunctionTypeVariadic(cx_type) != 0
        }
    }

    /// get function parameters from this cursor
    pub fn function_params(&self) -> Vec<(String, Option<String>)> {
        let mut params = Vec::new();
        // use collect_direct to avoid recursing into function pointer parameter declarations (which contain their own ParmDecl children for the pointed-to function's parameters).
        let mut children = self.children();
        let direct = children.collect_direct();
        for child in direct.iter() {
            if child.kind() == clang_sys::CXCursor_ParmDecl {
                let name = if child.spelling().is_empty() {
                    None
                } else {
                    Some(child.spelling())
                };
                let type_spelling = child.type_spelling();
                params.push((type_spelling.unwrap_or_else(|| "int".to_string()), name));
            }
        }

        params
    }

    /// get the value of an enum constant declaration.
    /// Returns Some(value) if this cursor is a CXCursor_EnumConstantDecl, None otherwise.
    pub fn enum_constant_value(&self) -> Option<i64> {
        unsafe {
            if clang_getCursorKind(self.cursor) == CXCursor_EnumConstantDecl {
                Some(clang_getEnumConstantDeclValue(self.cursor) as i64)
            } else {
                None
            }
        }
    }

    /// Evaluate this cursor as a constant expression
    /// `clang_Cursor_Evaluate` to compute the value of integer constants, enum constants, and other compile time evaluable expressions
    /// returns `Some(value)` for integer results, and `None` otherwise.
    pub fn evaluate_as_int(&self) -> Option<i64> {
        unsafe {
            let result = clang_Cursor_Evaluate(self.cursor);
            if result.is_null() {
                return None;
            }
            let kind = clang_EvalResult_getKind(result);
            let value = if kind == CXEval_Int {
                Some(clang_EvalResult_getAsLongLong(result) as i64)
            } else {
                None
            };
            clang_EvalResult_dispose(result);
            value
        }
    }

    /// cursor as a floating-point constant expression.
    /// uses `clang_Cursor_Evaluate` & `clang_EvalResult_getAsDouble`.
    /// returns `Some(value)` for float results, `None` otherwise.
    pub fn evaluate_as_float(&self) -> Option<f64> {
        unsafe {
            let result = clang_Cursor_Evaluate(self.cursor);
            if result.is_null() {
                return None;
            }
            let kind = clang_EvalResult_getKind(result);
            let value = if kind == CXEval_Float {
                Some(clang_EvalResult_getAsDouble(result) as f64)
            } else {
                None
            };
            clang_EvalResult_dispose(result);
            value
        }
    }

    /// get the storage class of this cursor
    /// returns true if the cursor has `extern` storage class
    pub fn is_extern_storage(&self) -> bool {
        unsafe { clang_Cursor_getStorageClass(self.cursor) == CX_SC_Extern }
    }

    /// returns true if the cursor has `static` storage class
    pub fn is_static_storage(&self) -> bool {
        unsafe { clang_Cursor_getStorageClass(self.cursor) == CX_SC_Static }
    }

    /// Get the unary operator spelling for a UnaryOperator cursor using libclang's dedicated opcode API
    pub fn unary_operator_spelling(&self) -> Option<String> {
        unsafe {
            if clang_getCursorKind(self.cursor) != CXCursor_UnaryOperator {
                return None;
            }
            let kind = clang_getCursorUnaryOperatorKind(self.cursor);
            if kind == CXUnaryOperator_Invalid {
                return None;
            }
            let spelling = cxstring_to_string(clang_getUnaryOperatorKindSpelling(kind));
            if spelling.is_empty() {
                None
            } else {
                Some(spelling)
            }
        }
    }

    /// get the binary operator spelling for a BinaryOperator cursor
    pub fn binary_operator_spelling(&self) -> Option<String> {
        unsafe {
            if clang_getCursorKind(self.cursor) != CXCursor_BinaryOperator {
                return None;
            }
            let kind = clang_getCursorBinaryOperatorKind(self.cursor);
            if kind == CXBinaryOperator_Invalid {
                return None;
            }
            let spelling = cxstring_to_string(clang_getBinaryOperatorKindSpelling(kind));
            if spelling.is_empty() {
                None
            } else {
                Some(spelling)
            }
        }
    }

    /// visit all children of this cursor using libclang's visitor
    /// returns an iterator like access to children
    pub fn children(&self) -> CursorChildren {
        CursorChildren::new(self.cursor)
    }
}
