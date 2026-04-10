
use crate::{Block, Const, Inst, Terminator, Value};
use c32_ir_base::{BlockId, LocalId};
use std::collections::HashSet;

use super::validate::ValidationError;

pub(super) fn validate_block(
    fname: &str,
    block: &Block,
    valid_locals: &HashSet<LocalId>,
    valid_blocks: &HashSet<BlockId>,
    global_names: &HashSet<&str>,
    func_names: &HashSet<&str>,
    struct_names: &HashSet<&str>,
    errors: &mut Vec<ValidationError>,
) {
    let bid = Some(block.id);

    for inst in &block.insts {
        validate_inst(
            fname,
            bid,
            inst,
            valid_locals,
            global_names,
            func_names,
            struct_names,
            errors,
        );
    }

    validate_terminator(
        fname,
        bid,
        &block.terminator,
        valid_locals,
        valid_blocks,
        global_names,
        func_names,
        errors,
    );
}

fn validate_inst(
    fname: &str,
    bid: Option<BlockId>,
    inst: &Inst,
    valid_locals: &HashSet<LocalId>,
    global_names: &HashSet<&str>,
    func_names: &HashSet<&str>,
    struct_names: &HashSet<&str>,
    errors: &mut Vec<ValidationError>,
) {
    match inst {
        Inst::Const { result, value, .. } => {
            check_local(fname, bid, *result, valid_locals, errors);
            check_value(
                fname,
                bid,
                value,
                valid_locals,
                global_names,
                func_names,
                errors,
            );
        }
        Inst::GlobalAddr { result, name } => {
            check_local(fname, bid, *result, valid_locals, errors);
            if !global_names.contains(name.as_str()) && !func_names.contains(name.as_str()) {
                push_err(
                    fname,
                    bid,
                    errors,
                    format!("GlobalAddr references unknown global/function '{}'", name),
                );
            }
        }
        Inst::Cast { result, src, .. } => {
            check_local(fname, bid, *result, valid_locals, errors);
            check_value(
                fname,
                bid,
                src,
                valid_locals,
                global_names,
                func_names,
                errors,
            );
        }
        Inst::BinOp {
            result, lhs, rhs, ..
        } => {
            check_local(fname, bid, *result, valid_locals, errors);
            check_value(
                fname,
                bid,
                lhs,
                valid_locals,
                global_names,
                func_names,
                errors,
            );
            check_value(
                fname,
                bid,
                rhs,
                valid_locals,
                global_names,
                func_names,
                errors,
            );
        }
        Inst::BitOp {
            result, lhs, rhs, ..
        } => {
            check_local(fname, bid, *result, valid_locals, errors);
            check_value(
                fname,
                bid,
                lhs,
                valid_locals,
                global_names,
                func_names,
                errors,
            );
            check_value(
                fname,
                bid,
                rhs,
                valid_locals,
                global_names,
                func_names,
                errors,
            );
        }
        Inst::Shift {
            result,
            value,
            amount,
            ..
        } => {
            check_local(fname, bid, *result, valid_locals, errors);
            check_value(
                fname,
                bid,
                value,
                valid_locals,
                global_names,
                func_names,
                errors,
            );
            check_value(
                fname,
                bid,
                amount,
                valid_locals,
                global_names,
                func_names,
                errors,
            );
        }
        Inst::Cmp {
            result, lhs, rhs, ..
        } => {
            check_local(fname, bid, *result, valid_locals, errors);
            check_value(
                fname,
                bid,
                lhs,
                valid_locals,
                global_names,
                func_names,
                errors,
            );
            check_value(
                fname,
                bid,
                rhs,
                valid_locals,
                global_names,
                func_names,
                errors,
            );
        }
        Inst::Neg { result, value, .. }
        | Inst::BitNot { result, value, .. }
        | Inst::LogNot { result, value, .. } => {
            check_local(fname, bid, *result, valid_locals, errors);
            check_value(
                fname,
                bid,
                value,
                valid_locals,
                global_names,
                func_names,
                errors,
            );
        }
        Inst::Alloca { result, .. } => {
            check_local(fname, bid, *result, valid_locals, errors);
        }
        Inst::Load { result, ptr, .. } => {
            check_local(fname, bid, *result, valid_locals, errors);
            check_value(
                fname,
                bid,
                ptr,
                valid_locals,
                global_names,
                func_names,
                errors,
            );
        }
        Inst::Store { value, ptr, .. } => {
            check_value(
                fname,
                bid,
                value,
                valid_locals,
                global_names,
                func_names,
                errors,
            );
            check_value(
                fname,
                bid,
                ptr,
                valid_locals,
                global_names,
                func_names,
                errors,
            );
        }
        Inst::AddrOf { result, local, .. } => {
            check_local(fname, bid, *result, valid_locals, errors);
            check_local(fname, bid, *local, valid_locals, errors);
        }
        Inst::Gep {
            result,
            base,
            index,
            ..
        } => {
            check_local(fname, bid, *result, valid_locals, errors);
            check_value(
                fname,
                bid,
                base,
                valid_locals,
                global_names,
                func_names,
                errors,
            );
            check_value(
                fname,
                bid,
                index,
                valid_locals,
                global_names,
                func_names,
                errors,
            );
        }
        Inst::FieldAddr {
            result,
            struct_name,
            base,
            ..
        } => {
            check_local(fname, bid, *result, valid_locals, errors);
            check_value(
                fname,
                bid,
                base,
                valid_locals,
                global_names,
                func_names,
                errors,
            );
            if !struct_names.contains(struct_name.as_str()) {
                push_err(
                    fname,
                    bid,
                    errors,
                    format!("FieldAddr references unknown struct '{}'", struct_name),
                );
            }
        }
        Inst::Call {
            result,
            func_name,
            args,
            ..
        } => {
            check_local(fname, bid, *result, valid_locals, errors);
            check_func_ref(fname, bid, func_name, func_names, errors);
            for arg in args {
                check_value(
                    fname,
                    bid,
                    arg,
                    valid_locals,
                    global_names,
                    func_names,
                    errors,
                );
            }
        }
        Inst::CallVoid { func_name, args } => {
            check_func_ref(fname, bid, func_name, func_names, errors);
            for arg in args {
                check_value(
                    fname,
                    bid,
                    arg,
                    valid_locals,
                    global_names,
                    func_names,
                    errors,
                );
            }
        }
        Inst::CallIndirect {
            result,
            fn_ptr,
            args,
            ..
        } => {
            check_local(fname, bid, *result, valid_locals, errors);
            check_value(
                fname,
                bid,
                fn_ptr,
                valid_locals,
                global_names,
                func_names,
                errors,
            );
            for arg in args {
                check_value(
                    fname,
                    bid,
                    arg,
                    valid_locals,
                    global_names,
                    func_names,
                    errors,
                );
            }
        }
        Inst::Copy { dst, src } => {
            check_local(fname, bid, *dst, valid_locals, errors);
            check_value(
                fname,
                bid,
                src,
                valid_locals,
                global_names,
                func_names,
                errors,
            );
        }
        Inst::MemCopy { dst, src, .. } => {
            check_value(
                fname,
                bid,
                dst,
                valid_locals,
                global_names,
                func_names,
                errors,
            );
            check_value(
                fname,
                bid,
                src,
                valid_locals,
                global_names,
                func_names,
                errors,
            );
        }
        Inst::InlineAsm { .. } => {}
        Inst::Nop => {}
        // Float binary ops
        Inst::F32Add { dst, lhs, rhs }
        | Inst::F32Sub { dst, lhs, rhs }
        | Inst::F32Mul { dst, lhs, rhs }
        | Inst::F32Div { dst, lhs, rhs }
        | Inst::F32Fmod { dst, lhs, rhs } => {
            check_local(fname, bid, *dst, valid_locals, errors);
            check_value(fname, bid, lhs, valid_locals, global_names, func_names, errors);
            check_value(fname, bid, rhs, valid_locals, global_names, func_names, errors);
        }
        // Float comparisons
        Inst::F32Eq { dst, lhs, rhs }
        | Inst::F32Ne { dst, lhs, rhs }
        | Inst::F32Lt { dst, lhs, rhs }
        | Inst::F32Le { dst, lhs, rhs }
        | Inst::F32Gt { dst, lhs, rhs }
        | Inst::F32Ge { dst, lhs, rhs } => {
            check_local(fname, bid, *dst, valid_locals, errors);
            check_value(fname, bid, lhs, valid_locals, global_names, func_names, errors);
            check_value(fname, bid, rhs, valid_locals, global_names, func_names, errors);
        }
        // Float unary ops
        Inst::F32Neg { dst, src }
        | Inst::F32Abs { dst, src }
        | Inst::I32ToF32 { dst, src }
        | Inst::F32ToI32 { dst, src }
        | Inst::F32Sqrt { dst, src }
        | Inst::F32Floor { dst, src }
        | Inst::F32Ceil { dst, src }
        | Inst::F32Round { dst, src } => {
            check_local(fname, bid, *dst, valid_locals, errors);
            check_value(fname, bid, src, valid_locals, global_names, func_names, errors);
        }
    }
}

