//! CursorChildren: child traversal for ClangCursor

use clang_sys::*;
use super::cursor::ClangCursor;

/// iterator-like struct for traversing cursor children
pub struct CursorChildren {
    cursor: CXCursor,
    visited: Vec<ClangCursor>,
    index: usize,
}

impl CursorChildren {
    /// Create a new CursorChildren for the given raw CXCursor.
    pub(super) fn new(cursor: CXCursor) -> Self {
        CursorChildren {
            cursor,
            visited: Vec::new(),
            index: 0,
        }
    }

    // TODO: performance
    /// Collect all children (this is simple but.. not really efficient for large ASTs)
    pub fn collect_all(&mut self) -> Vec<ClangCursor> {
        if !self.visited.is_empty() {
            return self.visited.clone();
        }

        unsafe extern "C" fn visitor(
            cx_cursor: CXCursor,
            _parent: CXCursor,
            client_data: CXClientData,
        ) -> CXChildVisitResult {
            let visited = unsafe { &mut *(client_data as *mut Vec<ClangCursor>) };
            visited.push(ClangCursor::from_raw(cx_cursor));
            CXChildVisit_Recurse
        }

        unsafe {
            let mut children: Vec<ClangCursor> = Vec::new();
            // direct cast to function pointer (it's just becaue it's more compatible with libclang-sys)
            let visitor_ptr: CXCursorVisitor = std::mem::transmute(visitor as *const ());
            // rust
            clang_visitChildren(self.cursor, visitor_ptr, &mut children as *mut _ as *mut _);
            self.visited = children.clone();
            children
        }
    }

    /// collect only direct children, without recursing into grandchildren
    pub fn collect_direct(&mut self) -> Vec<ClangCursor> {
        if !self.visited.is_empty() {
            return self.visited.clone();
        }

        // TODO: duplicate code aa
        unsafe extern "C" fn visitor(
            cx_cursor: CXCursor,
            _parent: CXCursor,
            client_data: CXClientData,
        ) -> CXChildVisitResult {
            let visited = unsafe { &mut *(client_data as *mut Vec<ClangCursor>) };
            visited.push(ClangCursor::from_raw(cx_cursor));
            CXChildVisit_Continue
        }

        unsafe {
            let mut children: Vec<ClangCursor> = Vec::new();
            let visitor_ptr: CXCursorVisitor = std::mem::transmute(visitor as *const ());
            clang_visitChildren(self.cursor, visitor_ptr, &mut children as *mut _ as *mut _);
            self.visited = children.clone();
            children
        }
    }

    /// get next child (for iteration)
    pub fn next(&mut self) -> Option<ClangCursor> {
        if self.visited.is_empty() {
            self.collect_all();
        }
        if self.index < self.visited.len() {
            let result = self.visited[self.index].clone();
            self.index += 1;
            Some(result)
        } else {
            None
        }
    }
}
