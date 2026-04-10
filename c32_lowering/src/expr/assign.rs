//! assignement lowering

use super::{emit_struct_addr, materialize_rvalue, ExprValue};
use crate::context::FunctionContext;
use crate::errors::{LoweringError, LoweringResult};
use c32_ir::Inst;
use c32_ir_base::Type;

pub fn lower_assignment(
    lhs: ExprValue,
    rhs: ExprValue,
    ctx: &mut FunctionContext,
) -> LoweringResult<ExprValue> {
    let lhs_ty = lhs.ty().clone();

    // Struct assignment: emit MemCopy instead of scalar Store
    if let Type::Struct(ref struct_name) = lhs_ty {
        let struct_def = ctx.find_struct(struct_name).ok_or_else(|| {
            LoweringError::NotFound(format!("struct '{}' not found for assignment", struct_name))
        })?;
        let struct_size = struct_def.size;
        // LHS must be an lvalue (address of destination struct)
        let lhs_raw = lhs.into_raw();
        let dst_addr = emit_struct_addr(lhs_raw.clone(), &lhs_ty, ctx);
        // RHS must be an lvalue too (address of source struct)
        let rhs = super::literal::decay_if_array(rhs, ctx)?;
        let rhs_raw = rhs.into_raw();
        let src_addr = emit_struct_addr(rhs_raw, &lhs_ty, ctx);
        
        ctx.add_inst(Inst::MemCopy {
            dst: dst_addr,
            src: src_addr,
            size: struct_size,
        });

        // LHS as an lvalue
        return Ok(ExprValue::LValue(lhs_ty, lhs_raw));
    }

    // scalar assignment (original path)
    let lhs_addr = lhs.into_raw();
    // array decay on RHS, for example `int *p = arr;`
    let rhs = super::literal::decay_if_array(rhs, ctx)?;
    let rhs_ty = rhs.ty().clone();
    let rhs = materialize_rvalue(rhs, ctx)?;
    // if types differ, insert an implicit conversion to match the LHS type, that's C assignment semantics by the way, the RHS is converted to the type of the LHS.
    let store_val = if rhs_ty != lhs_ty && lhs_ty != Type::Void {
        let converted = super::cast::lower_cast(rhs, &lhs_ty, ctx)?;
        converted.into_raw()
    } else {
        rhs.into_raw()
    };

    let inst = Inst::Store {
        ty: lhs_ty.clone(),
        value: store_val.clone(),
        ptr: lhs_addr,
    };
    ctx.add_inst(inst);

    Ok(ExprValue::Value(lhs_ty, store_val))
}