fn validate_terminator(
    fname: &str,
    bid: Option<BlockId>,
    term: &Terminator,
    valid_locals: &HashSet<LocalId>,
    valid_blocks: &HashSet<BlockId>,
    global_names: &HashSet<&str>,
    func_names: &HashSet<&str>,
    errors: &mut Vec<ValidationError>,
) {
    match term {
        Terminator::Ret { value, .. } => {
            check_value(
                fname,
                bid,
                value,
                valid_locals,
                global_names,
                func_names,
                errors,
            );
        }
        Terminator::RetVoid => {}
        Terminator::Jump { target } => {
            check_block(fname, bid, *target, valid_blocks, errors);
        }
        Terminator::Branch {
            cond,
            then_block,
            else_block,
        } => {
            check_value(
                fname,
                bid,
                cond,
                valid_locals,
                global_names,
                func_names,
                errors,
            );
            check_block(fname, bid, *then_block, valid_blocks, errors);
            check_block(fname, bid, *else_block, valid_blocks, errors);
        }
        Terminator::Switch {
            discr,
            cases,
            default,
        } => {
            check_value(
                fname,
                bid,
                discr,
                valid_locals,
                global_names,
                func_names,
                errors,
            );
            for (_, target) in cases {
                check_block(fname, bid, *target, valid_blocks, errors);
            }
            check_block(fname, bid, *default, valid_blocks, errors);
        }
    }
}

