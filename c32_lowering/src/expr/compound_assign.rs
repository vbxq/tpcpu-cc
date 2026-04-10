//! compound assignment lowering (+=, -=, *=, /=, %=, <<=, >>=, &=, |=, ^=)

use super::{
    materialize_rvalue, ExprValue, TMP_COMPOUND, TMP_COMPOUND_CUR, TMP_COMPOUND_TRUNC,
    TMP_NEG_IDX,
};
use crate::context::FunctionContext;
use crate::errors::{LoweringError, LoweringResult};
use c32_ir::{BinOp, BitOp, CastOp, Inst, ShiftOp, Value};
use c32_ir_base::{use_unsigned_unary, Type};

/// lower a compound assignment expression (for example, `x += 5`, `a[i] -= 1`)
/// impl: load current value, apply op, store result, and then return new value
///
/// For pointer types, `+=` and `-=` use Gep (scales by sizeof(pointee))
/// all other ops on pointers are rejected.
pub fn lower_compound_assignment(
    op: &str,
    lhs: ExprValue,
    rhs: ExprValue,
    ctx: &mut FunctionContext,
) -> LoweringResult<ExprValue> {
    if !lhs.is_lvalue() {
        return Err(LoweringError::UnsupportedExpr(
            "compound assignment requires lvalue on left side".to_string(),
        ));
    }

    let lhs_ty = lhs.ty().clone();
    let lhs_addr = lhs.into_raw();

    // pointer compound asssignement
    // p += N  =  p = p + N*sizeof(*p)  -> Gep with index +N
    // p -= N  =  p = p - N*sizeof(*p)  -> Gep with index -N
    if let Type::Ptr(ref pointee) = lhs_ty {
        if op != "+=" && op != "-=" {
            return Err(LoweringError::UnsupportedOp(format!(
                "compound assignment '{}' on pointer type is not valid C",
                op
            )));
        }

        let cur_local = ctx.alloc_local(TMP_COMPOUND_CUR, lhs_ty.clone());
        ctx.add_inst(Inst::Load { // load current pointer value
            result: cur_local,
            ty: lhs_ty.clone(),
            ptr: lhs_addr.clone(),
        });

        let rhs = materialize_rvalue(rhs, ctx)?;
        let rhs_val = rhs.into_raw();

        // for -=, negate the index
        let index = if op == "+=" {
            rhs_val
        } else {
            let neg_local = ctx.alloc_local(TMP_NEG_IDX, Type::I32);
            ctx.add_inst(Inst::Neg {
                result: neg_local,
                ty: Type::I32,
                value: rhs_val,
            });
            Value::Local(neg_local)
        };

        // gep with scaled index (scales by sizeof(pointee))
        let new_ptr = ctx.alloc_local(TMP_COMPOUND, lhs_ty.clone());
        ctx.add_inst(Inst::Gep {
            result: new_ptr,
            elem_ty: *pointee.clone(),
            base: Value::Local(cur_local),
            index,
        });

        // store new pointer back
        ctx.add_inst(Inst::Store {
            ty: lhs_ty.clone(),
            value: Value::Local(new_ptr),
            ptr: lhs_addr,
        });

        return Ok(ExprValue::Value(lhs_ty, Value::Local(new_ptr)));
    }

    // integer compound assignment
    let use_unsigned = use_unsigned_unary(&lhs_ty);
    let is_narrow = matches!(&lhs_ty, Type::I8 | Type::U8 | Type::I16 | Type::U16);

    // load current value
    let cur_local = ctx.alloc_local(TMP_COMPOUND_CUR, lhs_ty.clone());
    ctx.add_inst(Inst::Load {
        result: cur_local,
        ty: lhs_ty.clone(),
        ptr: lhs_addr.clone(),
    });
    let cur_val = Value::Local(cur_local);

    let rhs = materialize_rvalue(rhs, ctx)?;
    let rhs_val = rhs.into_raw();

    // C integer promotions: all arithmetic is performed at I32 width
    // the IR contract requires ty: I32 for all BinOp/Shift/BitOp instructions.
    let result_local = ctx.alloc_local(TMP_COMPOUND, Type::I32);
    match op {
        "+=" => ctx.add_inst(Inst::BinOp {
            result: result_local,
            op: BinOp::Add,
            ty: Type::I32,
            lhs: cur_val,
            rhs: rhs_val,
        }),
        "-=" => ctx.add_inst(Inst::BinOp {
            result: result_local,
            op: BinOp::Sub,
            ty: Type::I32,
            lhs: cur_val,
            rhs: rhs_val,
        }),
        "*=" => ctx.add_inst(Inst::BinOp {
            result: result_local,
            op: BinOp::Mul,
            ty: Type::I32,
            lhs: cur_val,
            rhs: rhs_val,
        }),
        "/=" => {
            let d = if use_unsigned {
                BinOp::UDiv
            } else {
                BinOp::SDiv
            };
            ctx.add_inst(Inst::BinOp {
                result: result_local,
                op: d,
                ty: Type::I32,
                lhs: cur_val,
                rhs: rhs_val,
            })
        }
        "%=" => {
            let m = if use_unsigned {
                BinOp::UMod
            } else {
                BinOp::SMod
            };
            ctx.add_inst(Inst::BinOp {
                result: result_local,
                op: m,
                ty: Type::I32,
                lhs: cur_val,
                rhs: rhs_val,
            })
        }
        "<<=" => ctx.add_inst(Inst::Shift {
            result: result_local,
            op: ShiftOp::Shl,
            ty: Type::I32,
            value: cur_val,
            amount: rhs_val,
        }),
        ">>=" => {
            let s = if use_unsigned {
                ShiftOp::ShrL
            } else {
                ShiftOp::ShrA
            };
            ctx.add_inst(Inst::Shift {
                result: result_local,
                op: s,
                ty: Type::I32,
                value: cur_val,
                amount: rhs_val,
            })
        }
        "&=" => ctx.add_inst(Inst::BitOp {
            result: result_local,
            op: BitOp::And,
            ty: Type::I32,
            lhs: cur_val,
            rhs: rhs_val,
        }),
        "|=" => ctx.add_inst(Inst::BitOp {
            result: result_local,
            op: BitOp::Or,
            ty: Type::I32,
            lhs: cur_val,
            rhs: rhs_val,
        }),
        "^=" => ctx.add_inst(Inst::BitOp {
            result: result_local,
            op: BitOp::Xor,
            ty: Type::I32,
            lhs: cur_val,
            rhs: rhs_val,
        }),
        _ => {
            return Err(LoweringError::UnsupportedOp(format!(
                "compound assignment: {}",
                op
            )))
        }
    }

    // if the target is a narrow type, truncate the I32 result back.
    // duplicated code here, i know.
    let store_val = if is_narrow {
        let trunc_local = ctx.alloc_local(TMP_COMPOUND_TRUNC, lhs_ty.clone());
        ctx.add_inst(Inst::Cast {
            result: trunc_local,
            op: CastOp::Trunc,
            ty_src: Type::I32,
            src: Value::Local(result_local),
            ty_dst: lhs_ty.clone(),
        });
        Value::Local(trunc_local)
    } else {
        Value::Local(result_local)
    };

    // store result back
    ctx.add_inst(Inst::Store {
        ty: lhs_ty.clone(),
        value: store_val.clone(),
        ptr: lhs_addr,
    });

    Ok(ExprValue::Value(lhs_ty, store_val))
}
