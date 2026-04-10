//! expression statement lowering and unary operator helpers

use crate::context::FunctionContext;
use crate::errors::{LoweringError, LoweringResult};
use crate::expr::{is_comparison_op, is_logical_op, materialize_rvalue};
use crate::expr::{lower_binop, lower_comparison, ExprValue};
use crate::kinds::CursorKind;
use c32_frontend_clang::clang::ClangCursor;
use c32_ir_base::Type;

use super::lower_expr_dispatch::lower_expr;

/// detect a unary operator when cursor.spelling() is empty
/// uses libclang's tokenization API to get the actual operator token so we don't read the source file entierly
pub(super) fn detect_unary_op_from_source(
    cursor: &ClangCursor,
    operand: &ClangCursor,
) -> LoweringResult<String> {
    let all_tokens = cursor.all_tokens();

    if let Some(op) = cursor.unary_operator_spelling() {
        return Ok(op);
    }

    // try tokenization first, this uses libclang's own tokenizer.
    if let Some(op) = cursor.operator_token() {
        // operator_token() returns the first punctuation token.
        // for postfix member/subscript expressions like `p->val++`, `(*p).val++`, or `arr[i]++`,
        // the first punctuation is `->`, `.`, `(`, or `[`
        // part of the operand, not the unary operator, in those cases, scan in reverse for trailing
        if op == "->" || op == "." || op == "(" || op == "[" || op == ")" || op == "]" {
            if let Some(trailing) = cursor.trailing_incdec_token() {
                return Ok(trailing);
            }
            // fall through to other detection methods
        } else {
            return Ok(op);
        }
    }
    // fallback: try first_token
    if let Some(tok) = cursor.first_token() {
        if matches!(tok.as_str(), "++" | "--" | "!" | "-" | "~" | "&" | "*") {
            return Ok(tok);
        }
    }
    // macro-expanded unary expressions often include wrapping parentheses, for example`(!ttistable(t))`,
    // where the first punctuation token is `(` and the actualoperator only appears in the full token stream.
    // scan that stream before falling back to type-based inference
    if let Some(trailing) = all_tokens
        .iter()
        .rev()
        .find(|tok| matches!(tok.as_str(), "++" | "--"))
    {
        return Ok(trailing.clone());
    }
    let mut iter = all_tokens.iter().peekable();
    while let Some(tok) = iter.peek() {
        if matches!(tok.as_str(), "(" | "[" | ")" | "]") {
            iter.next();
            continue;
        }
        break;
    }
    for tok in iter {
        if matches!(tok.as_str(), "++" | "--" | "!" | "-" | "~" | "&" | "*") {
            return Ok(tok.clone());
        }
    }
    // semantic fallback for macro-expanded nodes where tokenization fails
    // infer the operator from the cursor and operand types by counting pointer levels.
    let cursor_type = cursor.type_spelling().unwrap_or_default();
    let operand_type = operand.type_spelling().unwrap_or_default();
    let cursor_stars = cursor_type.matches('*').count();
    let operand_stars = operand_type.matches('*').count();
    if cursor_stars > operand_stars {
        // result has more pointer levels than operand -> address-of (&)
        return Ok("&".to_string());
    }
    if cursor_stars < operand_stars {
        // result has fewer pointer levels -> dereference (*)
        return Ok("*".to_string());
    }
    // same pointer type for both cursor and operand: likely pointer inc/dec.
    // in macro-expanded code, tokenization may not work, so we infer from thefact that UnaryOperator on a pointer
    // with same result type is ++ or --, default to postfix ++ since that is by far the most common case
    if cursor_stars > 0 && cursor_stars == operand_stars {
        return Ok("++".to_string());
    }
    // same number of stars: could be negation (-), logical not (!), or other unary op
    // for integer-like types with no stars -> negation
    if cursor_stars == 0 && operand_stars == 0 {
        return Ok("-".to_string());
    }
    Err(LoweringError::UnsupportedExpr(
        "could not determine unary operator (tokenization failed)".to_string(),
    ))
}

