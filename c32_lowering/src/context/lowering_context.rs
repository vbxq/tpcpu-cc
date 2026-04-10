//! global lowering context, maintains state across the entire translation unit

use super::tu_context::TUContext;
use crate::errors::{LoweringError, LoweringResult};
use c32_ir::{FuncId, GlobalId, Type};
use std::collections::HashMap;

/// info about an extern function
#[derive(Debug, Clone)]
pub struct ExternFunction {
    pub name: String,
    pub ret_ty: Type,
    pub param_types: Vec<Type>,
}

/// minimal classification for a top-level global binding
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GlobalKind {
    Definition,
    Extern,
}

/// metadata stored for each global binding
#[derive(Debug, Clone)]
pub struct GlobalInfo {
    pub ty: Type,
    pub kind: GlobalKind,
    pub id: Option<GlobalId>,
}

/// Global lowering context
pub struct LoweringContext {
    /// map from global name to binding metadata
    global_map: HashMap<String, GlobalInfo>,
    /// map from function name to FuncId
    func_map: HashMap<String, FuncId>,
    /// next string literal label ID (shared across functions via FunctionContext)
    next_string_id: u32,
    next_global_id: u32,
    next_func_id: u32,
    extern_functions: HashMap<String, ExternFunction>,
    pub structs: HashMap<String, c32_ir::r#struct::StructDef>, // struct definition by name
    func_return_type_map: HashMap<String, Type>, // local funs
    func_param_type_map: HashMap<String, Vec<Type>>, // local functions, for function-to-pointer decay
    /// enum constant values: maps constant name (e.g. "RED") to its i64 value.
    pub(crate) enum_constants: HashMap<String, i64>,
    variadic_functions: std::collections::HashSet<String>,
    /// map from clang anonymous type spelling to our synthetic name, for example "union S::(anonymous at file:6:5)" -> "S__anon_0"
    pub anon_type_map: HashMap<String, String>,
    /// string literals generated during global initializer lowering, flushed to the program after all globals are lowered
    pub pending_global_strings: Vec<(String, Vec<u8>)>,
    /// typdef name -> resolved C32 type
    /// populated during first pass for typedef'd anonymous records/enums where clang's canonical type spelling is the bare typedef name
    pub typedef_map: HashMap<String, Type>,
}

impl LoweringContext {
    pub fn new() -> Self {
        LoweringContext {
            global_map: HashMap::new(),
            func_map: HashMap::new(),
            next_string_id: 0,
            next_global_id: 0,
            next_func_id: 0,
            extern_functions: HashMap::new(),
            structs: HashMap::new(),
            func_return_type_map: HashMap::new(),
            func_param_type_map: HashMap::new(),
            enum_constants: HashMap::new(),
            variadic_functions: std::collections::HashSet::new(),
            anon_type_map: HashMap::new(),
            pending_global_strings: Vec::new(),
            typedef_map: HashMap::new(),
        }
    }

    pub fn next_func_id(&mut self) -> u32 {
        let id = self.next_func_id;
        self.next_func_id += 1;
        id
    }

    pub fn next_global_id(&mut self) -> u32 {
        let id = self.next_global_id;
        self.next_global_id += 1;
        id
    }

    pub fn register_function(&mut self, name: &str, id: FuncId) {
        self.func_map.insert(name.to_string(), id);
    }

    pub fn register_func_return_type(&mut self, name: &str, ret_ty: Type) {
        self.func_return_type_map.insert(name.to_string(), ret_ty);
    }

    pub fn get_function(&self, name: &str) -> Option<FuncId> {
        self.func_map.get(name).copied()
    }

    /// check if a name refers to a known function (defined or extern)
    /// used by global initializer lowering to recognize function addresses in struct field initializers for exeample global fnptr dispatch tables
    pub fn is_known_function(&self, name: &str) -> bool {
        self.func_return_type_map.contains_key(name) || self.extern_functions.contains_key(name)
    }

    pub fn register_variadic(&mut self, name: &str) {
        self.variadic_functions.insert(name.to_string());
    }

    pub fn is_variadic_function(&self, name: &str) -> bool {
        self.variadic_functions.contains(name)
    }

    pub fn register_extern(&mut self, name: String, ret_ty: Type, param_types: Vec<Type>) {
        self.extern_functions.insert(
            name.clone(),
            ExternFunction {
                name,
                ret_ty,
                param_types,
            },
        );
    }

    pub fn get_extern(&self, name: &str) -> Option<&ExternFunction> {
        self.extern_functions.get(name)
    }

