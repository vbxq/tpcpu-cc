use crate::severity::Severity;

pub struct ColorConfig {
    pub enabled: bool,
}

impl ColorConfig {
    pub fn auto() -> Self {
        use std::io::IsTerminal;
        Self { enabled: std::io::stderr().is_terminal() }
    }

    pub fn always() -> Self {
        Self { enabled: true }
    }

    pub fn never() -> Self {
        Self { enabled: false }
    }

    fn wrap(&self, code: &str, text: &str) -> String {
        if self.enabled {
            format!("\x1b[{}m{}\x1b[0m", code, text)
        } else {
            text.to_string()
        }
    }

    pub fn blue(&self, text: &str) -> String {
        self.wrap("34;1", text)
    }

    pub fn bold(&self, text: &str) -> String {
        self.wrap("1", text)
    }

    pub fn severity(&self, sev: Severity, text: &str) -> String {
        match sev {
            Severity::Error => self.wrap("31;1", text),
            Severity::Warning => self.wrap("33;1", text),
            Severity::Help => self.wrap("36;1", text),
            Severity::Note => self.wrap("34;1", text),
        }
    }
}
