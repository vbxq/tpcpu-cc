//! ClangCursor impl: token-related methods
//! (first_token, all_tokens, operator_token, trailing_incdec_token)

use clang_sys::*;
use std::os::raw::c_uint;
use super::cxstring_to_string;
use super::cursor::ClangCursor;

impl ClangCursor {
    /// get the first token text at this cursor's location
    ///
    /// `clang_tokenize` to get the actual source token, (we used to reread the entire file before...).
    pub fn first_token(&self) -> Option<String> {
        unsafe {
            let range = clang_getCursorExtent(self.cursor);
            let tu = clang_Cursor_getTranslationUnit(self.cursor);
            if tu.is_null() {
                return None;
            }

            let mut tokens: *mut CXToken = std::ptr::null_mut();
            let mut num_tokens: c_uint = 0;
            clang_tokenize(tu, range, &mut tokens, &mut num_tokens);

            if tokens.is_null() || num_tokens == 0 {
                return None;
            }

            let first = clang_getTokenSpelling(tu, *tokens);
            let result = cxstring_to_string(first);

            clang_disposeTokens(tu, tokens, num_tokens);

            if result.is_empty() {
                None
            } else {
                Some(result)
            }
        }
    }

    /// Return all token spellings for this cursor's source range.
    pub fn all_tokens(&self) -> Vec<String> {
        unsafe {
            let range = clang_getCursorExtent(self.cursor);
            let tu = clang_Cursor_getTranslationUnit(self.cursor);
            if tu.is_null() {
                return Vec::new();
            }

            let mut tokens: *mut CXToken = std::ptr::null_mut();
            let mut num_tokens: c_uint = 0;
            clang_tokenize(tu, range, &mut tokens, &mut num_tokens);

            if tokens.is_null() || num_tokens == 0 {
                return Vec::new();
            }

            let mut result = Vec::with_capacity(num_tokens as usize);
            for i in 0..num_tokens {
                let token = *tokens.add(i as usize);
                let spelling = cxstring_to_string(clang_getTokenSpelling(tu, token));
                result.push(spelling);
            }

            clang_disposeTokens(tu, tokens, num_tokens);
            result
        }
    }

    /// Get the operator token for a UnaryOperator or BinaryOperator cursor.
    /// returns the first punctuation token in this cursor's source range.
    /// for most unary operators this IS the operator (-, !, ~, &, *, ++, --).
    /// for postfix ++ / -- on member expressions the first punct is -> or ( which is *not* the operator, i use `trailing_incdec_token()` in that case.
    pub fn operator_token(&self) -> Option<String> {
        unsafe {
            let range = clang_getCursorExtent(self.cursor);
            let tu = clang_Cursor_getTranslationUnit(self.cursor);
            if tu.is_null() {
                return None;
            }
            let mut tokens: *mut CXToken = std::ptr::null_mut();
            let mut num_tokens: c_uint = 0;
            clang_tokenize(tu, range, &mut tokens, &mut num_tokens);
            if tokens.is_null() || num_tokens == 0 {
                return None;
            }

            // for unary ops: find the first punctuation token
            let mut result = None;
            for i in 0..num_tokens {
                let token = *tokens.add(i as usize);
                let kind = clang_getTokenKind(token);
                if kind == CXToken_Punctuation {
                    let spelling = cxstring_to_string(clang_getTokenSpelling(tu, token));
                    if !spelling.is_empty() {
                        result = Some(spelling);
                        break;
                    }
                }
            }

            clang_disposeTokens(tu, tokens, num_tokens);
            result
        }
    }

    /// scan the last tokens of this cursor's source range for `++` or `--`.
    /// used for postfix `++`/`--` on member expressions where the first punctuation is `->` or `(` (from the operand, not the operator):
    /// `p->val++`   -> first punct `->`, last incdec `++`
    ///  (*p).val++` -> first punct `(`,  last incdec `++`
    pub fn trailing_incdec_token(&self) -> Option<String> {
        unsafe {
            let range = clang_getCursorExtent(self.cursor);
            let tu = clang_Cursor_getTranslationUnit(self.cursor);
            if tu.is_null() {
                return None;
            }
            let mut tokens: *mut CXToken = std::ptr::null_mut();
            let mut num_tokens: c_uint = 0;
            clang_tokenize(tu, range, &mut tokens, &mut num_tokens);
            if tokens.is_null() || num_tokens == 0 {
                return None;
            }

            // scan tokens in reverse order looking for ++ or --
            let mut result = None;
            for i in (0..num_tokens).rev() {
                let token = *tokens.add(i as usize);
                let kind = clang_getTokenKind(token);
                if kind == CXToken_Punctuation {
                    let spelling = cxstring_to_string(clang_getTokenSpelling(tu, token));
                    if spelling == "++" || spelling == "--" {
                        result = Some(spelling);
                        break;
                    }
                    // a non-incdec punctuation at the end -> no trailing incdec
                    break;
                }
                // an identifier at the end -> keep looking back
                // like : `p->val++` has `val` then `++`)
            }

            clang_disposeTokens(tu, tokens, num_tokens);
            result
        }
    }
}
