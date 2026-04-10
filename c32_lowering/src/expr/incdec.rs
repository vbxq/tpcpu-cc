//! pre/post increment/decrement lowering

use super::{
    ExprValue, TMP_INCDEC, TMP_INCDEC_CUR, TMP_INCDEC_TRUNC,
    TMP_POSTINC_NEW, TMP_POSTINC_OLD, TMP_POSTINC_TRUNC, TMP_PTR_INCDEC, TMP_PTR_POSTINC_OLD,
};
use crate::context::FunctionContext;
use crate::errors::{LoweringError, LoweringResult};
use c32_ir::{BinOp, CastOp, Const, Inst, Value};
use c32_ir_base::Type;

/// lower pre-increment/decrement (++x, --x)
/// Returns the new value after modification.
pub fn lower_pre_inc_dec(
    is_increment: bool,
    operand: ExprValue,
    ctx: &mut FunctionContext,
) -> LoweringResult<ExprValue> {
    if !operand.is_lvalue() {
        return Err(LoweringError::UnsupportedExpr(
            "increment/decrement requires lvalue".to_string(),
        ));
    }

    let op_ty = operand.ty().clone();
    let addr = operand.into_raw();

    // ++p  =  p = (T*)((char*)p + sizeof(T))   -> uses Gep with index +1
    // --p  =  p = (T*)((char*)p - sizeof(T))   -> uses Gep with index -1
    // duplicated code i know
    if let Type::Ptr(ref pointee) = op_ty {
        let cur_local = ctx.alloc_local(TMP_INCDEC_CUR, op_ty.clone());
        ctx.add_inst(Inst::Load {
            result: cur_local,
            ty: op_ty.clone(),
            ptr: addr.clone(),
        });

        let index = if is_increment {
            Value::Const(Const::Int(1))
        } else {
            Value::Const(Const::Int(-1))
        };
        let new_ptr = ctx.alloc_local(TMP_PTR_INCDEC, op_ty.clone());
        ctx.add_inst(Inst::Gep {
            result: new_ptr,
            elem_ty: *pointee.clone(),
            base: Value::Local(cur_local),
            index,
        });

        ctx.add_inst(Inst::Store {
            ty: op_ty.clone(),
            value: Value::Local(new_ptr),
            ptr: addr,
        });

        return Ok(ExprValue::Value(op_ty, Value::Local(new_ptr)));
    }

    let is_narrow = matches!(&op_ty, Type::I8 | Type::U8 | Type::I16 | Type::U16);
    let cur_local = ctx.alloc_local(TMP_INCDEC_CUR, op_ty.clone());
    ctx.add_inst(Inst::Load {
        result: cur_local,
        ty: op_ty.clone(),
        ptr: addr.clone(),
    });

    let result_local = ctx.alloc_local(TMP_INCDEC, Type::I32);
    let binop = if is_increment { BinOp::Add } else { BinOp::Sub };
    ctx.add_inst(Inst::BinOp {
        result: result_local,
        op: binop,
        ty: Type::I32,
        lhs: Value::Local(cur_local),
        rhs: Value::Const(Const::Int(1)),
    });

    let store_val = if is_narrow {
        let trunc_local = ctx.alloc_local(TMP_INCDEC_TRUNC, op_ty.clone());
        ctx.add_inst(Inst::Cast {
            result: trunc_local,
            op: CastOp::Trunc,
            ty_src: Type::I32,
            src: Value::Local(result_local),
            ty_dst: op_ty.clone(),
        });
        Value::Local(trunc_local)
    } else {
        Value::Local(result_local)
    };

    ctx.add_inst(Inst::Store {
        ty: op_ty.clone(),
        value: store_val.clone(),
        ptr: addr,
    });

    Ok(ExprValue::Value(op_ty, store_val))
}

/// Lower post-increment/decrement (x++, x--), returns the old value before modification.
pub fn lower_post_inc_dec(
    is_increment: bool,
    operand: ExprValue,
    ctx: &mut FunctionContext,
) -> LoweringResult<ExprValue> {
    if !operand.is_lvalue() {
        return Err(LoweringError::UnsupportedExpr(
            "increment/decrement requires lvalue".to_string(),
        ));
    }

    let op_ty = operand.ty().clone();
    let addr = operand.into_raw();
    // p++  =  old = p; p = (T*)((char*)p + sizeof(T)); return old
    // p--  =  old = p; p = (T*)((char*)p - sizeof(T)); return old
    if let Type::Ptr(ref pointee) = op_ty {
        // load current pointer value (this is the value we return)
        let old_local = ctx.alloc_local(TMP_PTR_POSTINC_OLD, op_ty.clone());
        ctx.add_inst(Inst::Load {
            result: old_local,
            ty: op_ty.clone(),
            ptr: addr.clone(),
        });

        // gep with index +/-1 -- Gep already scales by sizeof(pointee)
        let index = if is_increment {
            Value::Const(Const::Int(1))
        } else {
            Value::Const(Const::Int(-1))
        };
        let new_ptr = ctx.alloc_local(TMP_PTR_INCDEC, op_ty.clone());
        ctx.add_inst(Inst::Gep {
            result: new_ptr,
            elem_ty: *pointee.clone(),
            base: Value::Local(old_local),
            index,
        });

        // store new pointer back
        ctx.add_inst(Inst::Store {
            ty: op_ty.clone(),
            value: Value::Local(new_ptr),
            ptr: addr,
        });

        // post: return old value
        return Ok(ExprValue::Value(op_ty, Value::Local(old_local)));
    }

    let is_narrow = matches!(&op_ty, Type::I8 | Type::U8 | Type::I16 | Type::U16);

    let old_local = ctx.alloc_local(TMP_POSTINC_OLD, op_ty.clone());
    ctx.add_inst(Inst::Load {
        result: old_local,
        ty: op_ty.clone(),
        ptr: addr.clone(),
    });

    // C integer promotions: arithmetic at I32 width per IR contract
    let new_local = ctx.alloc_local(TMP_POSTINC_NEW, Type::I32);
    let binop = if is_increment { BinOp::Add } else { BinOp::Sub };
    ctx.add_inst(Inst::BinOp {
        result: new_local,
        op: binop,
        ty: Type::I32,
        lhs: Value::Local(old_local),
        rhs: Value::Const(Const::Int(1)),
    });

    let store_val = if is_narrow {
        let trunc_local = ctx.alloc_local(TMP_POSTINC_TRUNC, op_ty.clone());
        ctx.add_inst(Inst::Cast {
            result: trunc_local,
            op: CastOp::Trunc,
            ty_src: Type::I32,
            src: Value::Local(new_local),
            ty_dst: op_ty.clone(),
        });
        Value::Local(trunc_local)
    } else {
        Value::Local(new_local)
    };

    ctx.add_inst(Inst::Store {
        ty: op_ty.clone(),
        value: store_val,
        ptr: addr,
    });

    Ok(ExprValue::Value(op_ty, Value::Local(old_local)))
}
