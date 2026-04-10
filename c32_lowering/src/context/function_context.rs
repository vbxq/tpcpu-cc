//! per function context for lowering a single function

mod block_management;
mod scope_management;

use super::tu_context::TUContext;
use c32_ir::{Block, BlockId, Inst, LocalId, Type};
use std::collections::HashMap;

/// context for lowering a single function.
/// holds a reference to the shared TU context plus function-local state.
pub struct FunctionContext<'tu> {
    /// shared translation-unit context (structs, globals, signatures, enums)
    pub tu: &'tu TUContext,

    pub name: String,
    pub ret_ty: Type,
    pub param_types: Vec<Type>,
    pub is_variadic: bool,
    /// Local variables (excluding parameters)
    pub locals: Vec<LocalId>,
    /// map from local name to LocalId
    pub(super) local_map: HashMap<String, LocalId>,
    /// map from LocalId to Type
    pub(super) local_types: HashMap<LocalId, Type>,
    /// next local ID
    pub(super) next_local: u32,

    /// next block ID counter
    pub(super) next_block: u32,
    /// current block ID
    pub(super) current_block: BlockId,
    /// finalized with terminator ?
    pub(super) current_block_finalized: bool,
    pub(super) blocks: Vec<Block>,
    /// instructions for current block  only valid if not finalized
    pub(super) current_insts: Vec<Inst>,
    // declared inside this function body
    pub(super) local_enum_constants: HashMap<String, i64>,

    /// active loop targets, innermost loop last
    pub(super) loop_targets: Vec<super::LoopTargets>,
    /// stack of break targets for switch statements (separate from loop targets)
    pub(super) switch_break_targets: Vec<BlockId>,
    /// unified break target stack, both loops and switches push here
    pub(super) break_target_stack: Vec<BlockId>,
    /// function-scoped C labels allocated during the pre-scan pass
    pub(super) label_blocks: HashMap<String, BlockId>,

    /// if this function uses sret (struct return by value), the LocalId of the hidden sret pointer parameter.
    /// return lowering uses this to emit MemCopy to the sret pointer instead of Ret
    pub sret_local: Option<LocalId>,

    /// the original struct return type (before sret transformation to Void)
    pub sret_struct_ty: Option<Type>,

    /// string literals encountered during function body lowering.
    /// each entry: (global_label_name, bytes_including_nul).
    pub pending_string_globals: Vec<(String, Vec<u8>)>,
    /// counter for unique string literal labels (initialized from LoweringContext)
    pub(super) string_label_counter: u32,

    /// static local variables promoted to globals during function body lowering
    /// each entry is a full Global definition to be flushed after function lowering
    pub pending_static_globals: Vec<c32_ir::Global>,

    /// maps local variable names to their mangled global names for static locals
    /// when lower_var_ref encounters a name in this map, it uses GlobalRef instead of Local.
    pub(super) static_local_aliases: HashMap<String, (String, Type)>,
}

impl<'tu> FunctionContext<'tu> {
    pub fn new(
        name: String,
        ret_ty: Type,
        param_types: Vec<Type>,
        param_names: &[Option<String>],
        tu: &'tu TUContext,
        string_label_start: u32,
        is_variadic: bool,
    ) -> Self {
        let mut ctx = FunctionContext {
            tu,
            name,
            ret_ty: ret_ty.clone(),
            param_types: param_types.clone(),
            is_variadic,
            locals: Vec::new(),
            local_map: HashMap::new(),
            local_types: HashMap::new(),
            next_local: 0,
            local_enum_constants: HashMap::new(),
            next_block: 1,
            current_block: BlockId(0),
            current_block_finalized: false,
            blocks: Vec::new(),
            current_insts: Vec::new(),
            sret_local: None,
            sret_struct_ty: None,
            loop_targets: Vec::new(),
            switch_break_targets: Vec::new(),
            break_target_stack: Vec::new(),
            label_blocks: HashMap::new(),
            pending_string_globals: Vec::new(),
            string_label_counter: string_label_start,
            pending_static_globals: Vec::new(),
            static_local_aliases: HashMap::new(),
        };

        // add parameters as locals
        for i in 0..param_types.len() {
            let local_id = ctx.next_local();
            let ty = param_types[i].clone();
            let name = param_names
                .get(i)
                .and_then(|n| n.as_ref())
                .map(|s| s.clone())
                .unwrap_or_else(|| format!("param_{}", i));
            ctx.local_map.insert(name, local_id);
            ctx.local_types.insert(local_id, ty);
            ctx.locals.push(local_id);
        }

        ctx
    }

    /// new local variable
    pub fn alloc_local(&mut self, name: &str, ty: Type) -> LocalId {
        let id = self.next_local();
        self.local_map.insert(name.to_string(), id);
        self.local_types.insert(id, ty.clone());
        self.locals.push(id);
        id
    }

    /// next local ID
    fn next_local(&mut self) -> LocalId {
        let id = LocalId(self.next_local);
        self.next_local += 1;
        id
    }

    pub fn get_local_type(&self, id: LocalId) -> Option<Type> {
        self.local_types.get(&id).cloned()
    }

    /// add a local variable with type
    pub fn add_local(&mut self, ty: Type, name: Option<String>) -> LocalId {
        let id = self.next_local();
        if let Some(n) = name {
            self.local_map.insert(n, id);
        }
        self.local_types.insert(id, ty.clone());
        self.locals.push(id);
        id
    }

    pub fn get_local(&self, name: &str) -> Option<LocalId> {
        self.local_map.get(name).copied()
    }

    /// add instruction to current block
    pub fn add_inst(&mut self, inst: Inst) {
        self.current_insts.push(inst);
    }

    /// get current instructionS
    pub fn current_insts(&self) -> &[Inst] {
        &self.current_insts
    }

    /// register a string literal and return the global label name
    /// the actual Global is stored in `pending_string_globals` and must be flushed to the Program after function lowering
    pub fn register_string_literal(&mut self, bytes: Vec<u8>) -> String {
        let name = format!("__c32__str_{}", self.string_label_counter);
        self.string_label_counter += 1;
        self.pending_string_globals.push((name.clone(), bytes));
        name
    }

    /// function name (for mangling static local names)
    pub fn function_name(&self) -> &str {
        &self.name
    }

    /// register a static local variable, promoting it to a global
    /// returns the mangled global name
    pub fn register_static_local(
        &mut self,
        local_name: &str,
        ty: Type,
        global: c32_ir::Global,
    ) -> String {
        let mangled = global.name.clone();
        self.static_local_aliases
            .insert(local_name.to_string(), (mangled.clone(), ty));
        self.pending_static_globals.push(global);
        mangled
    }

    /// look up a static local alias and returns (mangled_global_name, type) if found
    pub fn find_static_local(&self, name: &str) -> Option<&(String, Type)> {
        self.static_local_aliases.get(name)
    }

    /// returns the updated string label counter (for passing to the next function)
    pub fn string_label_counter(&self) -> u32 {
        self.string_label_counter
    }
}
