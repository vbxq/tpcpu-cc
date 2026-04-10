//! IR validation pass.
//!
//! Validates a `Program` for structural and semantic correctness before
//! handing it off to the backend.  Run after lowering, before codegen.
//!
//! This is **not** a type-checker (yet) ! it catches broken references, missing
//! blocks, undefined locals, and other invariants that would otherwise
//! surface as cryptic backend errors or silent miscompilation.

use crate::Function;
use crate::Program;
use c32_ir_base::{BlockId, LocalId};
use std::collections::HashSet;
use std::fmt;

/// A single validation error.
#[derive(Debug, Clone)]
pub struct ValidationError {
    pub function: String,
    pub block: Option<BlockId>,
    pub message: String,
}

impl fmt::Display for ValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.block {
            Some(bid) => write!(
                f,
                "IR validation error in function '{}', block {}: {}",
                self.function, bid.0, self.message
            ),
            None => write!(
                f,
                "IR validation error in function '{}': {}",
                self.function, self.message
            ),
        }
    }
}

/// Validate an entire program.  Returns an empty Vec on success.
pub fn validate_program(program: &Program) -> Vec<ValidationError> {
    let mut errors = Vec::new();

    let global_names: HashSet<&str> = program.globals.iter().map(|g| g.name.as_str()).collect();
    let func_names: HashSet<&str> = program.functions.iter().map(|f| f.name.as_str()).collect();
    let struct_names: HashSet<&str> = program.structs.iter().map(|s| s.name.as_str()).collect();
    for func in &program.functions {
        validate_function(func, &global_names, &func_names, &struct_names, &mut errors);
    }

    errors
}

fn validate_function(
    func: &Function,
    global_names: &HashSet<&str>,
    func_names: &HashSet<&str>,
    struct_names: &HashSet<&str>,
    errors: &mut Vec<ValidationError>,
) {
    let fname = &func.name;

    if func.blocks.is_empty() {
        errors.push(ValidationError {
            function: fname.clone(),
            block: None,
            message: "function has no blocks".into(),
        });
        return; // nothing else to check
    }

    let valid_locals: HashSet<LocalId> = func.locals.iter().map(|l| l.id).collect();
    let valid_blocks: HashSet<BlockId> = func.blocks.iter().map(|b| b.id).collect();

    for block in &func.blocks {
        super::validate_inst::validate_block(
            fname,
            block,
            &valid_locals,
            &valid_blocks,
            global_names,
            func_names,
            struct_names,
            errors,
        );
    }
}


#[cfg(test)]
mod tests {
    use super::*;
    use crate::*;
    use c32_ir_base::*;

    fn make_minimal_program() -> Program {
        let mut p = Program::new();
        let mut f = Function::new(FuncId(0), "main".into(), Type::I32);
        f.add_param(Type::I32, None);
        let local = f.add_local(Type::I32, Some("x".into()));
        let mut blk = Block::new(
            BlockId(0),
            Terminator::Ret {
                ty: Type::I32,
                value: Value::Local(local),
            },
        );
        blk.push(Inst::Const {
            result: local,
            ty: Type::I32,
            value: Value::Const(Const::Int(42)),
        });
        f.blocks.push(blk);
        p.add_function(f);
        p
    }

    #[test]
    fn valid_program_produces_no_errors() {
        let p = make_minimal_program();
        let errors = validate_program(&p);
        assert!(errors.is_empty(), "expected no errors, got: {:?}", errors);
    }

    #[test]
    fn missing_block_detected() {
        let mut p = Program::new();
        let mut f = Function::new(FuncId(0), "test".into(), Type::Void);
        let blk = Block::new(
            BlockId(0),
            Terminator::Jump {
                target: BlockId(99),
            },
        );
        f.blocks.push(blk);
        p.add_function(f);

        let errors = validate_program(&p);
        assert!(!errors.is_empty());
        assert!(errors[0].message.contains("undefined block"));
    }

    #[test]
    fn undefined_local_detected() {
        let mut p = Program::new();
        let mut f = Function::new(FuncId(0), "test".into(), Type::Void);
        let mut blk = Block::new(BlockId(0), Terminator::RetVoid);
        blk.push(Inst::Const {
            result: LocalId(99),
            ty: Type::I32,
            value: Value::Const(Const::Int(0)),
        });
        f.blocks.push(blk);
        p.add_function(f);

        let errors = validate_program(&p);
        assert!(!errors.is_empty());
        assert!(errors[0].message.contains("undefined local"));
    }

    #[test]
    fn empty_function_detected() {
        let mut p = Program::new();
        let f = Function::new(FuncId(0), "empty".into(), Type::Void);
        p.add_function(f);

        let errors = validate_program(&p);
        assert!(!errors.is_empty());
        assert!(errors[0].message.contains("no blocks"));
    }

    #[test]
    fn unknown_struct_in_field_addr_detected() {
        let mut p = Program::new();
        let mut f = Function::new(FuncId(0), "test".into(), Type::Void);
        let base = f.add_local(Type::Ptr(Box::new(Type::Struct("Point".into()))), None);
        let result = f.add_local(Type::Ptr(Box::new(Type::I32)), None);
        let mut blk = Block::new(BlockId(0), Terminator::RetVoid);
        blk.push(Inst::FieldAddr {
            result,
            struct_name: "NoSuchStruct".into(),
            base: Value::Local(base),
            field_index: 0,
        });
        f.blocks.push(blk);
        p.add_function(f);

        let errors = validate_program(&p);
        assert!(!errors.is_empty());
        assert!(errors[0].message.contains("unknown struct"));
    }

    #[test]
    fn unknown_global_addr_detected() {
        let mut p = Program::new();
        let mut f = Function::new(FuncId(0), "test".into(), Type::Void);
        let result = f.add_local(Type::U32, None);
        let mut blk = Block::new(BlockId(0), Terminator::RetVoid);
        blk.push(Inst::GlobalAddr {
            result,
            name: "nonexistent_global".into(),
        });
        f.blocks.push(blk);
        p.add_function(f);

        let errors = validate_program(&p);
        assert!(!errors.is_empty());
        assert!(errors[0].message.contains("unknown global"));
    }
}
