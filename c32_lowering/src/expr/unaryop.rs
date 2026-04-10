//! unary operator lowering

use super::{materialize_rvalue, ExprValue, TMP_BNOT, TMP_NEG, TMP_NOT};
use crate::context::FunctionContext;
use crate::errors::{LoweringError, LoweringResult};
use c32_ir::{Inst, Value};
use c32_ir_base::Type;

pub fn lower_unaryop(
    op: &str,
    operand: ExprValue,
    ctx: &mut FunctionContext,
) -> LoweringResult<ExprValue> {
    // handle logical not on pointer types: !ptr -> (ptr == NULL)
    if matches!(operand.ty(), Type::Ptr(_) | Type::FnPtr { .. }) {
        if op == "!" {
            // !ptr: compare pointer to 0 (NULL), return 1 if null, 0 if non-null
            let operand = materialize_rvalue(operand, ctx)?;
            let val = operand.into_raw();
            let result_local = ctx.alloc_local(TMP_NOT, Type::I32);
            ctx.add_inst(Inst::LogNot {
                result: result_local,
                ty: Type::I32,
                value: val,
            });
            return Ok(ExprValue::Value(Type::I32, Value::Local(result_local)));
        }
        // reject other unary ops on pointer types (except & and * handled elsewhere)
        return Err(LoweringError::UnsupportedOp(format!(
            "unary operator '{}' is not supported on pointer types",
            op
        )));
    }

    // float negation
    if op == "-" && matches!(operand.ty(), Type::F32) {
        return super::float_ops::lower_float_neg(operand, ctx);
    }

    let operand = materialize_rvalue(operand, ctx)?;

    match op {
        "-" => {
            let val = operand.into_raw();
            let result_local = ctx.alloc_local(TMP_NEG, Type::I32);
            let inst = Inst::Neg {
                result: result_local,
                ty: Type::I32,
                value: val,
            };
            ctx.add_inst(inst);
            Ok(ExprValue::Value(Type::I32, Value::Local(result_local)))
        }
        "!" => {
            let val = operand.into_raw();
            let result_local = ctx.alloc_local(TMP_NOT, Type::I32);
            let inst = Inst::LogNot {
                result: result_local,
                ty: Type::I32,
                value: val,
            };
            ctx.add_inst(inst);
            Ok(ExprValue::Value(Type::I32, Value::Local(result_local)))
        }
        "~" => {
            let val = operand.into_raw();
            let result_local = ctx.alloc_local(TMP_BNOT, Type::I32);
            let inst = Inst::BitNot {
                result: result_local,
                ty: Type::I32,
                value: val,
            };
            ctx.add_inst(inst);
            Ok(ExprValue::Value(Type::I32, Value::Local(result_local)))
        }
        _ => Err(LoweringError::UnsupportedOp(format!("unary op: {}", op))),
    }
}
