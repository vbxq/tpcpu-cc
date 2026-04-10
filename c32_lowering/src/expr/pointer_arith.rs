//! pointer arithmetic lowering

use super::{
    materialize_rvalue, ExprValue, TMP_NEG_IDX, TMP_PTR_ADD, TMP_PTR_DIFF, TMP_PTR_DIFF_BYTES,
    TMP_PTR_SUB,
};
use crate::context::FunctionContext;
use crate::errors::{LoweringError, LoweringResult};
use c32_ir::{BinOp, Const, Inst, Value};
use c32_ir_base::Type;

/// lower pointer arithmetic: p + n, n + p, p - n, p - q
pub(super) fn lower_pointer_arithmetic(
    op: &str,
    lhs: ExprValue,
    rhs: ExprValue,
    ctx: &mut FunctionContext,
) -> LoweringResult<ExprValue> {
    let lhs_is_ptr = matches!(lhs.ty(), Type::Ptr(_));
    let rhs_is_ptr = matches!(rhs.ty(), Type::Ptr(_));

    match op {
        "+" => {
            // p + n or n + p
            let (ptr_val, int_val, pointee_ty) = if lhs_is_ptr {
                let pointee = match lhs.ty() {
                    Type::Ptr(inner) => inner.as_ref().clone(),
                    _ => unreachable!(),
                };
                (lhs, rhs, pointee)
            } else if rhs_is_ptr {
                let pointee = match rhs.ty() {
                    Type::Ptr(inner) => inner.as_ref().clone(),
                    _ => unreachable!(),
                };
                (rhs, lhs, pointee)
            } else {
                return Err(LoweringError::UnsupportedOp(
                    "pointer + pointer is not valid".to_string(),
                ));
            };

            let ptr_val = materialize_rvalue(ptr_val, ctx)?;
            let int_val = materialize_rvalue(int_val, ctx)?;
            let ptr = ptr_val.into_raw();
            let idx = int_val.into_raw();

            let result_ty = Type::Ptr(Box::new(pointee_ty.clone()));
            let result_local = ctx.alloc_local(TMP_PTR_ADD, result_ty.clone());

            // use Gep instruction: ptr + idx * sizeof(pointee)
            ctx.add_inst(Inst::Gep {
                result: result_local,
                elem_ty: pointee_ty,
                base: ptr,
                index: idx,
            });

            Ok(ExprValue::Value(result_ty, Value::Local(result_local)))
        }
        "-" => {
            if lhs_is_ptr && !rhs_is_ptr {
                // p - n: pointer minus integer offset
                let pointee = match lhs.ty() {
                    Type::Ptr(inner) => inner.as_ref().clone(),
                    _ => unreachable!(),
                };

                let ptr_val = materialize_rvalue(lhs, ctx)?;
                let int_val = materialize_rvalue(rhs, ctx)?;
                let ptr = ptr_val.into_raw();
                let idx = int_val.into_raw();

                // negate the index and use Gep
                let neg_idx = ctx.alloc_local(TMP_NEG_IDX, Type::I32);
                ctx.add_inst(Inst::Neg {
                    result: neg_idx,
                    ty: Type::I32,
                    value: idx,
                });

                let result_ty = Type::Ptr(Box::new(pointee.clone()));
                let result_local = ctx.alloc_local(TMP_PTR_SUB, result_ty.clone());
                ctx.add_inst(Inst::Gep {
                    result: result_local,
                    elem_ty: pointee,
                    base: ptr,
                    index: Value::Local(neg_idx),
                });

                Ok(ExprValue::Value(result_ty, Value::Local(result_local)))
            } else if lhs_is_ptr && rhs_is_ptr {
                // p - q: pointer difference -> integer
                let pointee = match lhs.ty() {
                    Type::Ptr(inner) => inner.as_ref().clone(),
                    _ => unreachable!(),
                };

                let lhs_val = materialize_rvalue(lhs, ctx)?;
                let rhs_val = materialize_rvalue(rhs, ctx)?;
                let lhs_ptr = lhs_val.into_raw();
                let rhs_ptr = rhs_val.into_raw();

                // (p - q) in bytes
                let byte_diff = ctx.alloc_local(TMP_PTR_DIFF_BYTES, Type::I32);
                ctx.add_inst(Inst::BinOp {
                    result: byte_diff,
                    op: BinOp::Sub,
                    ty: Type::I32,
                    lhs: lhs_ptr,
                    rhs: rhs_ptr,
                });

                // divide by sizeof(pointee) to get element count
                let elem_size = crate::size::type_size(&pointee, ctx).map_err(|e| {
                    LoweringError::UnsupportedOp(format!(
                        "cannot compute sizeof for pointer diff: {}",
                        e
                    ))
                })?;

                if elem_size == 1 {
                    Ok(ExprValue::Value(Type::I32, Value::Local(byte_diff)))
                } else {
                    let result_local = ctx.alloc_local(TMP_PTR_DIFF, Type::I32);
                    ctx.add_inst(Inst::BinOp {
                        result: result_local,
                        op: BinOp::SDiv,
                        ty: Type::I32,
                        lhs: Value::Local(byte_diff),
                        rhs: Value::Const(Const::Int(elem_size as i64)),
                    });
                    Ok(ExprValue::Value(Type::I32, Value::Local(result_local)))
                }
            } else {
                Err(LoweringError::UnsupportedOp(
                    "integer - pointer is not valid".to_string(),
                ))
            }
        }
        _ => Err(LoweringError::UnsupportedOp(format!(
            "pointer operator '{}' is not supported",
            op
        ))),
    }
}
