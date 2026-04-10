//! comparaison operators and classification helpers

use super::{materialize_rvalue, ExprValue, TMP_CMP};
use crate::context::FunctionContext;
use crate::errors::{LoweringError, LoweringResult};
use c32_ir::{CmpOp, Inst, Value};
use c32_ir_base::{use_unsigned_op, Type};

pub fn lower_comparison(
    op: &str,
    lhs: ExprValue,
    rhs: ExprValue,
    ctx: &mut FunctionContext,
) -> LoweringResult<ExprValue> {
    // array decay before comparison: e.g. `if (arr == ptr)`
    
    let lhs = super::literal::decay_if_array(lhs, ctx)?;
    let rhs = super::literal::decay_if_array(rhs, ctx)?;
    let lhs_is_float = matches!(lhs.ty(), Type::F32);
    let rhs_is_float = matches!(rhs.ty(), Type::F32);
    
    if lhs_is_float || rhs_is_float {
        return super::float_ops::lower_float_comparison(op, lhs, rhs, ctx);
    }

    let use_unsigned = use_unsigned_op(lhs.ty(), rhs.ty());

    let lhs = materialize_rvalue(lhs, ctx)?;
    let rhs = materialize_rvalue(rhs, ctx)?;
    let lhs_val = lhs.into_raw();
    let rhs_val = rhs.into_raw();

    let cmpop = if use_unsigned {
        match op {
            "==" => CmpOp::Eq,
            "!=" => CmpOp::Ne,
            "<" => CmpOp::Ult,
            "<=" => CmpOp::Ule,
            ">" => CmpOp::Ugt,
            ">=" => CmpOp::Uge,
            _ => return Err(LoweringError::UnsupportedOp(format!("comparison: {}", op))),
        }
    } else {
        match op {
            "==" => CmpOp::Eq,
            "!=" => CmpOp::Ne,
            "<" => CmpOp::Slt,
            "<=" => CmpOp::Sle,
            ">" => CmpOp::Sgt,
            ">=" => CmpOp::Sge,
            _ => return Err(LoweringError::UnsupportedOp(format!("comparison: {}", op))),
        }
    };

    let result_local = ctx.alloc_local(TMP_CMP, Type::I32);
    let inst = Inst::Cmp {
        result: result_local,
        op: cmpop,
        ty: Type::I32,
        lhs: lhs_val,
        rhs: rhs_val,
    };
    ctx.add_inst(inst);

    Ok(ExprValue::Value(Type::I32, Value::Local(result_local)))
}

pub fn is_comparison_op(op: &str) -> bool {
    matches!(op, "==" | "!=" | "<" | "<=" | ">" | ">=")
}

pub fn is_logical_op(op: &str) -> bool {
    matches!(op, "&&" | "||")
}