    pub fn is_local_function(&self, name: &str) -> bool {
        self.func_map.contains_key(name)
    }

    pub fn register_global_definition(
        &mut self,
        name: String,
        ty: Type,
        id: GlobalId,
    ) -> LoweringResult<()> {
        let existing = self.global_map.get(&name).cloned();
        if let Some(existing) = existing {
            if existing.ty != ty {
                return Err(LoweringError::TypeMismatch(format!(
                    "global '{}' previously declared with type {:?}, now {:?}",
                    name, existing.ty, ty
                )));
            }

            if matches!(existing.kind, GlobalKind::Definition) {
                return Err(LoweringError::UnsupportedStmt(format!(
                    "duplicate global definition: {}",
                    name
                )));
            }
        }

        self.global_map.insert(
            name,
            GlobalInfo {
                ty,
                kind: GlobalKind::Definition,
                id: Some(id),
            },
        );

        Ok(())
    }

    pub fn register_global_extern(&mut self, name: String, ty: Type) -> LoweringResult<()> {
        let existing = self.global_map.get(&name).cloned();
        if let Some(existing) = existing {
            if existing.ty != ty {
                return Err(LoweringError::TypeMismatch(format!(
                    "global '{}' previously declared with type {:?}, now {:?}",
                    name, existing.ty, ty
                )));
            }

            if matches!(existing.kind, GlobalKind::Definition) {
                return Ok(());
            }
        }

        self.global_map.insert(
            name,
            GlobalInfo {
                ty,
                kind: GlobalKind::Extern,
                id: None,
            },
        );

        Ok(())
    }

    /// get global metadata by name
    pub fn get_global(&self, name: &str) -> Option<&GlobalInfo> {
        self.global_map.get(name)
    }

    /// Build a TUContext snapshot for function lowering.
    /// this creates the shared context that all functions in the current TU can borrow.
    /// call this after all structs, globals, externs, and function signatures have been registered
    pub fn build_tu_context(&self) -> TUContext {
        let mut func_return_types = HashMap::new();
        for (name, ext) in &self.extern_functions {
            func_return_types.insert(name.clone(), ext.ret_ty.clone());
        }
        for (name, ty) in &self.func_return_type_map {
            func_return_types.insert(name.clone(), ty.clone());
        }

        let mut func_signatures = HashMap::new();
        for (name, ext) in &self.extern_functions {
            func_signatures.insert(name.clone(), (ext.param_types.clone(), ext.ret_ty.clone()));
        }
        for (name, ret_ty) in &self.func_return_type_map {
            let params = self
                .func_param_type_map
                .get(name)
                .cloned()
                .unwrap_or_default();
            func_signatures.insert(name.clone(), (params, ret_ty.clone()));
        }

        let globals = self
            .global_map
            .iter()
            .map(|(name, info)| (name.clone(), info.ty.clone()))
            .collect();

        TUContext {
            structs: self.structs.clone(),
            globals,
            func_return_types,
            func_signatures,
            enum_constants: self.enum_constants.clone(),
            variadic_functions: self.variadic_functions.clone(),
            anon_type_map: self.anon_type_map.clone(),
            typedef_map: self.typedef_map.clone(),
        }
    }

    pub fn register_func_param_types(&mut self, name: &str, param_types: Vec<Type>) {
        self.func_param_type_map
            .insert(name.to_string(), param_types);
    }

    pub fn register_enum_constant(&mut self, name: String, value: i64) {
        self.enum_constants.insert(name, value);
    }

    pub fn get_enum_constant(&self, name: &str) -> Option<i64> {
        self.enum_constants.get(name).copied()
    }

    /// returns the label name
    /// used for string literals in global struct/array initializers
    pub fn register_global_string_literal(&mut self, bytes: Vec<u8>) -> String {
        let name = format!("__c32__str_{}", self.next_string_id);
        self.next_string_id += 1;
        self.pending_global_strings.push((name.clone(), bytes));
        name
    }

    /// get the current string label counter (for initializing FunctionContext).
    pub fn string_label_counter(&self) -> u32 {
        self.next_string_id
    }
    pub fn set_string_label_counter(&mut self, counter: u32) {
        self.next_string_id = counter;
    }
    
    pub fn register_struct(&mut self, def: c32_ir::r#struct::StructDef) {
        self.structs.insert(def.name.clone(), def);
    }
    
    pub fn find_struct(&self, name: &str) -> Option<&c32_ir::r#struct::StructDef> {
        self.structs.get(name)
    }
}

impl Default for LoweringContext {
    fn default() -> Self {
        Self::new()
    }
}
