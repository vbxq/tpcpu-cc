//! short-circuit logical operators (&&, ||)

use super::{materialize_rvalue, ExprValue, TMP_AND, TMP_AND_RHS, TMP_OR, TMP_OR_RHS};
use crate::context::FunctionContext;
use crate::errors::LoweringResult;
use c32_frontend_clang::clang::ClangCursor;
use c32_ir::{CmpOp, Const, Inst, Terminator, Value};
use c32_ir_base::Type;

/// lower logical AND (&&) with short-circuit evaluation
///
/// implementation:
///   result = lhs && rhs
///   evaluate lhs first
///   if lhs is false (0), short-circuit to false result
///   otherwise, evaluate rhs and return its result
pub fn lower_logical_and(
    lhs: ExprValue,
    rhs_cursor: &ClangCursor,
    ctx: &mut FunctionContext,
) -> LoweringResult<ExprValue> {
    let lhs = materialize_rvalue(lhs, ctx)?;
    let lhs_val = lhs.into_raw();

    let result_local = ctx.alloc_local(TMP_AND, Type::I32);
    let rhs_block_id = ctx.next_block_id();
    let after_block_id = ctx.next_block_id();

    // explicity initialize result to 0 (false), the stack is not zero-initialized..
    // so we must write the default before branching
    ctx.add_inst(Inst::Store {
        ty: Type::I32,
        value: Value::Const(Const::Int(0)),
        ptr: Value::Local(result_local),
    });

    // create: if lhs then go to rhs_block, else go to after_block
    let branch = Terminator::Branch {
        cond: lhs_val,
        then_block: rhs_block_id,
        else_block: after_block_id,
    };
    ctx.set_terminator(branch);

    // RHS block: evaluate rhs, normalize to 0/1, store result, jump to after
    ctx.start_new_block(rhs_block_id);
    let rhs_val = materialize_rvalue(crate::stmt::lower_expr(rhs_cursor, ctx)?, ctx)?.into_raw();
    // C semantics: && must produce exactly 0 or 1, not the raw RHS value.
    // normalize: (rhs != 0) yields 1 if nonzero, 0 if zero.
    let normalized_rhs = ctx.alloc_local(TMP_AND_RHS, Type::I32);
    ctx.add_inst(Inst::Cmp {
        result: normalized_rhs,
        op: CmpOp::Ne,
        ty: Type::I32,
        lhs: rhs_val,
        rhs: Value::Const(Const::Int(0)),
    });
    let store_rhs = Inst::Store {
        ty: Type::I32,
        value: Value::Local(normalized_rhs),
        ptr: Value::Local(result_local),
    };
    ctx.add_inst(store_rhs);
    ctx.finalize_block(Terminator::Jump {
        target: after_block_id,
    });

    // after block: result is 0 if lhs was false, or (rhs != 0) if lhs was true
    ctx.start_new_block(after_block_id);

    Ok(ExprValue::Value(Type::I32, Value::Local(result_local)))
}

/// lower logicial OR (||) with short-circuit evaluation
pub fn lower_logical_or(
    lhs: ExprValue,
    rhs_cursor: &ClangCursor,
    ctx: &mut FunctionContext,
) -> LoweringResult<ExprValue> {
    let lhs = materialize_rvalue(lhs, ctx)?;
    let lhs_val = lhs.into_raw();

    let result_local = ctx.alloc_local(TMP_OR, Type::I32);
    let true_block_id = ctx.next_block_id();
    let rhs_block_id = ctx.next_block_id();
    let after_block_id = ctx.next_block_id();

    // defensive zero-initialization (again the stack is not zero-initialized)
    // both branch paths write to result_local, but this prevents undefined reads if control flow is ever restructured.
    ctx.add_inst(Inst::Store {
        ty: Type::I32,
        value: Value::Const(Const::Int(0)),
        ptr: Value::Local(result_local),
    });

    // create: if lhs then go to true_block (short-circuit), else go to rhs_block
    let branch = Terminator::Branch {
        cond: lhs_val,
        then_block: true_block_id,
        else_block: rhs_block_id,
    };
    ctx.set_terminator(branch);

    // true block: set result to 1 (true), jump to after
    ctx.start_new_block(true_block_id);
    let const_one = Value::Const(Const::Int(1));
    let store_true = Inst::Store {
        ty: Type::I32,
        value: const_one,
        ptr: Value::Local(result_local),
    };
    ctx.add_inst(store_true);
    ctx.finalize_block(Terminator::Jump {
        target: after_block_id,
    });

    ctx.start_new_block(rhs_block_id);
    let rhs_val = materialize_rvalue(crate::stmt::lower_expr(rhs_cursor, ctx)?, ctx)?.into_raw();
    // C semantics: || must produce exactly 0 or 1, not the raw RHS value
    let normalized_rhs = ctx.alloc_local(TMP_OR_RHS, Type::I32);
    ctx.add_inst(Inst::Cmp {
        result: normalized_rhs,
        op: CmpOp::Ne,
        ty: Type::I32,
        lhs: rhs_val,
        rhs: Value::Const(Const::Int(0)),
    });
    let store_rhs = Inst::Store {
        ty: Type::I32,
        value: Value::Local(normalized_rhs),
        ptr: Value::Local(result_local),
    };
    ctx.add_inst(store_rhs);
    ctx.finalize_block(Terminator::Jump {
        target: after_block_id,
    });

    // after block: result is 1 if lhs was true, or (rhs != 0) if lhs was false
    ctx.start_new_block(after_block_id);

    Ok(ExprValue::Value(Type::I32, Value::Local(result_local)))
}
