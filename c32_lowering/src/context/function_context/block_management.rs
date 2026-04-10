//! block and terminator management for FunctionContext

use super::FunctionContext;
use c32_ir::{Block, BlockId, Terminator};

impl<'tu> FunctionContext<'tu> {
    /// start a new basic block (NOT finalized yet)
    pub fn start_new_block(&mut self, id: BlockId) {
        self.current_block = id;
        self.current_insts = Vec::new();
        self.current_block_finalized = false;
    }

    /// check if current block has been finalized with a terminator
    pub fn has_terminator(&self) -> bool {
        self.current_block_finalized
    }

    /// get current block ID
    pub fn current_block(&self) -> BlockId {
        self.current_block
    }

    /// generate next block ID
    pub fn next_block_id(&mut self) -> BlockId {
        let id = BlockId(self.next_block);
        self.next_block += 1;
        id
    }

    /// finalize current block with terminator
    pub fn finalize_block(&mut self, terminator: Terminator) {
        let block = Block {
            id: self.current_block,
            insts: std::mem::take(&mut self.current_insts),
            terminator,
        };
        self.blocks.push(block);
    }

    /// get all blocks (including current block if not finalized)
    pub fn into_blocks(self) -> Vec<Block> {
        let mut blocks = self.blocks;
        if !self.current_block_finalized && !self.current_insts.is_empty() {
            let block = Block {
                id: self.current_block,
                insts: self.current_insts,
                terminator: Terminator::RetVoid,
            };
            blocks.push(block);
        }
        blocks
    }

    /// convert current instructions to a block with given terminator
    pub fn to_block(&self) -> Block {
        Block {
            id: self.current_block,
            insts: self.current_insts.clone(),
            terminator: Terminator::RetVoid,
        }
    }

    /// set terminator for current block (finalizes it)
    pub fn set_terminator(&mut self, terminator: Terminator) {
        if self.current_block_finalized {
            self.update_last_terminator(terminator);
        } else {
            let block = Block {
                id: self.current_block,
                insts: std::mem::take(&mut self.current_insts),
                terminator,
            };
            self.blocks.push(block);
            self.current_block_finalized = true;
        }
    }

    /// replace the last block's terminator
    pub fn update_last_terminator(&mut self, terminator: Terminator) {
        if let Some(last) = self.blocks.last_mut() {
            last.terminator = terminator;
        }
    }

    /// check if we have a "current" block that's being built (not yet finalized)
    pub fn has_current_block(&self) -> bool {
        !self.current_block_finalized
    }
}
