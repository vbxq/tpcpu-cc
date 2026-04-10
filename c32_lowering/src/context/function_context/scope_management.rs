//! scope, control flow, and TU-delegated lookups for FunctionContext

use super::FunctionContext;
use crate::errors::{LoweringError, LoweringResult};
use c32_ir::{BlockId, Type};

impl<'tu> FunctionContext<'tu> {
    /// push loop targets for a newly entered loop.
    pub fn push_loop_targets(&mut self, break_target: BlockId, continue_target: BlockId) {
        self.loop_targets.push(super::super::LoopTargets {
            break_target,
            continue_target,
        });
        self.break_target_stack.push(break_target);
    }

    /// pop the innermost loop targets.
    pub fn pop_loop_targets(&mut self) {
        self.loop_targets.pop();
        self.break_target_stack.pop();
    }

    /// get the current break target, if inside a loop.
    pub fn current_break_target(&self) -> Option<BlockId> {
        self.loop_targets.last().map(|targets| targets.break_target)
    }

    /// get the current continue target, if inside a loop.
    pub fn current_continue_target(&self) -> Option<BlockId> {
        self.loop_targets
            .last()
            .map(|targets| targets.continue_target)
    }

    // ~~~~~ Delegated lookups to TU context ~~~~~~
    /// find a struct definition by name
    pub fn find_struct(&self, name: &str) -> Option<&c32_ir::r#struct::StructDef> {
        self.tu.find_struct(name)
    }

    /// a global type by name.
    pub fn find_global_type(&self, name: &str) -> Option<Type> {
        self.tu.find_global_type(name).cloned()
    }

    /// return type of a known function
    pub fn get_func_return_type(&self, name: &str) -> Option<Type> {
        self.tu.get_func_return_type(name).cloned()
    }

    /// full function signature (param types, return type) for a known function
    pub fn get_func_signature(&self, name: &str) -> Option<(Vec<Type>, Type)> {
        self.tu.func_signatures.get(name).cloned()
    }

    /// look up an enum constant by name.
    /// checks local (function-scoped) enums first, then TU-level enums
    pub fn get_enum_constant(&self, name: &str) -> Option<i64> {
        self.local_enum_constants
            .get(name)
            .copied()
            .or_else(|| self.tu.get_enum_constant(name))
    }

    /// register an enum constant (for local enum declarations inside function bodies)
    /// local enums are stored in the function context's own map so they don't require mutation of the shared TU context
    pub fn register_enum_constant(&mut self, name: String, value: i64) {
        self.local_enum_constants.insert(name, value);
    }

    pub fn push_switch_break_target(&mut self, target: BlockId) {
        self.switch_break_targets.push(target);
        self.break_target_stack.push(target);
    }

    pub fn pop_switch_break_target(&mut self) {
        self.switch_break_targets.pop();
        self.break_target_stack.pop();
    }

    /// get the current break target from the unified scope stack.
    pub fn current_break_target_any(&self) -> Option<BlockId> {
        self.break_target_stack.last().copied()
    }

    /// register a function-scoped label and assign it a block
    pub fn register_label_block(&mut self, name: String, id: BlockId) -> LoweringResult<()> {
        if self.label_blocks.insert(name.clone(), id).is_some() {
            return Err(LoweringError::UnsupportedStmt(format!(
                "duplicate label '{}'",
                name
            )));
        }
        Ok(())
    }

    pub fn get_label_block(&self, name: &str) -> Option<BlockId> {
        self.label_blocks.get(name).copied()
    }

    /// get the FnPtr type for a known function (for function-to-pointer decay)
    pub fn get_func_as_fnptr_type(&self, name: &str) -> Option<Type> {
        self.tu.get_func_as_fnptr_type(name)
    }
}