pub(super) fn lower_addr_of(
    operand: ExprValue,
    ctx: &mut FunctionContext,
) -> LoweringResult<ExprValue> {
    // &function is equivalent to function (both give the function pointer)
    // C allows &fn_name even though fn_name already decays to a pointer.
    if matches!(operand.ty(), Type::FnPtr { .. }) && !operand.is_lvalue() {
        return Ok(operand);
    }
    if !operand.is_lvalue() {
        return Err(LoweringError::UnsupportedExpr(
            "address-of requires lvalue".to_string(),
        ));
    }

    let pointee_ty = operand.ty().clone();
    let addr = operand.into_raw();
    let ptr_ty = Type::Ptr(Box::new(pointee_ty.clone()));

    // for locals that are not already pointers, emit AddrOf to compute the address
    // ensures the backend emits `bprel` to get the address, not `bprel mread` to load the value
    // (which would fail for struct types)
    if let c32_ir::Value::Local(local_id) = addr {
        // if this local already holds a computed address (for example a GEP result from arr[i]),
        // the value in the slot IS the element address; return it directly.
        // we detect this by checking whether the local's type is Ptr(pointee_ty), like one pointer level more than the operand's
        // declared type, in contrast for a plain pointer variable like `char *p`, local_ty == pointee_ty (both Ptr(I8)),
        // so we must emit AddrOf to get the stack address of the variable
        let local_ty = ctx.get_local_type(local_id);
        if let Some(lt) = &local_ty {
            if matches!(lt, Type::Ptr(_)) && *lt != pointee_ty {
                return Ok(ExprValue::Value(ptr_ty, c32_ir::Value::Local(local_id)));
            }
        }
        let result_local = ctx.alloc_local("_addr_of_tmp", ptr_ty.clone());
        ctx.add_inst(c32_ir::Inst::AddrOf {
            result: result_local,
            ty: pointee_ty,
            local: local_id,
        });
        Ok(ExprValue::Value(ptr_ty, c32_ir::Value::Local(result_local)))
    } else {
        // for global refs or other values, the address is already a value
        Ok(ExprValue::Value(ptr_ty, addr))
    }
}

pub(super) fn peel_wrapped_expr_cursor(cursor: &ClangCursor) -> ClangCursor {
    let mut current = cursor.clone();
    loop {
        let kind = CursorKind::from(current.kind());
        if matches!(
            kind,
            CursorKind::ImplicitCastExpr | CursorKind::TypeRef | CursorKind::UnexposedExpr
        ) {
            let mut children = current.children();
            let wrapped = children.collect_direct();
            if let Some(first) = wrapped.first() {
                current = first.clone();
                continue;
            }
        }
        return current;
    }
}

pub(super) fn lower_deref(
    operand: ExprValue,
    ctx: &mut FunctionContext,
) -> LoweringResult<ExprValue> {
    let operand = materialize_rvalue(operand, ctx)?;
    let op_ty = operand.ty().clone();

    match &op_ty {
        Type::Ptr(inner) => {
            let pointee_ty = inner.as_ref().clone();
            let ptr_val = operand.into_raw();
            Ok(ExprValue::LValue(pointee_ty, ptr_val))
        }
        // dereferencing a function pointer is a no-op in C: (*f)(args) == f(args).
        // the function designator decays back to a function pointer
        Type::FnPtr { .. } => {
            let val = operand.into_raw();
            Ok(ExprValue::Value(op_ty, val))
        }
        _ => Err(LoweringError::UnsupportedExpr(
            "dereference requires pointer type".to_string(),
        )),
    }
}

pub(super) fn lower_expr_stmt(
    cursor: &ClangCursor,
    ctx: &mut FunctionContext,
) -> LoweringResult<()> {
    // for compound assignments, unary ops, and paren exprs, delegate to lower_expr which handles them.
    // the result is discarded (statement context).
    let kind = CursorKind::from(cursor.kind());
    if matches!(
        kind,
        CursorKind::CompoundAssignOperator | CursorKind::UnaryOperator | CursorKind::ParenExpr
    ) {
        let _result = lower_expr(cursor, ctx);
        // ignore errors from void cast expressions like ((void)0) from va_end
        return match _result {
            Ok(_) => Ok(()),
            Err(LoweringError::TypeMismatch(msg)) if msg.contains("Void") => Ok(()),
            Err(e) => Err(e),
        };
    }

    let mut children = cursor.children();
    let all_children = children.collect_direct();

    if all_children.len() >= 2 {
        let op = cursor
            .binary_operator_spelling()
            .or_else(|| {
                let spelling = cursor.spelling();
                (!spelling.is_empty()).then_some(spelling)
            })
            .unwrap_or_default();

        if is_comparison_op(&op) {
            let lhs = lower_expr(&all_children[0], ctx)?;
            let rhs = lower_expr(&all_children[1], ctx)?;
            lower_comparison(&op, lhs, rhs, ctx)?;
        } else if is_logical_op(&op) {
            // logical operators in statement context (not as value) need to be handled
            // they must produce a value, so we need to handle the result
            if all_children.len() >= 2 {
                let lhs = lower_expr(&all_children[0], ctx)?;
                let rhs_cursor = &all_children[1];

                match op.as_str() {
                    "&&" => {
                        let _result = crate::expr::lower_logical_and(lhs, rhs_cursor, ctx)?;
                    }
                    "||" => {
                        let _result = crate::expr::lower_logical_or(lhs, rhs_cursor, ctx)?;
                    }
                    _ => {}
                }
            }
        } else {
            let lhs = lower_expr(&all_children[0], ctx)?;
            let rhs = lower_expr(&all_children[1], ctx)?;
            lower_binop(&op, lhs, rhs, ctx)?;
        }
    } else if all_children.len() == 1 {
        // handle unary operators in statement context, delegate to lower_expr, which will properly validate the operator type
        let _result = lower_expr(cursor, ctx)?;
    }

    Ok(())
}
