//! binary operators

use super::{materialize_rvalue, ExprValue, TMP_BINOP};
use crate::context::FunctionContext;
use crate::errors::{LoweringError, LoweringResult};
use c32_ir::{BinOp, BitOp, Inst, ShiftOp, Value};
use c32_ir_base::{use_unsigned_op, Type};

pub use super::comparison::{is_comparison_op, is_logical_op, lower_comparison};

pub fn lower_binop(
    op: &str,
    lhs: ExprValue,
    rhs: ExprValue,
    ctx: &mut FunctionContext,
) -> LoweringResult<ExprValue> {
    // handle assignment specially, not a real binary operation
    if op == "=" {
        return super::assign::lower_assignment(lhs, rhs, ctx);
    }

    // fallback: if operator is empty and lhs is an lvalue, treat as assignment
    // this handles cases where Clang doesn't provide the operator spelling
    if op.is_empty() && lhs.is_lvalue() {
        return super::assign::lower_assignment(lhs, rhs, ctx);
    }

    // comma operator: evaluate both sides, return the right operand
    // C: `(expr1, expr2)` evaluates expr1 for side effects, returns expr2
    if op == "," {
        // lhs already evaluated so just return rhs
        return Ok(rhs);
    }

    if is_comparison_op(op) {
        return lower_comparison(op, lhs, rhs, ctx);
    }

    if is_logical_op(op) {
        return Err(LoweringError::UnsupportedOp(format!(
            "logical operator '{}' not yet implemented",
            op
        )));
    }

    // arrays decay before pointer arithmetic: e.g. `arr + 5`
    let lhs = super::literal::decay_if_array(lhs, ctx)?;
    let rhs = super::literal::decay_if_array(rhs, ctx)?;

    // handle float arithmetic
    let lhs_is_float = matches!(lhs.ty(), Type::F32);
    let rhs_is_float = matches!(rhs.ty(), Type::F32);
    if lhs_is_float || rhs_is_float {
        return super::float_ops::lower_float_binop(op, lhs, rhs, ctx);
    }

    // handle pointer arithmetic
    let lhs_is_ptr = matches!(lhs.ty(), Type::Ptr(_));
    let rhs_is_ptr = matches!(rhs.ty(), Type::Ptr(_));
    if lhs_is_ptr || rhs_is_ptr {
        return super::pointer_arith::lower_pointer_arithmetic(op, lhs, rhs, ctx);
    }

    // determine signedness before materialization loses type info.
    let use_unsigned = use_unsigned_op(lhs.ty(), rhs.ty());

    let lhs = materialize_rvalue(lhs, ctx)?;
    let rhs = materialize_rvalue(rhs, ctx)?;
    let lhs_val = lhs.into_raw();
    let rhs_val = rhs.into_raw();

    let result_local = ctx.alloc_local(TMP_BINOP, Type::I32);

    match op {
        s if s.is_empty() => {
            return Err(LoweringError::UnsupportedOp(
                "empty operator spelling in binary expression".to_string(),
            ));
        }
        "+" => {
            ctx.add_inst(Inst::BinOp {
                result: result_local,
                op: BinOp::Add,
                ty: Type::I32,
                lhs: lhs_val,
                rhs: rhs_val,
            });
        }
        "-" => {
            ctx.add_inst(Inst::BinOp {
                result: result_local,
                op: BinOp::Sub,
                ty: Type::I32,
                lhs: lhs_val,
                rhs: rhs_val,
            });
        }
        "*" => {
            ctx.add_inst(Inst::BinOp {
                result: result_local,
                op: BinOp::Mul,
                ty: Type::I32,
                lhs: lhs_val,
                rhs: rhs_val,
            });
        }
        "/" => {
            let divop = if use_unsigned {
                BinOp::UDiv
            } else {
                BinOp::SDiv
            };
            ctx.add_inst(Inst::BinOp {
                result: result_local,
                op: divop,
                ty: Type::I32,
                lhs: lhs_val,
                rhs: rhs_val,
            });
        }
        "%" => {
            let modop = if use_unsigned {
                BinOp::UMod
            } else {
                BinOp::SMod
            };
            ctx.add_inst(Inst::BinOp {
                result: result_local,
                op: modop,
                ty: Type::I32,
                lhs: lhs_val,
                rhs: rhs_val,
            });
        }
        "<<" => {
            ctx.add_inst(Inst::Shift {
                result: result_local,
                op: ShiftOp::Shl,
                ty: Type::I32,
                value: lhs_val,
                amount: rhs_val,
            });
        }
        ">>" => {
            let shrop = if use_unsigned {
                ShiftOp::ShrL
            } else {
                ShiftOp::ShrA
            };
            ctx.add_inst(Inst::Shift {
                result: result_local,
                op: shrop,
                ty: Type::I32,
                value: lhs_val,
                amount: rhs_val,
            });
        }
        "&" => {
            let inst = Inst::BitOp {
                result: result_local,
                op: BitOp::And,
                ty: Type::I32,
                lhs: lhs_val,
                rhs: rhs_val,
            };
            ctx.add_inst(inst);
        }
        "|" => {
            let inst = Inst::BitOp {
                result: result_local,
                op: BitOp::Or,
                ty: Type::I32,
                lhs: lhs_val,
                rhs: rhs_val,
            };
            ctx.add_inst(inst);
        }
        "^" => {
            let inst = Inst::BitOp {
                result: result_local,
                op: BitOp::Xor,
                ty: Type::I32,
                lhs: lhs_val,
                rhs: rhs_val,
            };
            ctx.add_inst(inst);
        }
        _ => return Err(LoweringError::UnsupportedOp(format!("binary op: {}", op))),
    }

    Ok(ExprValue::Value(Type::I32, Value::Local(result_local)))
}
