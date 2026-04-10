//! return statement lowering

use crate::context::FunctionContext;
use crate::errors::{LoweringError, LoweringResult};
use crate::expr::{materialize_rvalue, ExprValue};
use c32_frontend_clang::clang::ClangCursor;
use c32_ir_base::Type;

use super::lower_expr_dispatch::lower_expr;

pub fn lower_return(value: Option<ExprValue>, ctx: &mut FunctionContext) -> LoweringResult<()> {
    // struct return MemCopy to sret pointer, then RetVoid
    if let (Some(sret_local), Some(ref sret_ty)) = (ctx.sret_local, ctx.sret_struct_ty.clone()) {
        if let Some(val) = value {
            let struct_name = match &sret_ty {
                Type::Struct(n) => n.clone(),
                _ => unreachable!("sret_struct_ty must be a Struct type"),
            };
            let struct_def = ctx.find_struct(&struct_name).ok_or_else(|| {
                LoweringError::UnsupportedExpr(format!(
                    "struct '{}' not found for return",
                    struct_name
                ))
            })?;
            let struct_size = struct_def.size;

            // get address of the return value (must be an lvalue / addressable)
            let val = crate::expr::decay_if_array(val, ctx)?;
            let src_raw = val.into_raw();
            let src_addr = if let c32_ir::Value::Local(id) = src_raw {
                let local_ty = ctx.get_local_type(id);
                if local_ty
                    .as_ref()
                    .map_or(false, |t| matches!(t, Type::Struct(_)))
                {
                    let addr = ctx.alloc_local("__ret_src", Type::Ptr(Box::new(sret_ty.clone())));
                    ctx.add_inst(c32_ir::Inst::AddrOf {
                        result: addr,
                        ty: sret_ty.clone(),
                        local: id,
                    });
                    c32_ir::Value::Local(addr)
                } else {
                    c32_ir::Value::Local(id)
                }
            } else {
                src_raw
            };

            // load the sret pointer (it's a param holding the caller's destination address)
            let dst_ptr = ctx.alloc_local("__ret_dst", Type::Ptr(Box::new(sret_ty.clone())));
            ctx.add_inst(c32_ir::Inst::Load {
                result: dst_ptr,
                ty: Type::Ptr(Box::new(sret_ty.clone())),
                ptr: c32_ir::Value::Local(sret_local),
            });

            // MemCopy from return value to sret destination
            ctx.add_inst(c32_ir::Inst::MemCopy {
                dst: c32_ir::Value::Local(dst_ptr),
                src: src_addr,
                size: struct_size,
            });
        }
        ctx.set_terminator(c32_ir::Terminator::RetVoid);
        return Ok(());
    }

    // normal scalar/void return
    let ret_ty = ctx.ret_ty.clone();

    let terminator = match value {
        Some(val) => {
            // array decay in return: e.g. `return arr;` when returning pointer
            let val = crate::expr::decay_if_array(val, ctx)?;
            let val = materialize_rvalue(val, ctx)?;
            // If the expression type differs from the declared return type, insert a conversion (C return semantics)
            let ret_val = if *val.ty() != ret_ty && ret_ty != Type::Void {
                let converted = crate::expr::lower_cast(val, &ret_ty, ctx)?;
                converted.into_raw()
            } else {
                val.into_raw()
            };
            c32_ir::Terminator::Ret {
                ty: ret_ty,
                value: ret_val,
            }
        }
        None => c32_ir::Terminator::RetVoid,
    };

    ctx.set_terminator(terminator);
    Ok(())
}

pub(super) fn lower_return_stmt(
    cursor: &ClangCursor,
    ctx: &mut FunctionContext,
) -> LoweringResult<()> {
    let mut children = cursor.children();
    let all_children = children.collect_direct();

    let return_value = all_children
        .first()
        .map(|child| lower_expr(child, ctx))
        .transpose()?;

    lower_return(return_value, ctx)
}
