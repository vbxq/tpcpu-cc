//! float operation lowering helpers

use super::{materialize_rvalue, ExprValue};
use crate::context::FunctionContext;
use crate::errors::{LoweringError, LoweringResult};
use c32_ir::{Inst, Value};
use c32_ir_base::Type;

const TMP_F32: &str = "_f32op";
const TMP_F32_PROMOTE: &str = "_f32_promote";

/// promote an integer value to F32 if needed
fn promote_to_f32(val: ExprValue, ctx: &mut FunctionContext) -> LoweringResult<ExprValue> {
    let val = materialize_rvalue(val, ctx)?;
    if *val.ty() == Type::F32 {
        return Ok(val);
    }
    // int -> F32
    let src = val.into_raw();
    let dst = ctx.alloc_local(TMP_F32_PROMOTE, Type::F32);
    ctx.add_inst(Inst::I32ToF32 { dst, src });
    Ok(ExprValue::Value(Type::F32, Value::Local(dst)))
}

pub fn lower_float_binop(
    op: &str,
    lhs: ExprValue,
    rhs: ExprValue,
    ctx: &mut FunctionContext,
) -> LoweringResult<ExprValue> {
    let lhs = promote_to_f32(lhs, ctx)?;
    let rhs = promote_to_f32(rhs, ctx)?;
    let lhs_val = lhs.into_raw();
    let rhs_val = rhs.into_raw();

    let result_local = ctx.alloc_local(TMP_F32, Type::F32);

    match op {
        "+" => ctx.add_inst(Inst::F32Add { dst: result_local, lhs: lhs_val, rhs: rhs_val }),
        "-" => ctx.add_inst(Inst::F32Sub { dst: result_local, lhs: lhs_val, rhs: rhs_val }),
        "*" => ctx.add_inst(Inst::F32Mul { dst: result_local, lhs: lhs_val, rhs: rhs_val }),
        "/" => ctx.add_inst(Inst::F32Div { dst: result_local, lhs: lhs_val, rhs: rhs_val }),
        "%" => ctx.add_inst(Inst::F32Fmod { dst: result_local, lhs: lhs_val, rhs: rhs_val }),
        _ => return Err(LoweringError::UnsupportedOp(format!("float binary op: {}", op))),
    }

    Ok(ExprValue::Value(Type::F32, Value::Local(result_local)))
}

pub fn lower_float_comparison(
    op: &str,
    lhs: ExprValue,
    rhs: ExprValue,
    ctx: &mut FunctionContext,
) -> LoweringResult<ExprValue> {
    let lhs = promote_to_f32(lhs, ctx)?;
    let rhs = promote_to_f32(rhs, ctx)?;
    let lhs_val = lhs.into_raw();
    let rhs_val = rhs.into_raw();

    let result_local = ctx.alloc_local(TMP_F32, Type::I32);

    match op {
        "==" => ctx.add_inst(Inst::F32Eq { dst: result_local, lhs: lhs_val, rhs: rhs_val }),
        "!=" => ctx.add_inst(Inst::F32Ne { dst: result_local, lhs: lhs_val, rhs: rhs_val }),
        "<"  => ctx.add_inst(Inst::F32Lt { dst: result_local, lhs: lhs_val, rhs: rhs_val }),
        "<=" => ctx.add_inst(Inst::F32Le { dst: result_local, lhs: lhs_val, rhs: rhs_val }),
        ">"  => ctx.add_inst(Inst::F32Gt { dst: result_local, lhs: lhs_val, rhs: rhs_val }),
        ">=" => ctx.add_inst(Inst::F32Ge { dst: result_local, lhs: lhs_val, rhs: rhs_val }),
        _ => return Err(LoweringError::UnsupportedOp(format!("float comparison: {}", op))),
    }

    Ok(ExprValue::Value(Type::I32, Value::Local(result_local)))
}

pub fn lower_float_neg(
    src: ExprValue,
    ctx: &mut FunctionContext,
) -> LoweringResult<ExprValue> {
    let src = materialize_rvalue(src, ctx)?;
    let src_val = src.into_raw();
    let result_local = ctx.alloc_local(TMP_F32, Type::F32);
    ctx.add_inst(Inst::F32Neg { dst: result_local, src: src_val });
    Ok(ExprValue::Value(Type::F32, Value::Local(result_local)))
}
