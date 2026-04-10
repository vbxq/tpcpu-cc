use crate::func::Function;
use crate::global::Global;
use crate::r#struct::StructDef;
/// Top-level program / module.
use c32_ir_base::{FuncId, GlobalId};

/// a complete C32 program.
/// contains all functions, globals, and struct definitions.
/// this is the unit passed from the Clang frontend to the TPCPU backend.
#[derive(Debug, Clone)]
pub struct Program {
    pub functions: Vec<Function>,
    pub globals: Vec<Global>,
    pub structs: Vec<StructDef>,
}

impl Program {
    pub fn new() -> Self {
        Program {
            functions: Vec::new(),
            globals: Vec::new(),
            structs: Vec::new(),
        }
    }

    /// Add a function. Returns its FuncId.
    pub fn add_function(&mut self, func: Function) -> FuncId {
        let id = func.id;
        debug_assert_eq!(id.0, self.functions.len() as u32);
        self.functions.push(func);
        id
    }

    /// Add a global. Returns its GlobalId.
    pub fn add_global(&mut self, global: Global) -> GlobalId {
        let id = global.id;
        debug_assert_eq!(id.0, self.globals.len() as u32);
        self.globals.push(global);
        id
    }

    /// Add a struct definition.
    pub fn add_struct(&mut self, def: StructDef) {
        self.structs.push(def);
    }

    /// Look up a struct definition by name.
    pub fn find_struct(&self, name: &str) -> Option<&StructDef> {
        self.structs.iter().find(|s| s.name == name)
    }

    /// Look up a function by name.
    pub fn find_function(&self, name: &str) -> Option<&Function> {
        self.functions.iter().find(|f| f.name == name)
    }

    /// Look up a global by name.
    pub fn find_global(&self, name: &str) -> Option<&Global> {
        self.globals.iter().find(|g| g.name == name)
    }
}

impl Default for Program {
    fn default() -> Self {
        Self::new()
    }
}
