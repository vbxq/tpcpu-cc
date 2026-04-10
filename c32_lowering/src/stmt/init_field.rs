//! struct field initialization and zero-fill helpers

use crate::context::FunctionContext;
use crate::errors::{LoweringError, LoweringResult};
use crate::expr::materialize_rvalue;
use crate::kinds::CursorKind;
use c32_frontend_clang::clang::ClangCursor;

use super::lower_expr_dispatch::lower_expr;
use super::struct_init::unwrap_designated_init;

/// emit the initialization of a single struct/union field from an AST cursor
/// handles nested structs, arrays, and scalars uniformly
pub(super) fn emit_init_field_value(
    field_addr: c32_ir::Value,
    field: &c32_ir::r#struct::StructField,
    elem_cursor: &ClangCursor,
    struct_name: &str,
    ctx: &mut FunctionContext,
) -> LoweringResult<()> {
    // nested struct field with sub-InitListExpr: recurse in-place
    if matches!(&field.ty, c32_ir_base::Type::Struct(_))
        && matches!(
            CursorKind::from(elem_cursor.kind()),
            CursorKind::InitListExpr
        )
    {
        super::struct_init::emit_struct_init_at_addr(
            field_addr.clone(),
            &field.ty,
            elem_cursor,
            ctx,
        )?;
    } else if matches!(&field.ty, c32_ir_base::Type::Struct(_)) {
        // struct field initialized from expression: MemCopy
        let elem_val = lower_expr(elem_cursor, ctx)?;
        let raw = elem_val.into_raw();
        let src_addr = crate::expr::emit_struct_addr(raw, &field.ty, ctx);
        let inner_name = match &field.ty {
            c32_ir_base::Type::Struct(n) => n.clone(),
            _ => unreachable!(),
        };
        let inner_def = ctx
            .find_struct(&inner_name)
            .ok_or_else(|| LoweringError::NotFound(format!("struct '{}' not found", inner_name)))?;
        ctx.add_inst(c32_ir::Inst::MemCopy {
            dst: field_addr,
            src: src_addr,
            size: inner_def.size,
        });
    } else if let c32_ir_base::Type::Array(ref arr_elem_ty, arr_count) = field.ty {
        // array field with sub-InitListExpr: store each element via Gep
        if matches!(
            CursorKind::from(elem_cursor.kind()),
            CursorKind::InitListExpr
        ) {
            let mut arr_children = elem_cursor.children();
            let arr_elements = arr_children.collect_direct();
            for (j, arr_elem) in arr_elements.iter().enumerate() {
                if j >= arr_count as usize {
                    break;
                }
                let arr_elem = unwrap_designated_init(arr_elem);
                let ev = lower_expr(&arr_elem, ctx)?;
                let ev = materialize_rvalue(ev, ctx)?;
                let ev_raw = if *ev.ty() != **arr_elem_ty {
                    let converted = crate::expr::lower_cast(ev, arr_elem_ty, ctx)?;
                    converted.into_raw()
                } else {
                    ev.into_raw()
                };
                let elem_ptr =
                    ctx.alloc_local("_arr_init", c32_ir_base::Type::Ptr(arr_elem_ty.clone()));
                ctx.add_inst(c32_ir::Inst::Gep {
                    result: elem_ptr,
                    elem_ty: *arr_elem_ty.clone(),
                    base: field_addr.clone(),
                    index: c32_ir::Value::Const(c32_ir::Const::Int(j as i64)),
                });
                ctx.add_inst(c32_ir::Inst::Store {
                    ty: *arr_elem_ty.clone(),
                    value: ev_raw,
                    ptr: c32_ir::Value::Local(elem_ptr),
                });
            }
            // zero-fill remaining array elements
            for j in arr_elements.len()..(arr_count as usize) {
                let elem_ptr =
                    ctx.alloc_local("_arr_zero", c32_ir_base::Type::Ptr(arr_elem_ty.clone()));
                ctx.add_inst(c32_ir::Inst::Gep {
                    result: elem_ptr,
                    elem_ty: *arr_elem_ty.clone(),
                    base: field_addr.clone(),
                    index: c32_ir::Value::Const(c32_ir::Const::Int(j as i64)),
                });
                emit_zero_fill_field(c32_ir::Value::Local(elem_ptr), arr_elem_ty, ctx)?;
            }
        } else {
            // array field from expression
            let elem_val = lower_expr(elem_cursor, ctx)?;
            let elem_val = materialize_rvalue(elem_val, ctx)?;
            let elem_raw = elem_val.into_raw();
            ctx.add_inst(c32_ir::Inst::Store {
                ty: field.ty.clone(),
                value: elem_raw,
                ptr: field_addr,
            });
        }
    } else {
        // scalar/pointer field: lower and store
        let elem_val = lower_expr(elem_cursor, ctx)?;
        let elem_val = materialize_rvalue(elem_val, ctx)?;
        let elem_raw = if *elem_val.ty() != field.ty {
            let converted = crate::expr::lower_cast(elem_val, &field.ty, ctx)?;
            converted.into_raw()
        } else {
            elem_val.into_raw()
        };
        ctx.add_inst(c32_ir::Inst::Store {
            ty: field.ty.clone(),
            value: elem_raw,
            ptr: field_addr,
        });
    }
    let _ = struct_name; // used in error context if needed
    Ok(())
}

pub(super) fn emit_zero_fill_field(
    addr: c32_ir::Value,
    ty: &c32_ir_base::Type,
    ctx: &mut FunctionContext,
) -> LoweringResult<()> {
    match ty {
        c32_ir_base::Type::Struct(name) => {
            let struct_def = ctx
                .find_struct(name)
                .ok_or_else(|| LoweringError::NotFound(format!("struct '{}' not found", name)))?;
            let fields = struct_def.fields.clone();
            for (i, field) in fields.iter().enumerate() {
                let field_addr = ctx.alloc_local(
                    "_zero_field",
                    c32_ir_base::Type::Ptr(Box::new(field.ty.clone())),
                );
                ctx.add_inst(c32_ir::Inst::FieldAddr {
                    result: field_addr,
                    struct_name: name.clone(),
                    base: addr.clone(),
                    field_index: i as u32,
                });
                emit_zero_fill_field(c32_ir::Value::Local(field_addr), &field.ty, ctx)?;
            }
        }
        c32_ir_base::Type::Array(elem_ty, count) => {
            for i in 0..(*count as u32) {
                let elem_addr =
                    ctx.alloc_local("_zero_elem", c32_ir_base::Type::Ptr(elem_ty.clone()));
                ctx.add_inst(c32_ir::Inst::Gep {
                    result: elem_addr,
                    elem_ty: *elem_ty.clone(),
                    base: addr.clone(),
                    index: c32_ir::Value::Const(c32_ir::Const::Int(i as i64)),
                });
                emit_zero_fill_field(c32_ir::Value::Local(elem_addr), elem_ty, ctx)?;
            }
        }
        _ => {
            ctx.add_inst(c32_ir::Inst::Store {
                ty: ty.clone(),
                value: c32_ir::Value::Const(c32_ir::Const::Int(0)),
                ptr: addr,
            });
        }
    }
    Ok(())
}
