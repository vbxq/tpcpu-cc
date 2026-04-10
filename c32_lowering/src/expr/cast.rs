//! type cast lowering

use super::{materialize_rvalue, ExprValue, TMP_CAST, TMP_CAST_WIDE};
use crate::context::FunctionContext;
use crate::errors::{LoweringError, LoweringResult};
use c32_ir::{CastOp, Inst, Value};
use c32_ir_base::Type;

pub fn lower_cast(
    value: ExprValue,
    to_ty: &Type,
    ctx: &mut FunctionContext,
) -> LoweringResult<ExprValue> {
    let value = materialize_rvalue(value, ctx)?;
    let from_ty = value.ty().clone();
    let val = value.into_raw();

    // identity cast no op
    if from_ty == *to_ty {
        return Ok(ExprValue::Value(to_ty.clone(), val));
    }

    // cast to void: evaluate expression and discard (C's `(void)expr`)
    // returns a dummy zero value since void has no representation.
    if *to_ty == Type::Void {
        return Ok(ExprValue::Value(Type::Void, val));
    }

    let (castop, ty_src, ty_dst) = match (&from_ty, to_ty) {
        // 32-bit to narrow (truncation)
        (Type::I32 | Type::U32, Type::I8 | Type::U8) => {
            (CastOp::Trunc, from_ty.clone(), to_ty.clone())
        }
        (Type::I32 | Type::U32, Type::I16 | Type::U16) => {
            (CastOp::Trunc, from_ty.clone(), to_ty.clone())
        }

        // Narrow to 32-bit (extension)
        (Type::I8 | Type::I16, Type::I32) => (CastOp::SignExt, from_ty.clone(), to_ty.clone()),
        (Type::U8 | Type::U16, Type::I32) => (CastOp::ZeroExt, from_ty.clone(), to_ty.clone()),
        (Type::I8 | Type::I16, Type::U32) => (CastOp::SignExt, from_ty.clone(), to_ty.clone()),
        (Type::U8 | Type::U16, Type::U32) => (CastOp::ZeroExt, from_ty.clone(), to_ty.clone()),

        // Same-width signed/unsigned reinterpretation (bitcast)
        (Type::I32, Type::U32) | (Type::U32, Type::I32) => {
            (CastOp::Bitcast, from_ty.clone(), to_ty.clone())
        }
        (Type::I8, Type::U8) | (Type::U8, Type::I8) => {
            (CastOp::Bitcast, from_ty.clone(), to_ty.clone())
        }
        (Type::I16, Type::U16) | (Type::U16, Type::I16) => {
            (CastOp::Bitcast, from_ty.clone(), to_ty.clone())
        }

        // Narrow to narrow (route through I32): widen then truncate
        // 8-bit to 16-bit
        (Type::I8, Type::I16 | Type::U16)
        | (Type::U8, Type::I16 | Type::U16)
        | (Type::I16, Type::I8 | Type::U8)
        | (Type::U16, Type::I8 | Type::U8) => {
            // two-step: first widen to I32, then truncate/reinterpret to target
            let widen_op = if from_ty.is_signed() {
                CastOp::SignExt
            } else {
                CastOp::ZeroExt
            };
            let wide_local = ctx.alloc_local(TMP_CAST_WIDE, Type::I32);
            ctx.add_inst(Inst::Cast {
                result: wide_local,
                op: widen_op,
                ty_src: from_ty.clone(),
                src: val,
                ty_dst: Type::I32,
            });
            // now truncate from I32 to target narrow type
            let result_local = ctx.alloc_local(TMP_CAST, to_ty.clone());
            ctx.add_inst(Inst::Cast {
                result: result_local,
                op: CastOp::Trunc,
                ty_src: Type::I32,
                src: Value::Local(wide_local),
                ty_dst: to_ty.clone(),
            });
            return Ok(ExprValue::Value(to_ty.clone(), Value::Local(result_local)));
        }

        // Pointer casts
        (Type::Ptr(_), Type::Ptr(_)) => (CastOp::Bitcast, from_ty.clone(), to_ty.clone()),
        (Type::Ptr(_), Type::I32 | Type::U32) => (CastOp::Bitcast, from_ty.clone(), to_ty.clone()),
        (Type::I32 | Type::U32, Type::Ptr(_)) => (CastOp::Bitcast, from_ty.clone(), to_ty.clone()),

        // Function pointer casts 
        // FnPtr <-> FnPtr (different signatures): bitcast (same 4-byte representation)
        (Type::FnPtr { .. }, Type::FnPtr { .. }) => {
            (CastOp::Bitcast, from_ty.clone(), to_ty.clone())
        }
        // FnPtr <-> Ptr: both are 4-byte addresses
        (Type::FnPtr { .. }, Type::Ptr(_)) | (Type::Ptr(_), Type::FnPtr { .. }) => {
            (CastOp::Bitcast, from_ty.clone(), to_ty.clone())
        }
        
        // FnPtr <-> integer: bitcast
        (Type::FnPtr { .. }, Type::I32 | Type::U32)
        | (Type::I32 | Type::U32, Type::FnPtr { .. }) => {
            (CastOp::Bitcast, from_ty.clone(), to_ty.clone())
        }

        // float conversions 
        (Type::I32 | Type::U32 | Type::I8 | Type::U8 | Type::I16 | Type::U16, Type::F32) => {
            // integer to float: first widen to I32 if needed, then I32ToF32
            let wide_val = if from_ty.size() < 4 {
                let widen_op = if from_ty.is_signed() { CastOp::SignExt } else { CastOp::ZeroExt };
                let wide_local = ctx.alloc_local(TMP_CAST_WIDE, Type::I32);
                ctx.add_inst(Inst::Cast {
                    result: wide_local,
                    op: widen_op,
                    ty_src: from_ty.clone(),
                    src: val.clone(),
                    ty_dst: Type::I32,
                });
                Value::Local(wide_local)
            } else {
                val
            };
            let result_local = ctx.alloc_local(TMP_CAST, Type::F32);
            ctx.add_inst(Inst::I32ToF32 { dst: result_local, src: wide_val });
            return Ok(ExprValue::Value(Type::F32, Value::Local(result_local)));
        }
        (Type::F32, Type::I32 | Type::U32) => {
            let result_local = ctx.alloc_local(TMP_CAST, to_ty.clone());
            ctx.add_inst(Inst::F32ToI32 { dst: result_local, src: val });
            return Ok(ExprValue::Value(to_ty.clone(), Value::Local(result_local)));
        }
        (Type::F32, Type::I8 | Type::U8 | Type::I16 | Type::U16) => {
            // float to narrow int: first F32ToI32, then truncate
            let i32_local = ctx.alloc_local(TMP_CAST_WIDE, Type::I32);
            ctx.add_inst(Inst::F32ToI32 { dst: i32_local, src: val });
            let result_local = ctx.alloc_local(TMP_CAST, to_ty.clone());
            ctx.add_inst(Inst::Cast {
                result: result_local,
                op: CastOp::Trunc,
                ty_src: Type::I32,
                src: Value::Local(i32_local),
                ty_dst: to_ty.clone(),
            });
            return Ok(ExprValue::Value(to_ty.clone(), Value::Local(result_local)));
        }
        (Type::F32, Type::F32) => {
            return Ok(ExprValue::Value(Type::F32, val));
        }

        _ => {
            return Err(LoweringError::TypeMismatch(format!(
                "conversion between '{}' and '{}' is not supported",
                from_ty.c_name(), to_ty.c_name()
            )));
        }
    };

    let result_local = ctx.alloc_local(TMP_CAST, to_ty.clone());
    let inst = Inst::Cast {
        result: result_local,
        op: castop,
        ty_src,
        src: val,
        ty_dst,
    };
    ctx.add_inst(inst);

    Ok(ExprValue::Value(to_ty.clone(), Value::Local(result_local)))
}
