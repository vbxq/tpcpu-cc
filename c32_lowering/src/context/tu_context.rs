//! translation-unit-wide shared context

use c32_ir::Type;
use std::collections::HashMap;

/// read-only data shared across all functions in a translation unit
///
/// this is the "global" part that was previously cloned into each`FunctionContext`.
/// now by sharing it via `&TUContext`, we eliminate 5 HashMap clones per function and make the ownership explicit
pub struct TUContext {
    pub structs: HashMap<String, c32_ir::r#struct::StructDef>,
    pub globals: HashMap<String, Type>,
    pub func_return_types: HashMap<String, Type>,
    pub func_signatures: HashMap<String, (Vec<Type>, Type)>,
    pub variadic_functions: std::collections::HashSet<String>,
    pub enum_constants: HashMap<String, i64>,
    pub anon_type_map: HashMap<String, String>,
    pub typedef_map: HashMap<String, Type>,
}

impl TUContext {
    pub fn find_struct(&self, name: &str) -> Option<&c32_ir::r#struct::StructDef> {
        self.structs.get(name)
    }

    /// resovle a Clang anonymous type spelling to our synthetic name
    pub fn resolve_anon_type(&self, clang_spelling: &str) -> Option<&str> {
        self.anon_type_map.get(clang_spelling).map(|s| s.as_str())
    }

    pub fn find_global_type(&self, name: &str) -> Option<&Type> {
        self.globals.get(name)
    }

    pub fn get_func_return_type(&self, name: &str) -> Option<&Type> {
        self.func_return_types.get(name)
    }

    pub fn get_enum_constant(&self, name: &str) -> Option<i64> {
        self.enum_constants.get(name).copied()
    }

    pub fn is_variadic_function(&self, name: &str) -> bool {
        self.variadic_functions.contains(name)
    }

    pub fn get_func_as_fnptr_type(&self, name: &str) -> Option<Type> {
        self.func_signatures
            .get(name)
            .map(|(params, ret)| Type::FnPtr {
                params: params.clone(),
                ret: Box::new(ret.clone()),
            })
    }
}
