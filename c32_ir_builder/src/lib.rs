//! C32 IR builder helpers.
//! Provides ergonomic APIs for constructing IR programs.
//! By the way there's no validation logic here we assume well-formed inputs

use c32_ir::*;

/// Builder for creating a complete C32 program.
pub struct ProgramBuilder {
    program: Program,
}

impl ProgramBuilder {
    pub fn new() -> Self {
        ProgramBuilder {
            program: Program::new(),
        }
    }

    pub fn build(self) -> Program {
        self.program
    }

    pub fn add_function<F>(&mut self, name: &str, ret_ty: Type, f: F)
    where
        F: FnOnce(&mut Function),
    {
        let id = FuncId(self.program.functions.len() as u32);
        let mut func = Function::new(id, name.to_string(), ret_ty);
        f(&mut func);
        self.program.add_function(func);
    }

    pub fn add_global(&mut self, name: &str, ty: Type, init: GlobalInit, is_const: bool) {
        let id = GlobalId(self.program.globals.len() as u32);
        let global = Global {
            id,
            name: name.to_string(),
            ty,
            init,
            is_const,
        };
        self.program.add_global(global);
    }

    pub fn add_struct(&mut self, def: StructDef) {
        self.program.add_struct(def);
    }
}

impl Default for ProgramBuilder {
    fn default() -> Self {
        Self::new()
    }
}

/// Trait for converting values into IR operands.
pub trait IntoValue {
    fn into_value(self) -> Value;
}

impl IntoValue for LocalId {
    fn into_value(self) -> Value {
        Value::Local(self)
    }
}

impl IntoValue for i64 {
    fn into_value(self) -> Value {
        Value::Const(Const::Int(self))
    }
}

/// Helper for creating instruction lists concisely, alternative to verbose Vec<Inst> construction.
#[macro_export]
macro_rules! insts {
    () => { Vec::new() };
    ($($inst:expr),* $(,)?) => {
        {
            let mut v = Vec::new();
            $(v.push($inst);)*
            v
        }
    };
}
