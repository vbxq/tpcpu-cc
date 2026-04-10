#[derive(Debug, Clone)]
pub struct Span {
    pub line: u32,
    pub column: u32,
    pub end_line: u32,
    pub end_col: u32,
}

impl Span {
    pub fn new(line: u32, column: u32, end_line: u32, end_col: u32) -> Self {
        Self { line, column, end_line, end_col }
    }

    pub fn point(line: u32, column: u32) -> Self {
        let end_col = column.saturating_add(1);
        Self { line, column, end_line: line, end_col }
    }

    pub fn single_line(line: u32, column: u32, end_col: u32) -> Self {
        Self { line, column, end_line: line, end_col }
    }
}
