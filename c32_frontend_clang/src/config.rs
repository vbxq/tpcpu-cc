//! frontend configuration

/// Configuration for the Clang frontend
#[derive(Debug, Clone)]
pub struct FrontendConfig {
    pub input_file: String,
    /// additional include directories
    pub include_dirs: Vec<String>,
    /// Preprocessor defines
    pub defines: Vec<(String, Option<String>)>,
    /// unsupported features, warnings, etc.
    pub clang_args: Vec<String>,
    /// whether to treat as C99
    pub c99: bool,
    /// whether to treat as freestanding target or not
    pub freestanding: bool,
}

impl FrontendConfig {
    pub fn new(input_file: impl Into<String>) -> Self {
        Self {
            input_file: input_file.into(),
            include_dirs: Vec::new(),
            defines: Vec::new(),
            clang_args: Vec::new(),
            c99: true,
            freestanding: false,
        }
    }

    /// Add an include directory
    pub fn add_include(&mut self, dir: impl Into<String>) -> &mut Self {
        self.include_dirs.push(dir.into());
        self
    }

    /// Add a preprocessor define
    pub fn add_define(&mut self, name: impl Into<String>, value: Option<String>) -> &mut Self {
        self.defines.push((name.into(), value));
        self
    }

    pub fn build_clang_args(&self) -> Vec<String> {
        let mut args = vec![
            "-x".to_string(),
            "c".to_string(),
            "-fsyntax-only".to_string(),
            "-nobuiltininc".to_string(),
            "-m32".to_string(),
            "-Wno-everything".to_string(),
            "-Wint-conversion".to_string(),
            "-Wincompatible-pointer-types".to_string(),
            "-Wimplicit-function-declaration".to_string(),
            "-Wreturn-type".to_string(),
            "-Wimplicit-int".to_string(),
            "-Wformat".to_string(),
            "-Wformat-extra-args".to_string(),
            "-Wformat-insufficient-args".to_string(),
            "-Wnonnull".to_string(),
            "-Wbool-conversion".to_string(),
            "-Wvoid-pointer-to-int-cast".to_string(),
            "-Warray-bounds".to_string(),
            "-Wdivision-by-zero".to_string(),
        ];

        for dir in &self.include_dirs {
            args.push(format!("-I{}", dir));
        }

        for (name, value) in &self.defines {
            if let Some(v) = value {
                args.push(format!("-D{}={}", name, v));
            } else {
                args.push(format!("-D{}", name));
            }
        }
        args.extend(self.clang_args.clone());
        args.push(self.input_file.clone());
        args
    }
}
