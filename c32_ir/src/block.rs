use crate::inst::{Inst, Terminator};
/// Basic block definition.
use c32_ir_base::BlockId;

/// a basic block is just a sequence of non-terminator instructions followed by one terminator.
/// - `terminator` must be set (every block ends with exactly one terminator).
/// - there are no phi-nodes (this is not SSA)
#[derive(Debug, Clone)]
pub struct Block {
    pub id: BlockId,
    pub insts: Vec<Inst>,
    pub terminator: Terminator,
}

impl Block {
    pub fn new(id: BlockId, terminator: Terminator) -> Self {
        Block {
            id,
            insts: Vec::new(),
            terminator,
        }
    }
    pub fn push(&mut self, inst: Inst) {
        self.insts.push(inst);
    }
}
