//! expression dispatch (the main lower_expr function)

use crate::context::FunctionContext;
use crate::errors::{LoweringError, LoweringResult};
use crate::expr::{is_comparison_op, is_logical_op, materialize_rvalue};
use crate::expr::{lower_binop, lower_comparison, ExprValue};
use crate::kinds::CursorKind;
use crate::types::parse_int_token;
use c32_frontend_clang::clang::ClangCursor;
use c32_ir::Terminator;
use c32_ir_base::Type;

use super::call::lower_call_expr;
use super::expr_stmt::{detect_unary_op_from_source, lower_addr_of, lower_deref};
use super::string_literal::parse_string_literal_bytes;

pub(crate) fn lower_expr(
    cursor: &ClangCursor,
    ctx: &mut FunctionContext,
) -> LoweringResult<ExprValue> {
    let kind = CursorKind::from(cursor.kind());

    match kind {
        CursorKind::IntegerLiteral => {
            // try libclang's evaluate API first (handles hex, octal, suffixes)
            if let Some(value) = cursor.evaluate_as_int() {
                return crate::expr::lower_integer_literal(value, None);
            }
            // fallback: parse cursor spelling
            let spelling = cursor.spelling();
            if let Ok(value) = spelling.parse::<i64>() {
                return crate::expr::lower_integer_literal(value, None);
            }
            // fallback: tokenize to get the actual literal text
            if let Some(token) = cursor.first_token() {
                if let Some(value) = parse_int_token(&token) {
                    return crate::expr::lower_integer_literal(value, None);
                }
            }
            Err(LoweringError::UnsupportedExpr(format!(
                "integer literal is not a valid integer: {}",
                spelling
            )))
        }
        CursorKind::FloatingLiteral => {
            // try libclang's evaluate API first
            if let Some(value) = cursor.evaluate_as_float() {
                return crate::expr::lower_float_literal(value, None);
            }
            // fallback: parse cursor spelling or first token
            let spelling = cursor.spelling();
            if let Some(token) = cursor.first_token() {
                // strip trailing 'f' or 'F' suffix
                let cleaned: String = token.trim_end_matches(|c| c == 'f' || c == 'F').to_string();
                if let Ok(value) = cleaned.parse::<f64>() {
                    return crate::expr::lower_float_literal(value, None);
                }
            }
            if let Ok(value) = spelling.parse::<f64>() {
                return crate::expr::lower_float_literal(value, None);
            }
            Err(LoweringError::UnsupportedExpr(format!(
                "floating literal is not a valid float: {}",
                spelling
            )))
        }
        CursorKind::DeclRefExpr => {
            let name = cursor.spelling();
            crate::expr::lower_var_ref(&name, ctx)
        }
        CursorKind::ParmDecl => {
            // ParmDecl can appear in expression context in macro-expanded code because clang sometimes exposes parameter references as ParmDecl kind
            let name = cursor.spelling();
            if name.is_empty() {
                // empty ParmDecl in expression context: skip (likely from macro expansion)
                // return a dummy zero value.
                crate::expr::lower_integer_literal(0, None)
            } else {
                crate::expr::lower_var_ref(&name, ctx)
            }
        }
        CursorKind::ImplicitCastExpr => {
            let mut children = cursor.children();
            let all_children = children.collect_direct();
            if let Some(first) = all_children.first() {
                lower_expr(first, ctx)
            } else {
                Err(LoweringError::UnsupportedExpr(
                    "empty ImplicitCastExpr".to_string(),
                ))
            }
        }
        CursorKind::TypeRef => {
            let mut children = cursor.children();
            let all_children = children.collect_direct();
            if let Some(first) = all_children.first() {
                lower_expr(first, ctx)
            } else {
                // TypeRef with no children is a type reference marker, not a value
                // returning 0 silently would produce wrong code.
                Err(LoweringError::UnsupportedExpr(
                    "TypeRef with no children cannot produce a value".to_string(),
                ))
            }
        }
        CursorKind::UnexposedExpr => {
            let mut children = cursor.children();
            let all_children = children.collect_direct();

            // detect simple member reference a.b, even if Clang inserts wrappers like TypeRef
            let mut field_cursor = None;
            let mut base_cursor = None;
            for child in all_children.iter() {
                let child_kind = CursorKind::from(child.kind());
                if field_cursor.is_none() && child_kind.is_member_ref_field_marker() {
                    field_cursor = Some(child);
                    continue;
                }
                if base_cursor.is_none() && matches!(child_kind, CursorKind::DeclRefExpr) {
                    base_cursor = Some(child);
                }
            }
            if let (Some(base_cursor), Some(field_cursor)) = (base_cursor, field_cursor) {
                return crate::expr::lower_member_ref_from_cursors(base_cursor, field_cursor, ctx);
            }

            // handle arrow operator (p->field) in UnexposedExpr context
            if all_children.len() == 3 {
                let child0_kind = CursorKind::from(all_children[0].kind());
                let child1_kind = CursorKind::from(all_children[1].kind());
                let child2_kind = CursorKind::from(all_children[2].kind());
                if child0_kind.is_member_ref_field_marker()
                    && child1_kind.is_unexposed_expr_marker()
                    && matches!(child2_kind, CursorKind::DeclRefExpr)
                {
                    let field_name = all_children[0].spelling();
                    let base_cursor = &all_children[2];
                    return crate::expr::lower_member_ref_from_name(base_cursor, &field_name, ctx);
                }
            }

            let type_spelling = cursor.type_spelling().unwrap_or_default();
            if type_spelling.contains('(') && type_spelling.contains(')') {
                if all_children.is_empty() {
                    return Err(LoweringError::UnsupportedExpr(
                        "empty call expression".to_string(),
                    ));
                }
                // function pointer type (e.g. "void (*)(void)") must not be treated as a function CALL !!
                // when the type spelling containsa function pointer pattern "(*)" / "(*volatile)" / etc., it is a function-pointer
                // value expression (reading a fnptr froma struct field, variable, etc.), unwrap to child.
                if type_spelling.contains("(*") {
                    if let Some(first) = all_children.iter().find(|child| {
                        !matches!(CursorKind::from(child.kind()), CursorKind::TypeRef)
                    }) {
                        return lower_expr(first, ctx);
                    }
                }
                // if there's only one child and it's a DeclRefExpr, this is a value reference, NOT a call !!
                // handle both:
                // - function-to-pointer decay: `fp = foo` where foo is a function
                // - function pointer variable reference: `fp` used as a value
                if all_children.len() == 1 {
                    let child_kind = CursorKind::from(all_children[0].kind());
                    if matches!(child_kind, CursorKind::DeclRefExpr) {
                        let name = all_children[0].spelling();
                        // check if it's a function name (decay) or a FnPtr variable (reference)
                        if ctx.get_func_as_fnptr_type(&name).is_some() {
                            return crate::expr::lower_var_ref(&name, ctx);
                        }
                        if let Some(local_id) = ctx.get_local(&name) {
                            if let Some(ty) = ctx.get_local_type(local_id) {
                                if matches!(ty, Type::FnPtr { .. }) {
                                    return crate::expr::lower_var_ref(&name, ctx);
                                }
                            }
                        }
                    }
                }
                let func_cursor = &all_children[0];
                let func_kind = CursorKind::from(func_cursor.kind());
                // for non-standard function references (e.g., dereferenced function pointers, call results used as fnptrs),
                // evaluate the expression and dispatch as indirect call.
                if !matches!(
                    func_kind,
                    CursorKind::DeclRefExpr | CursorKind::MemberRefExpr | CursorKind::UnexposedExpr
                ) {
                    let arg_cursors: Vec<_> = all_children[1..].to_vec();
                    let fn_val = lower_expr(&all_children[0], ctx)?;
                    let fn_ty = fn_val.ty().clone();
                    // duplicated ik
                    if matches!(&fn_ty, Type::FnPtr { .. }) {
                        let fn_val = materialize_rvalue(fn_val, ctx)?;
                        let fn_ptr = fn_val.into_raw();
                        return crate::expr::lower_call_indirect(fn_ptr, &fn_ty, arg_cursors, ctx);
                    }
                    if let Type::Ptr(inner) = &fn_ty {
                        if matches!(inner.as_ref(), Type::FnPtr { .. }) {
                            let fn_val = materialize_rvalue(fn_val, ctx)?;
                            let fn_ptr = fn_val.into_raw();
                            return crate::expr::lower_call_indirect(fn_ptr, inner.as_ref(), arg_cursors, ctx);
                        }
                    }
                    return Err(LoweringError::UnsupportedExpr(format!(
                        "call with non-callable expression of type {:?} (kind {})",
                        fn_ty,
                        func_cursor.kind()
                    )));
                }
                let func_name = func_cursor.spelling();
                let arg_cursors: Vec<_> = all_children[1..].to_vec();
                // check if this is an indirect call through a function pointer, (same logic as lower_call_expr, but for the UnexposedExpr path)
                if let Some(local_id) = ctx.get_local(&func_name) {
                    if let Some(ty) = ctx.get_local_type(local_id) {
                        if matches!(ty, Type::FnPtr { .. }) {
                            let fn_ptr_val = {
                                let result_local = ctx.alloc_local("_fnptr_load", ty.clone());
                                ctx.add_inst(c32_ir::Inst::Load {
                                    result: result_local,
                                    ty: ty.clone(),
                                    ptr: c32_ir::Value::Local(local_id),
                                });
                                c32_ir::Value::Local(result_local)
                            };
                            return crate::expr::lower_call_indirect(
                                fn_ptr_val,
                                &ty,
                                arg_cursors,
                                ctx,
                            );
                        }
                    }
                }
                return crate::expr::lower_call(&func_name, arg_cursors, ctx);
            }

            if let Some(first) = all_children
                .iter()
                .find(|child| !matches!(CursorKind::from(child.kind()), CursorKind::TypeRef))
            {
                // IMPORTANT!!! ArraySubscriptExpr must be checked BEFORE CallExpr !
                // for expressions like `table[hash(s)]`, both an ArraySubscriptExpr and a CallExpr appear in the recursive descendants
                // the subscript is the structurally higher-level expression and must take priority,; the CallExpr is just its index sub-expression.
                if let Some(array_cursor) = all_children.iter().find(|child| {
                    matches!(
                        CursorKind::from(child.kind()),
                        CursorKind::ArraySubscriptExpr
                    )
                }) {
                    return lower_expr(array_cursor, ctx);
                }
                if let Some(call_cursor) = all_children
                    .iter()
                    .find(|child| matches!(CursorKind::from(child.kind()), CursorKind::CallExpr))
                {
                    return lower_expr(call_cursor, ctx);
                }
                if let Some(unary_cursor) = all_children.iter().find(|child| {
                    matches!(
                        CursorKind::from(child.kind()),
                        CursorKind::UnaryOperator | CursorKind::UnaryExpr
                    )
                }) {
                    return lower_expr(unary_cursor, ctx);
                }
                if matches!(CursorKind::from(first.kind()), CursorKind::CallExpr) {
                    return lower_expr(first, ctx);
                }
                let filtered: Vec<_> = all_children
                    .iter()
                    .filter(|child| !matches!(CursorKind::from(child.kind()), CursorKind::TypeRef))
                    .collect();
                if filtered.len() >= 2 {
                    let op = cursor.spelling();
                    // only treat as binary op if the spelling looks like an operator
                    let is_operator = !op.is_empty()
                        && op.chars().all(|c| !c.is_ascii_alphanumeric() && c != '_');
                    if is_operator {
                        let lhs = lower_expr(filtered[0], ctx)?;
                        let rhs = lower_expr(filtered[1], ctx)?;
                        return lower_binop(&op, lhs, rhs, ctx);
                    }
                    // if spelling looks like an identifier (not an operator),
                    // this is likely an implicit cast wrapper, unwrap to first child.
                }
                lower_expr(first, ctx)
            } else {
                Err(LoweringError::UnsupportedExpr(
                    "empty UnexposedExpr".to_string(),
                ))
            }
        }
        CursorKind::MemberRefExpr => {
            let mut children = cursor.children();
            let all_children = children.collect_direct();

            let mut field_child = None;
            let mut base_child = None;
            for child in all_children.iter() {
                let child_kind = CursorKind::from(child.kind());
                if field_child.is_none() && child_kind.is_member_ref_field_marker() {
                    field_child = Some(child);
                    continue;
                }
                if base_child.is_none() && !matches!(child_kind, CursorKind::TypeRef) {
                    base_child = Some(child);
                }
            }

            if let (Some(base_cursor), Some(field_cursor)) = (base_child, field_child) {
                return crate::expr::lower_member_ref_from_cursors(base_cursor, field_cursor, ctx);
            }

            if let Some(base_cursor) = all_children
                .iter()
                .find(|child| !matches!(CursorKind::from(child.kind()), CursorKind::TypeRef))
            {
                let field_name = cursor.spelling();
                if !field_name.is_empty() {
                    return crate::expr::lower_member_ref_from_name(base_cursor, &field_name, ctx);
                }
            }

            if let Some(first) = all_children
                .iter()
                .find(|child| !matches!(CursorKind::from(child.kind()), CursorKind::TypeRef))
            {
                lower_expr(first, ctx)
            } else {
                Err(LoweringError::UnsupportedExpr(
                    "empty MemberRefExpr".to_string(),
                ))
            }
        }
        CursorKind::ConditionalOperator => {
            // ternary operator: cond ? then_expr : else_expr
            let mut children = cursor.children();
            let all_children = children.collect_direct();

            if all_children.len() < 3 {
                return Err(LoweringError::UnsupportedExpr(
                    "ternary operator requires 3 operands".to_string(),
                ));
            }

            // detect struct-typed ternary: use MemCopy path instead of scalar Store.
            let is_struct_ternary = {
                let type_spelling = all_children[1].type_spelling();
                type_spelling
                    .as_ref()
                    .and_then(|ts| crate::types::clang_type_to_c32_ctx(ts, &ctx.tu.typedef_map).ok())
                    .map_or(false, |ty| matches!(ty, Type::Struct(_)))
            };

            let cond = lower_expr(&all_children[0], ctx)?;
            let cond = materialize_rvalue(cond, ctx)?;
            let cond_val = cond.into_raw();

            let then_block_id = ctx.next_block_id();
            let else_block_id = ctx.next_block_id();
            let after_block_id = ctx.next_block_id();

            if is_struct_ternary {
                // struct ternary: allocate temp, MemCopy from each branch --
                // IMPORTANT ! allocate result and compute its address BEFORE the Branch terminator, so these instructions execute
                let struct_ty = {
                    let ts = all_children[1].type_spelling().unwrap();
                    crate::types::clang_type_to_c32_ctx(&ts, &ctx.tu.typedef_map)?
                };
                let struct_name = match &struct_ty {
                    Type::Struct(n) => n.clone(),
                    _ => unreachable!(),
                };
                let struct_def = ctx.find_struct(&struct_name).ok_or_else(|| {
                    LoweringError::NotFound(format!("struct '{}' not found", struct_name))
                })?;
                let struct_size = struct_def.size;

                let result_local = ctx.alloc_local("_ternary_struct", struct_ty.clone());
                let result_addr =
                    ctx.alloc_local("_ternary_dst", Type::Ptr(Box::new(struct_ty.clone())));
                ctx.add_inst(c32_ir::Inst::AddrOf {
                    result: result_addr,
                    ty: struct_ty.clone(),
                    local: result_local,
                });

                ctx.set_terminator(Terminator::Branch {
                    cond: cond_val,
                    then_block: then_block_id,
                    else_block: else_block_id,
                });

                // then block: MemCopy from then-value to temp
                ctx.start_new_block(then_block_id);
                let then_val = lower_expr(&all_children[1], ctx)?;
                let then_raw = then_val.into_raw();
                let then_src = crate::expr::emit_struct_addr(then_raw, &struct_ty, ctx);
                ctx.add_inst(c32_ir::Inst::MemCopy {
                    dst: c32_ir::Value::Local(result_addr),
                    src: then_src,
                    size: struct_size,
                });
                ctx.finalize_block(Terminator::Jump {
                    target: after_block_id,
                });

                // else block: MemCopy from else-value to temp
                ctx.start_new_block(else_block_id);
                let else_val = lower_expr(&all_children[2], ctx)?;
                let else_raw = else_val.into_raw();
                let else_src = crate::expr::emit_struct_addr(else_raw, &struct_ty, ctx);
                ctx.add_inst(c32_ir::Inst::MemCopy {
                    dst: c32_ir::Value::Local(result_addr),
                    src: else_src,
                    size: struct_size,
                });
                ctx.finalize_block(Terminator::Jump {
                    target: after_block_id,
                });

                ctx.start_new_block(after_block_id);
                Ok(ExprValue::LValue(
                    struct_ty,
                    c32_ir::Value::Local(result_local),
                ))
            } else {
                // Scalar ternary (original path)
                // determine the result type from clang's type annotation on the ConditionalOperator expression itself.
                // this correctly applies C's usual arithmetic conversions (like`unsigned char` vs `int` -> `int`).
                // fall back to the then-branch type if clang's type is not available.
                let ternary_result_ty = cursor
                    .type_spelling()
                    .as_ref()
                    .and_then(|ts| crate::types::clang_type_to_c32_ctx(ts, &ctx.tu.typedef_map).ok());

                ctx.set_terminator(Terminator::Branch {
                    cond: cond_val,
                    then_block: then_block_id,
                    else_block: else_block_id,
                });

                // then block
                ctx.start_new_block(then_block_id);
                let then_val = lower_expr(&all_children[1], ctx)?;
                let then_val = crate::expr::decay_if_array(then_val, ctx)?;
                let then_val = materialize_rvalue(then_val, ctx)?;
                let then_ty = then_val.ty().clone();

                // use clang's result type when available, otherwise fall back to the then-branch type
                let result_ty = ternary_result_ty.unwrap_or_else(|| then_ty.clone());

                // void ternary: both branches are side-effect-only (for eg `cond ? void_call() : (void)0`)
                // no vlaue to store
                if result_ty == Type::Void {
                    ctx.finalize_block(Terminator::Jump {
                        target: after_block_id,
                    });

                    ctx.start_new_block(else_block_id);
                    let _else_val = lower_expr(&all_children[2], ctx)?;
                    ctx.finalize_block(Terminator::Jump {
                        target: after_block_id,
                    });

                    ctx.start_new_block(after_block_id);
                    return Ok(ExprValue::Value(
                        Type::Void,
                        c32_ir::Value::Const(c32_ir::Const::Int(0)),
                    ));
                }

                let result_local = ctx.alloc_local("_ternary_result", result_ty.clone());
                let then_store_val = if then_ty != result_ty {
                    let converted = crate::expr::lower_cast(then_val, &result_ty, ctx)?;
                    converted.into_raw()
                } else {
                    then_val.into_raw()
                };
                ctx.add_inst(c32_ir::Inst::Store {
                    ty: result_ty.clone(),
                    value: then_store_val,
                    ptr: c32_ir::Value::Local(result_local),
                });
                ctx.finalize_block(Terminator::Jump {
                    target: after_block_id,
                });

                // else block
                ctx.start_new_block(else_block_id);
                let else_val = lower_expr(&all_children[2], ctx)?;
                let else_val = crate::expr::decay_if_array(else_val, ctx)?;
                let else_val = materialize_rvalue(else_val, ctx)?;
                let else_store_val = if *else_val.ty() != result_ty {
                    let converted = crate::expr::lower_cast(else_val, &result_ty, ctx)?;
                    converted.into_raw()
                } else {
                    else_val.into_raw()
                };
                ctx.add_inst(c32_ir::Inst::Store {
                    ty: result_ty.clone(),
                    value: else_store_val,
                    ptr: c32_ir::Value::Local(result_local),
                });
                ctx.finalize_block(Terminator::Jump {
                    target: after_block_id,
                });

                ctx.start_new_block(after_block_id);
                // emit an explicit Load so the result becomes a "result local" in the backend.
                // without this, pointer-typedternary results only push the stack address of the storage local instead of reading the value from it.
                let loaded = ctx.alloc_local("_ternary_out", result_ty.clone());
                ctx.add_inst(c32_ir::Inst::Load {
                    result: loaded,
                    ty: result_ty.clone(),
                    ptr: c32_ir::Value::Local(result_local),
                });
                Ok(ExprValue::Value(
                    result_ty,
                    c32_ir::Value::Local(loaded),
                ))
            }
        }
        CursorKind::CompoundAssignOperator => {
            let mut children = cursor.children();
            let all_children = children.collect_direct();

            if all_children.len() < 2 {
                return Err(LoweringError::UnsupportedExpr(
                    "compound assignment with insufficient operands".to_string(),
                ));
            }

            let op = cursor.spelling();
            let lhs = lower_expr(&all_children[0], ctx)?;
            let rhs = lower_expr(&all_children[1], ctx)?;
            crate::expr::lower_compound_assignment(&op, lhs, rhs, ctx)
        }
        CursorKind::BinaryOperator => {
            let mut children = cursor.children();
            let all_children = children.collect_direct();

            let op = cursor
                .binary_operator_spelling()
                .or_else(|| {
                    let spelling = cursor.spelling();
                    (!spelling.is_empty()).then_some(spelling)
                })
                .unwrap_or_default();

            if is_comparison_op(&op) {
                if all_children.len() >= 2 {
                    let lhs = lower_expr(&all_children[0], ctx)?;
                    let rhs = lower_expr(&all_children[1], ctx)?;
                    lower_comparison(&op, lhs, rhs, ctx)
                } else {
                    Err(LoweringError::UnsupportedExpr(
                        "comparison with no args".to_string(),
                    ))
                }
            } else if is_logical_op(&op) {
                if all_children.len() >= 2 {
                    let lhs = lower_expr(&all_children[0], ctx)?;
                    let rhs_cursor = &all_children[1];

                    match op.as_str() {
                        "&&" => crate::expr::lower_logical_and(lhs, rhs_cursor, ctx),
                        "||" => crate::expr::lower_logical_or(lhs, rhs_cursor, ctx),
                        _ => Err(LoweringError::UnsupportedOp(format!(
                            "logical operator '{}' not supported",
                            op
                        ))),
                    }
                } else {
                    Err(LoweringError::UnsupportedExpr(
                        "logical operator with no args".to_string(),
                    ))
                }
            } else {
                if all_children.len() >= 2 {
                    let lhs = lower_expr(&all_children[0], ctx)?;
                    let rhs = lower_expr(&all_children[1], ctx)?;
                    if op.is_empty() {
                        return Err(LoweringError::UnsupportedOp(
                            "empty operator spelling in binary expression".to_string(),
                        ));
                    }
                    lower_binop(&op, lhs, rhs, ctx)
                } else {
                    if let Some(operand) = all_children.first() {
                        lower_expr(operand, ctx)
                    } else {
                        Err(LoweringError::UnsupportedExpr(
                            "binary op with no args".to_string(),
                        ))
                    }
                }
            }
        }
        CursorKind::UnaryOperator => {
            let mut children = cursor.children();
            let all_children = children.collect_direct();

            if let Some(operand) = all_children.first() {
                let op_spelling = cursor.spelling();

                // libclang often returns empty spelling for unary operators
                // detect the actual operator from the source text.
                let detected_op = if !op_spelling.is_empty() {
                    op_spelling
                } else {
                    detect_unary_op_from_source(cursor, operand)?
                };

                // handle increment/decrement operators
                if detected_op == "++" || detected_op == "--" {
                    let is_increment = detected_op == "++";
                    // pre vs post: check whether ++ or -- is the first token of the whole expression.
                    // column-based comparison is unreliable when the operand is a member expression (s.val, p->val) because libclang
                    // reports the MemberRefExpr location at the MEMEBR NAME token (e.g. `val`), not at the base (e.g. `s` or `p`),
                    // so the column comparison gave false "prefix" results for all postfix member ops
                    // Token-based rule:
                    //   prefix  ++x  / ++p->f : first token is "++" or "--"
                    //   postfix x++  / p->f++ : first token is the operand (identifier or punct)
                    let is_prefix = cursor
                        .first_token()
                        .map(|t| t == "++" || t == "--")
                        .unwrap_or(false);

                    let operand_val = lower_expr(operand, ctx)?;

                    if is_prefix {
                        return crate::expr::lower_pre_inc_dec(is_increment, operand_val, ctx);
                    } else {
                        return crate::expr::lower_post_inc_dec(is_increment, operand_val, ctx);
                    }
                }

                let operand_val = lower_expr(operand, ctx)?;

                // dispatch based on the detected operator for &, *, and others
                if detected_op == "&" {
                    // Address-of: works on any lvalue, including pointer variables
                    lower_addr_of(operand_val, ctx)
                } else if detected_op == "*" {
                    // Dereference: operand must be a pointer type
                    lower_deref(operand_val, ctx)
                } else {
                    crate::expr::lower_unaryop(&detected_op, operand_val, ctx)
                }
            } else {
                Err(LoweringError::UnsupportedExpr(
                    "unary op with no operand".to_string(),
                ))
            }
        }
        CursorKind::CStyleCastExpr => {
            // explicit C-style cast: (type)expr
            let mut children = cursor.children();
            let all_children = children.collect_direct();
            // find the expression child (skip TypeRef and ParmDecl children).
            // when casting to a function pointer type, libclang emits the parameter declarations of the target function
            // type as direct children of the CStyleCastExpr (before the actual source expression).
            // Skipping ParmDecl ensures we don't mistake those type-signature nodes for the value being cast (an empty-named ParmDecl would lower to integer literal 0).
            let expr_child = all_children
                .iter()
                .find(|c| !matches!(CursorKind::from(c.kind()), CursorKind::TypeRef | CursorKind::ParmDecl))
                .ok_or_else(|| {
                    LoweringError::UnsupportedExpr("C-style cast with no expression".to_string())
                })?;

            let inner = lower_expr(expr_child, ctx)?;
            // get the target type from the cursor's type spelling
            let target_spelling = cursor.type_spelling().ok_or_else(|| {
                LoweringError::UnsupportedExpr("C-style cast missing target type".to_string())
            })?;
            let target_ty = crate::types::clang_type_to_c32_ctx(&target_spelling, &ctx.tu.typedef_map)?;

            crate::expr::lower_cast(inner, &target_ty, ctx)
        }
        CursorKind::ParenExpr => {
            // paranthenzied expression: (expr), unwrap and lower the inner expression
            let mut children = cursor.children();
            let all_children = children.collect_direct();
            if let Some(first) = all_children.first() {
                lower_expr(first, ctx)
            } else {
                Err(LoweringError::UnsupportedExpr(
                    "empty parenthesized expression".to_string(),
                ))
            }
        }
        CursorKind::UnaryExpr => crate::size::lower_sizeof(cursor, ctx),
        CursorKind::CallExpr => lower_call_expr(cursor, ctx),
        CursorKind::StringLiteral => {
            // string literal: "meow" -> emit as global bytes, return pointer
            let spelling = cursor.spelling();
            // clang gives us the literal with quotes: "meow"
            let bytes = parse_string_literal_bytes(&spelling);
            let label = ctx.register_string_literal(bytes);
            crate::expr::lower_string_literal_ref(&label)
        }
        CursorKind::CharacterLiteral => {
            // character literal: 'A' -> integer constant (C promotes char to int)
            if let Some(value) = cursor.evaluate_as_int() {
                crate::expr::lower_integer_literal(value, Some(&Type::I32))
            } else {
                // fallback: try spelling (single ASCII char)
                let s = cursor.spelling();
                if s.len() == 1 {
                    crate::expr::lower_integer_literal(s.as_bytes()[0] as i64, Some(&Type::I32))
                } else {
                    Err(LoweringError::UnsupportedExpr(format!(
                        "character literal not supported: {}",
                        s
                    )))
                }
            }
        }
        CursorKind::ArraySubscriptExpr => {
            let mut children = cursor.children();
            let all_children = children.collect_direct();

            // the direct children are the base and the index in Clang AST order.
            let base_cursor = all_children.first().ok_or_else(|| {
                LoweringError::UnsupportedExpr("array subscript missing base".to_string())
            })?;
            let index_cursor = all_children.get(1).ok_or_else(|| {
                LoweringError::UnsupportedExpr("array subscript missing index".to_string())
            })?;
            crate::expr::lower_array_subscript(base_cursor, index_cursor, ctx)
        }
        _ => Err(LoweringError::UnsupportedExpr(format!(
            "expression kind {} not supported",
            cursor.kind()
        ))),
    }
}
