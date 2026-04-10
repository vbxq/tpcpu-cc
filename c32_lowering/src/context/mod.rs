//! maintains state during lowering

mod function_context;
mod lowering_context;
mod tu_context;

pub use function_context::FunctionContext;
pub use lowering_context::{ExternFunction, GlobalInfo, GlobalKind, LoweringContext};
pub use tu_context::TUContext;

/// trait for contexts that can resolve types for compile-time constant evaluation
/// implemented by both `LoweringContext` (global init) and `FunctionContext` (static local init) so that `target_sizeof` and `eval_const_int` can be shared.
pub trait ConstEvalContext {
    fn find_struct(&self, name: &str) -> Option<&c32_ir::r#struct::StructDef>;
    fn get_enum_constant(&self, name: &str) -> Option<i64>;
}

impl ConstEvalContext for LoweringContext {
    fn find_struct(&self, name: &str) -> Option<&c32_ir::r#struct::StructDef> {
        self.structs.get(name)
    }
    fn get_enum_constant(&self, name: &str) -> Option<i64> {
        self.enum_constants.get(name).copied()
    }
}

impl<'tu> ConstEvalContext for FunctionContext<'tu> {
    fn find_struct(&self, name: &str) -> Option<&c32_ir::r#struct::StructDef> {
        self.tu.find_struct(name)
    }
    fn get_enum_constant(&self, name: &str) -> Option<i64> {
        self.local_enum_constants
            .get(name)
            .copied()
            .or_else(|| self.tu.get_enum_constant(name))
    }
}

/// loop targets for `break` and `continue`.
#[derive(Debug, Clone, Copy)]
pub struct LoopTargets {
    pub break_target: c32_ir::BlockId,
    pub continue_target: c32_ir::BlockId,
}

/// info about a local variable
#[derive(Debug, Clone)]
pub struct LocalInfo {
    pub id: c32_ir::LocalId,
    pub name: String,
    pub ty: c32_ir::Type,
    pub is_param: bool,
}
