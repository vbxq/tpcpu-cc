use crate::block::Block;
/// function definition.
use c32_ir_base::{BlockId, FuncId, LocalId, Type};

/// a local variable declaration.
/// each local occupies a fixed slot on the stack frame, by the way parameters are also locals (they occupy slots below sbp)
#[derive(Debug, Clone)]
pub struct Local {
    pub id: LocalId,
    pub ty: Type,
    pub name: Option<String>,
}

/// a function definition.
/// # important stuff
/// - `params` are the first locals (their LocalIds are the first N locals)
/// - `locals` includes params and locally-declared variables
/// - `blocks` is non-empty, blocks[0] is the entry block
#[derive(Debug, Clone)]
pub struct Function {
    pub id: FuncId,
    pub name: String,
    pub ret_ty: Type,
    pub params: Vec<LocalId>,
    pub locals: Vec<Local>,
    pub blocks: Vec<Block>,
    /// true if this function accepts variadic arguments (`...`).
    pub is_variadic: bool,
}

impl Function {
    pub fn new(id: FuncId, name: String, ret_ty: Type) -> Self {
        Function {
            id,
            name,
            ret_ty,
            params: Vec::new(),
            locals: Vec::new(),
            blocks: Vec::new(),
            is_variadic: false,
        }
    }

    /// Declare a new local variable. Returns its LocalId.
    pub fn add_local(&mut self, ty: Type, name: Option<String>) -> LocalId {
        let id = LocalId(self.locals.len() as u32);
        self.locals.push(Local { id, ty, name });
        id
    }

    /// Declare a function parameter. Returns its LocalId.
    /// Parameters are locals that are also recorded in the params list.
    pub fn add_param(&mut self, ty: Type, name: Option<String>) -> LocalId {
        let id = self.add_local(ty, name);
        self.params.push(id);
        id
    }

    /// Add a basic block. Returns its BlockId.
    pub fn add_block(&mut self, terminator: crate::inst::Terminator) -> BlockId {
        let id = BlockId(self.blocks.len() as u32);
        self.blocks.push(Block::new(id, terminator));
        id
    }
}
