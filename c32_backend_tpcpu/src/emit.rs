#[derive(Default)]
pub struct AsmBuilder {
    lines: Vec<String>,
}

impl AsmBuilder {
    pub fn line<S: Into<String>>(&mut self, line: S) {
        self.lines.push(line.into());
    }

    pub fn blank(&mut self) {
        if !self.lines.last().map(|s| s.is_empty()).unwrap_or(false) {
            self.lines.push(String::new());
        }
    }

    pub fn finish(self) -> String {
        self.lines.join("\n")
    }
}
