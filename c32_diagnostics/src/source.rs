use std::sync::Arc;

pub struct Source {
    pub name: String,
    lines: Vec<String>,
}

impl Source {
    pub fn from_file(path: impl Into<String>) -> Arc<Self> {
        let name = path.into();
        let lines = std::fs::read_to_string(&name)
            .unwrap_or_default()
            .lines()
            .map(|l| l.to_string())
            .collect();
        Arc::new(Self { name, lines })
    }

    pub fn with_content(name: impl Into<String>, content: impl Into<String>) -> Arc<Self> {
        let lines = content.into().lines().map(|l| l.to_string()).collect();
        Arc::new(Self { name: name.into(), lines })
    }

    pub fn anonymous() -> Arc<Self> {
        Arc::new(Self { name: String::new(), lines: Vec::new() })
    }

    pub fn get_line(&self, line: u32) -> &str {
        if line == 0 {
            return "";
        }
        self.lines.get((line - 1) as usize).map(|s| s.as_str()).unwrap_or("")
    }
}
