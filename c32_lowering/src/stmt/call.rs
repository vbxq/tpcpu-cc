//! call expression/statement lowering

use crate::context::FunctionContext;
use crate::errors::{LoweringError, LoweringResult};
use crate::expr::{materialize_rvalue, ExprValue};
use crate::kinds::CursorKind;
use c32_frontend_clang::clang::ClangCursor;
use c32_ir_base::Type;

use super::expr_stmt::peel_wrapped_expr_cursor;
use super::lower_expr_dispatch::lower_expr;

pub(super) fn lower_call_stmt(
    cursor: &ClangCursor,
    ctx: &mut FunctionContext,
) -> LoweringResult<()> {
    let call_result = lower_call_expr(cursor, ctx)?;
    let _ = call_result;
    Ok(())
}

/// unified call lowering for both statement and expression contexts, handles both direct calls (`foo(42)`) and indirect calls through function pointers (`fp(42)`).
pub(super) fn lower_call_expr(
    cursor: &ClangCursor,
    ctx: &mut FunctionContext,
) -> LoweringResult<ExprValue> {
    let mut children = cursor.children();
    let all_children = children.collect_direct();

    if all_children.is_empty() {
        return Err(LoweringError::UnsupportedExpr(
            "empty call expression".to_string(),
        ));
    }

    // first child is usually the function reference (DeclRefExpr)
    let func_cursor = peel_wrapped_expr_cursor(&all_children[0]);
    let func_kind = CursorKind::from(func_cursor.kind());

    let arg_cursors: Vec<_> = all_children[1..].to_vec();

    // indirect call via expression that evaluates to a function pointer
    // when the function expression is a MemberRefExpr, dereference, or any non-DeclRefExpr/UnexposedExpr kind, evaluate it as an expression to
    // get the function pointer value, then dispatch as indirect
    if !matches!(
        func_kind,
        CursorKind::DeclRefExpr | CursorKind::UnexposedExpr
    ) {
        let fn_val = lower_expr(&all_children[0], ctx)?;
        let fn_ty = fn_val.ty().clone();
        // duplicate
        if matches!(&fn_ty, Type::FnPtr { .. }) {
            let fn_val = materialize_rvalue(fn_val, ctx)?;
            let fn_ptr = fn_val.into_raw();
            return crate::expr::lower_call_indirect(fn_ptr, &fn_ty, arg_cursors, ctx);
        }
        // if the type is a pointer to a function pointer, dereference it
        if let Type::Ptr(inner) = &fn_ty {
            if matches!(inner.as_ref(), Type::FnPtr { .. }) {
                let fn_val = materialize_rvalue(fn_val, ctx)?;
                let fn_ptr = fn_val.into_raw();
                let fnptr_ty = inner.as_ref();
                return crate::expr::lower_call_indirect(fn_ptr, fnptr_ty, arg_cursors, ctx);
            }
        }
        return Err(LoweringError::UnsupportedExpr(format!(
            "call with non-callable expression of type {:?} (kind {})",
            fn_ty,
            func_cursor.kind()
        )));
    }

    let func_name = func_cursor.spelling();
    if func_name.is_empty() {
        return Err(LoweringError::UnsupportedExpr(
            "call with empty function name".to_string(),
        ));
    }

    // compiler intrinsic: __asm("instruction")
    if func_name == "__asm" || func_name == "__tpcpu_asm" {
        if arg_cursors.len() != 1 {
            return Err(LoweringError::UnsupportedExpr(
                "__asm requires exactly one string literal argument".to_string(),
            ));
        }
        // peel through ImplicitCastExpr to reach the StringLiteral cursor
        let arg = peel_wrapped_expr_cursor(&arg_cursors[0]);
        let kind = CursorKind::from(arg.kind());
        if !matches!(kind, CursorKind::StringLiteral) {
            return Err(LoweringError::UnsupportedExpr(
                "__asm argument must be a string literal".to_string(),
            ));
        }
        let spelling = arg.spelling();
        // strip surrounding quotes from the literal
        let asm_text =
            if spelling.starts_with('"') && spelling.ends_with('"') && spelling.len() >= 2 {
                spelling[1..spelling.len() - 1].to_string()
            } else {
                spelling
            };
        ctx.add_inst(c32_ir::Inst::InlineAsm { code: asm_text });
        return Ok(ExprValue::Value(
            Type::Void,
            c32_ir::Value::Const(c32_ir::Const::Int(0)),
        ));
    }

    // check if this is an indirect call through a function pointer variable.
    // if `func_name` refers to a local variable of FnPtr type, it's indirect
    if let Some(local_id) = ctx.get_local(&func_name) {
        if let Some(ty) = ctx.get_local_type(local_id) {
            if matches!(ty, Type::FnPtr { .. }) {
                // load the function pointer value from the variable
                let fn_ptr_val = {
                    let result_local = ctx.alloc_local("_fnptr_load", ty.clone());
                    ctx.add_inst(c32_ir::Inst::Load {
                        result: result_local,
                        ty: ty.clone(),
                        ptr: c32_ir::Value::Local(local_id),
                    });
                    c32_ir::Value::Local(result_local)
                };
                return crate::expr::lower_call_indirect(fn_ptr_val, &ty, arg_cursors, ctx);
            }
        }
    }

    crate::expr::lower_call(&func_name, arg_cursors, ctx)
}