fn check_local(
    fname: &str,
    bid: Option<BlockId>,
    id: LocalId,
    valid: &HashSet<LocalId>,
    errors: &mut Vec<ValidationError>,
) {
    if !valid.contains(&id) {
        push_err(
            fname,
            bid,
            errors,
            format!("reference to undefined local %{}", id.0),
        );
    }
}

fn check_block(
    fname: &str,
    bid: Option<BlockId>,
    target: BlockId,
    valid: &HashSet<BlockId>,
    errors: &mut Vec<ValidationError>,
) {
    if !valid.contains(&target) {
        push_err(
            fname,
            bid,
            errors,
            format!("jump to undefined block bb{}", target.0),
        );
    }
}

fn check_value(
    fname: &str,
    bid: Option<BlockId>,
    value: &Value,
    valid_locals: &HashSet<LocalId>,
    global_names: &HashSet<&str>,
    func_names: &HashSet<&str>,
    errors: &mut Vec<ValidationError>,
) {
    match value {
        Value::Local(id) => check_local(fname, bid, *id, valid_locals, errors),
        Value::Const(c) => check_const(fname, bid, c, global_names, func_names, errors),
    }
}

fn check_const(
    _fname: &str,
    _bid: Option<BlockId>,
    c: &Const,
    _global_names: &HashSet<&str>,
    _func_names: &HashSet<&str>,
    _errors: &mut Vec<ValidationError>,
) {
    match c {
        Const::GlobalRef(_) => {
            // Could be an extern, don't hard-error.
            // Extern functions/globals don't appear in program.functions/globals.
            // A stricter check would require an extern table (future work)
        }
        Const::Int(_) | Const::Null | Const::Bytes(_) | Const::ZeroInit(_) | Const::F32Bits(_) => {}
    }
}

fn check_func_ref(
    fname: &str,
    bid: Option<BlockId>,
    callee: &str,
    func_names: &HashSet<&str>,
    errors: &mut Vec<ValidationError>,
) {
    if callee.is_empty() {
        push_err(
            fname,
            bid,
            errors,
            "Call/CallVoid with empty function name".into(),
        );
    }
    let _ = func_names;
}

fn push_err(fname: &str, bid: Option<BlockId>, errors: &mut Vec<ValidationError>, message: String) {
    errors.push(ValidationError {
        function: fname.to_string(),
        block: bid,
        message,
    });
}
