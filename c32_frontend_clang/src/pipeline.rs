//! frontend pipeline orchestration
//!
//! high-level types for frontend analysis results

use super::config::FrontendConfig;
use super::diagnostics::FrontendDiagnostic;
use super::error::{FrontendError, FrontendResult};
use super::translation_unit::{ParsedTranslationUnit, TranslationUnit};

/// A top-level declaration extracted from the AST
#[derive(Debug, Clone)]
pub struct TopLevelDecl {
    /// Kind of declaration
    pub kind: DeclKind,
    /// Name (if available)
    pub name: Option<String>,
    /// Type spelling (if available)
    pub type_spelling: Option<String>,
    /// (file, line, column)
    pub location: Option<(String, u32, u32)>,
    pub is_definition: bool,
    pub is_extern: bool,
}

/// Kind of declaration
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeclKind {
    Function,
    Variable,
    Struct,
    Union,
    Enum,
    Typedef,
    Unsupported,
}

#[allow(non_upper_case_globals)]
impl From<clang_sys::CXCursorKind> for DeclKind {
    fn from(kind: clang_sys::CXCursorKind) -> Self {
        use clang_sys::*;
        match kind {
            CXCursor_FunctionDecl => DeclKind::Function,
            CXCursor_VarDecl => DeclKind::Variable,
            CXCursor_StructDecl => DeclKind::Struct,
            CXCursor_UnionDecl => DeclKind::Union,
            CXCursor_EnumDecl => DeclKind::Enum,
            CXCursor_TypedefDecl => DeclKind::Typedef,
            _ => DeclKind::Unsupported,
        }
    }
}

impl TopLevelDecl {
    /// get a short description for debugging
    pub fn describe(&self) -> String {
        let kind_str = match self.kind {
            DeclKind::Function => "function",
            DeclKind::Variable => "variable",
            DeclKind::Struct => "struct",
            DeclKind::Union => "union",
            DeclKind::Enum => "enum",
            DeclKind::Typedef => "typedef",
            DeclKind::Unsupported => "unsupported",
        };

        let name = self.name.as_deref().unwrap_or("<anonymous>");
        let def_mark = if self.is_definition { " (def)" } else { "" };
        let extern_mark = if self.is_extern { " extern" } else { "" };

        format!("{}{}{}: {}", extern_mark, kind_str, def_mark, name)
    }
}

/// this is the main entry point for frontend operations
pub struct FrontendSession {
    config: FrontendConfig,
    parsed: Option<ParsedTranslationUnit>,
}

impl FrontendSession {
    /// Create a new frontend session
    pub fn new(config: FrontendConfig) -> Self {
        crate::init_libclang();
        Self {
            config,
            parsed: None,
        }
    }

    /// Parse the translation unit
    pub fn parse(&mut self) -> FrontendResult<()> {
        let parsed = TranslationUnit::from_config(&self.config)?;
        self.parsed = Some(parsed);
        Ok(())
    }

    /// get the parsed translation unit
    pub fn parsed(&self) -> Option<&ParsedTranslationUnit> {
        self.parsed.as_ref()
    }

    /// get diagnostics from the parsed TU
    pub fn diagnostics(&self) -> Vec<FrontendDiagnostic> {
        self.parsed
            .as_ref()
            .map(|p| p.diagnostics().to_vec())
            .unwrap_or_default()
    }

    /// Collect top-level declarations from the parsed TU
    pub fn collect_top_level_decls(&self) -> Vec<TopLevelDecl> {
        self.parsed
            .as_ref()
            .map(|p| p.top_level_decls())
            .unwrap_or_default()
    }

    /// Analyze the translation unit (prepares for lowering)
    pub fn analyze(&self) -> FrontendResult<AnalysisResult> {
        let parsed = self
            .parsed
            .as_ref()
            .ok_or_else(|| FrontendError::Internal("no parsed translation unit".to_string()))?;

        if parsed.has_errors() {
            return Err(FrontendError::CompilationErrors);
        }

        let decls = self.collect_top_level_decls();
        let has_structs = decls.iter().any(|d| d.kind == DeclKind::Struct);
        let has_functions = decls.iter().any(|d| d.kind == DeclKind::Function);
        let has_variables = decls.iter().any(|d| d.kind == DeclKind::Variable);
        let has_typedefs = decls.iter().any(|d| d.kind == DeclKind::Typedef);

        Ok(AnalysisResult {
            num_decls: decls.len(),
            decls,
            has_structs,
            has_functions,
            has_variables,
            has_typedefs,
        })
    }
}

/// Result of analyzing a translation unit
#[derive(Debug)]
pub struct AnalysisResult {
    /// Number of top-level declarations
    pub num_decls: usize,
    /// Top-level declarations
    pub decls: Vec<TopLevelDecl>,
    pub has_structs: bool,
    pub has_functions: bool,
    pub has_variables: bool,
    pub has_typedefs: bool,
}
