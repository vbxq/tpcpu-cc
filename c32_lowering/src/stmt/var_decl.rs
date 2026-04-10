//! variable declaration lowering

use crate::context::FunctionContext;
use crate::errors::{LoweringError, LoweringResult};
use crate::expr::{materialize_rvalue, ExprValue};
use crate::kinds::CursorKind;
use c32_frontend_clang::clang::ClangCursor;
use c32_ir_base::Type;

use super::lower_expr_dispatch::lower_expr;
use super::string_literal::parse_string_literal_bytes;
use super::init_field::{emit_init_field_value, emit_zero_fill_field};
use super::struct_init::unwrap_designated_init_with_field;

pub(super) fn lower_var_decl(
    child: &ClangCursor,
    ctx: &mut FunctionContext,
) -> LoweringResult<()> {
    // SAFETY: Use collect_direct() and not collect_all() to avoid cross-level matching bugs where recursive descent
    // picks up children from deeper AST levels (for example MemberRefExpr from inside a nested expr).
    let mut name_children = child.children();
    let name_direct = name_children.collect_direct();

    let name = if child.spelling().is_empty() {
        name_direct
            .first()
            .filter(|c| {
                matches!(
                    CursorKind::from(c.kind()),
                    CursorKind::ParmDecl | CursorKind::DeclRefExpr | CursorKind::TypeRef
                )
            })
            .map(|c| c.spelling())
            .filter(|s| !s.is_empty())
            .map(|s| s.to_string())
            .unwrap_or_default()
    } else {
        child.spelling()
    };

    let type_spelling = child
        .type_spelling()
        .or_else(|| {
            name_direct
                .first()
                .filter(|c| {
                    matches!(
                        CursorKind::from(c.kind()),
                        CursorKind::ParmDecl | CursorKind::DeclRefExpr | CursorKind::TypeRef
                    )
                })
                .and_then(|c| c.type_spelling())
        })
        .ok_or_else(|| {
            LoweringError::UnsupportedType(format!(
                "variable '{}' has no type spelling from Clang",
                name
            ))
        })?;

    let ty = crate::types::clang_type_to_c32_ctx(&type_spelling, &ctx.tu.typedef_map).map_err(|_| {
        LoweringError::UnsupportedType(format!(
            "variable '{}' declared with unsupported type '{}'",
            name, type_spelling
        ))
    })?;

    // validate type, reject types that are truly unsupported
    match &ty {
        Type::I32
        | Type::U32
        | Type::I16
        | Type::U16
        | Type::I8
        | Type::U8
        | Type::Ptr(_)
        | Type::Array(_, _)
        | Type::Struct(_)
        | Type::Void
        | Type::F32
        | Type::FnPtr { .. } => {}
    }

    // ~ Static local variables ~
    // `static int x = 42;` inside a function must be promoted to a global so its value persists across calls.
    // the variable is accessed via GlobalRef instead of a local stack slot
    if child.is_static_storage() {
        return lower_static_local_var(child, &name, ty, ctx);
    }

    let local_id = ctx.add_local(ty.clone(), Some(name));

    let mut direct_children = child.children();
    let direct_children = direct_children.collect_direct();

    // InitListExpr: array initializer lists

    // supports: int a[] = {1,2,3}; int a[3] = {1,2,3}; char a[] = {65,66};
    // also supports struct init, designated init, nested struct init.
    if let Some(init_list) = direct_children
        .iter()
        .find(|cursor| matches!(CursorKind::from(cursor.kind()), CursorKind::InitListExpr))
    {
        if let Type::Array(ref elem_ty, count) = ty {
            let mut init_children = init_list.children();
            let elements = init_children.collect_direct();

            if elements.is_empty() {
                return Err(LoweringError::UnsupportedExpr(
                    "empty initializer lists are not supported".to_string(),
                ));
            }

            if elements.len() > (count as usize) {
                return Err(LoweringError::UnsupportedExpr(format!(
                    "initializer list length ({}) exceeds array size ({})",
                    elements.len(),
                    count,
                )));
            }

            // store each explicit element: arr[i] = val
            for (i, elem_cursor) in elements.iter().enumerate() {
                let elem_val = lower_expr(elem_cursor, ctx)?;
                let elem_val = materialize_rvalue(elem_val, ctx)?;

                // cast element to array element type if needed
                let elem_raw = if elem_val.ty() != elem_ty.as_ref() {
                    let converted = crate::expr::lower_cast(elem_val, elem_ty, ctx)?;
                    converted.into_raw()
                } else {
                    elem_val.into_raw()
                };

                // Gep to element address
                let elem_addr = ctx.alloc_local("_init_elem", Type::Ptr(elem_ty.clone()));
                ctx.add_inst(c32_ir::Inst::Gep {
                    result: elem_addr,
                    elem_ty: *elem_ty.clone(),
                    base: c32_ir::Value::Local(local_id),
                    index: c32_ir::Value::Const(c32_ir::Const::Int(i as i64)),
                });

                ctx.add_inst(c32_ir::Inst::Store {
                    ty: *elem_ty.clone(),
                    value: elem_raw,
                    ptr: c32_ir::Value::Local(elem_addr),
                });
            }

            // ero-fill remaining elements for partial initializers
            // C standard: unspecified elements are zero-initialized
            // uses emit_zero_fill_field to correctly handle struct elements (which need per-field zeroing, not a single scalar store).
            for i in elements.len()..(count as usize) {
                let elem_addr = ctx.alloc_local("_init_zfill", Type::Ptr(elem_ty.clone()));
                ctx.add_inst(c32_ir::Inst::Gep {
                    result: elem_addr,
                    elem_ty: *elem_ty.clone(),
                    base: c32_ir::Value::Local(local_id),
                    index: c32_ir::Value::Const(c32_ir::Const::Int(i as i64)),
                });

                emit_zero_fill_field(c32_ir::Value::Local(elem_addr), elem_ty, ctx)?;
            }

            return Ok(());
        }

        // Struct/union init list: struct S s = {v1, v2, ...};
        // Supports: flat init, nested struct init (sub-InitListExpr), designated init (Clang emits MemberRef markers that we filter out),
        // and partial init with C11 zero-fill for unspecified members
        // for unions: zero-fill entire union first, then init only one field.
        if let Type::Struct(ref struct_name) = ty {
            let struct_def = ctx.find_struct(struct_name).ok_or_else(|| {
                LoweringError::NotFound(format!(
                    "struct/union '{}' not found for initializer list",
                    struct_name
                ))
            })?;
            let is_union = struct_def.is_union;
            let union_size = struct_def.size;
            let fields = struct_def.fields.clone();
            let mut init_children = init_list.children();
            let all_elements = init_children.collect_direct();

            // unwrap designated initializer markers, extracting field names.
            let elements_with_fields: Vec<(Option<String>, ClangCursor)> = all_elements
                .iter()
                .map(|c| unwrap_designated_init_with_field(c))
                .collect();

            let has_designators = elements_with_fields.iter().any(|(name, _)| name.is_some());

            if is_union {
                // union: at most 1 initializer
                if elements_with_fields.len() > 1 {
                    return Err(LoweringError::UnsupportedExpr(format!(
                        "too many initializers ({}) for union '{}' (at most 1 allowed)",
                        elements_with_fields.len(),
                        struct_name
                    )));
                }
            } else if elements_with_fields.len() > fields.len() {
                return Err(LoweringError::UnsupportedExpr(format!(
                    "too many initializers ({}) for struct '{}' with {} fields",
                    elements_with_fields.len(),
                    struct_name,
                    fields.len()
                )));
            }

            if is_union {
                // Union init: zero-fill entire union, then init the one field
                // 1: zero-fill entire union (all sizeof(union) bytes)
                for byte_i in 0..union_size {
                    let byte_ptr = ctx.alloc_local("_union_zero", Type::Ptr(Box::new(Type::U8)));
                    ctx.add_inst(c32_ir::Inst::Gep {
                        result: byte_ptr,
                        elem_ty: Type::U8,
                        base: c32_ir::Value::Local(local_id),
                        index: c32_ir::Value::Const(c32_ir::Const::Int(byte_i as i64)),
                    });
                    ctx.add_inst(c32_ir::Inst::Store {
                        ty: Type::U8,
                        value: c32_ir::Value::Const(c32_ir::Const::Int(0)),
                        ptr: c32_ir::Value::Local(byte_ptr),
                    });
                }

                // 2: init the designated field (if any)
                if let Some((field_name_opt, elem_cursor)) = elements_with_fields.first() {
                    let field_idx = if let Some(field_name) = field_name_opt {
                        fields.iter().position(|f| f.name == *field_name)
                            .ok_or_else(|| {
                                LoweringError::UnsupportedExpr(format!(
                                    "designated initializer '.{}' does not match any field in union '{}'",
                                    field_name, struct_name
                                ))
                            })?
                    } else {
                        // Positional: first field
                        0
                    };
                    let field = &fields[field_idx];
                    let field_addr =
                        ctx.alloc_local("_init_field", Type::Ptr(Box::new(field.ty.clone())));
                    ctx.add_inst(c32_ir::Inst::FieldAddr {
                        result: field_addr,
                        struct_name: struct_name.clone(),
                        base: c32_ir::Value::Local(local_id),
                        field_index: field_idx as u32,
                    });

                    emit_init_field_value(
                        c32_ir::Value::Local(field_addr),
                        field,
                        elem_cursor,
                        struct_name,
                        ctx,
                    )?;
                }

                return Ok(());
            }

            // Struct init (non-union)
            // build a mapping from field index to value cursor.
            let mut field_inits: Vec<Option<ClangCursor>> = vec![None; fields.len()];
            if has_designators {
                for (field_name_opt, elem_cursor) in &elements_with_fields {
                    if let Some(field_name) = field_name_opt {
                        let field_idx = fields.iter().position(|f| f.name == *field_name)
                            .ok_or_else(|| {
                                LoweringError::UnsupportedExpr(format!(
                                    "designated initializer '.{}' does not match any field in struct '{}'",
                                    field_name, struct_name
                                ))
                            })?;
                        if field_inits[field_idx].is_some() {
                            return Err(LoweringError::UnsupportedExpr(format!(
                                "duplicate initializer for field '.{}' in struct '{}'",
                                field_name, struct_name
                            )));
                        }
                        field_inits[field_idx] = Some(elem_cursor.clone());
                    } else {
                        return Err(LoweringError::UnsupportedExpr(format!(
                            "mixed positional and designated initializers in struct '{}' are not supported",
                            struct_name
                        )));
                    }
                }
            } else {
                // Positional: map element i to field i
                for (i, (_, elem_cursor)) in elements_with_fields.iter().enumerate() {
                    field_inits[i] = Some(elem_cursor.clone());
                }
            }

            for (i, maybe_init) in field_inits.iter().enumerate() {
                let field = &fields[i];
                let elem_cursor = match maybe_init {
                    Some(cursor) => cursor,
                    None => {
                        // no initializer for this field: zero-fill
                        let field_addr = ctx
                            .alloc_local("_init_field_zero", Type::Ptr(Box::new(field.ty.clone())));
                        ctx.add_inst(c32_ir::Inst::FieldAddr {
                            result: field_addr,
                            struct_name: struct_name.clone(),
                            base: c32_ir::Value::Local(local_id),
                            field_index: i as u32,
                        });
                        emit_zero_fill_field(c32_ir::Value::Local(field_addr), &field.ty, ctx)?;
                        continue;
                    }
                };

                let field_addr =
                    ctx.alloc_local("_init_field", Type::Ptr(Box::new(field.ty.clone())));
                ctx.add_inst(c32_ir::Inst::FieldAddr {
                    result: field_addr,
                    struct_name: struct_name.clone(),
                    base: c32_ir::Value::Local(local_id),
                    field_index: i as u32,
                });

                emit_init_field_value(
                    c32_ir::Value::Local(field_addr),
                    field,
                    elem_cursor,
                    struct_name,
                    ctx,
                )?;
            }

            return Ok(());
        }

        return Err(LoweringError::UnsupportedExpr(
            "initializer lists are only supported for array and struct types".to_string(),
        ));
    }

    // char s[] = "abc": string literal -> char array
    // clang emits VarDecl(char[4]) with a StringLiteral child (no InitListExpr wrapper).
    // we copy the string bytes element-by-element into the local array.
    // `char s[2] = "AB"` is valid in C11 (truncation without NUL).
    if let Type::Array(ref elem_ty, count) = ty {
        if matches!(elem_ty.as_ref(), Type::I8 | Type::U8) {
            if let Some(str_cursor) = direct_children
                .iter()
                .find(|c| matches!(CursorKind::from(c.kind()), CursorKind::StringLiteral))
            {
                let spelling = str_cursor.spelling();
                let bytes = parse_string_literal_bytes(&spelling);

                // C semantics for string-initialized char arrays:
                // char s[] = "abc" -> count=4, bytes.len()=4 (exact match)
                // char s[2] = "AB" -> count=2, bytes.len()=3 (C truncation: store first 2)
                // char s[10] = "ab" -> count=10, bytes.len()=3 (store string, zero-fill rest)
                let n = count as usize;
                let copy_len = if n < bytes.len() { n } else { bytes.len() };

                for (i, &byte) in bytes[..copy_len].iter().enumerate() {
                    let elem_addr = ctx.alloc_local("_init_char", Type::Ptr(elem_ty.clone()));
                    ctx.add_inst(c32_ir::Inst::Gep {
                        result: elem_addr,
                        elem_ty: *elem_ty.clone(),
                        base: c32_ir::Value::Local(local_id),
                        index: c32_ir::Value::Const(c32_ir::Const::Int(i as i64)),
                    });
                    ctx.add_inst(c32_ir::Inst::Store {
                        ty: *elem_ty.clone(),
                        value: c32_ir::Value::Const(c32_ir::Const::Int(byte as i64)),
                        ptr: c32_ir::Value::Local(elem_addr),
                    });
                }

                // zero-fill remaining bytes (C standard: unspecified = 0)
                for i in copy_len..n {
                    let elem_addr = ctx.alloc_local("_init_zfill", Type::Ptr(elem_ty.clone()));
                    ctx.add_inst(c32_ir::Inst::Gep {
                        result: elem_addr,
                        elem_ty: *elem_ty.clone(),
                        base: c32_ir::Value::Local(local_id),
                        index: c32_ir::Value::Const(c32_ir::Const::Int(i as i64)),
                    });
                    ctx.add_inst(c32_ir::Inst::Store {
                        ty: *elem_ty.clone(),
                        value: c32_ir::Value::Const(c32_ir::Const::Int(0)),
                        ptr: c32_ir::Value::Local(elem_addr),
                    });
                }

                return Ok(());
            }
        }
    }

    let mut init_cursor = None;

    // 1: Check direct children for expression-level init cursors.
    // This catches most cases: `int x = a + b;`, `int x = arr[i];`, `int x = *p;`, `int x = foo();`, etc
    // ParenExpr is included so that `int *q = (p += 2)` initializers work
    // Clang wraps the CompoundAssignOperator in a ParenExpr that lower_expr already handles by unwrapping.
    for cursor in direct_children.iter() {
        if matches!(
            CursorKind::from(cursor.kind()),
            CursorKind::BinaryOperator
                | CursorKind::CompoundAssignOperator
                | CursorKind::ConditionalOperator
                | CursorKind::UnaryOperator
                | CursorKind::CallExpr
                | CursorKind::ArraySubscriptExpr
                | CursorKind::MemberRefExpr
                | CursorKind::ParenExpr
        ) {
            init_cursor = Some(cursor);
            break;
        }
    }

    // 2: Fallback for libclang flattened ASTs.
    // libclang sometimes flattens the AST for VarDecl initializers.
    // for example, `int v = arr[foo()]` may report CallExpr as direct child,hiding the wrapping ArraySubscriptExpr.
    // if no expression was found in direct children, scan direct children only for ArraySubscriptExpr/MemberRefExpr.
    if init_cursor.is_none() {
        let mut found_member_ref: Option<&ClangCursor> = None;
        let mut found_array_sub: Option<&ClangCursor> = None;
        for cursor in direct_children.iter() {
            let kind = CursorKind::from(cursor.kind());
            if found_member_ref.is_none() && matches!(kind, CursorKind::MemberRefExpr) {
                found_member_ref = Some(cursor);
            }
            if found_array_sub.is_none() && matches!(kind, CursorKind::ArraySubscriptExpr) {
                found_array_sub = Some(cursor);
                break;
            }
        }
        if let (Some(mr), Some(_)) = (found_member_ref, found_array_sub) {
            init_cursor = Some(mr);
        } else if let Some(arr) = found_array_sub {
            init_cursor = Some(arr);
        }
    }

    if init_cursor.is_none() {
        // for function pointer variables, Clang emits ParmDecl children for the
        // type signature parameter,  these are not initializers and must be skipped.
        let skip_parm_decl = matches!(ty, Type::FnPtr { .. });
        for cursor in direct_children.iter() {
            let kind = CursorKind::from(cursor.kind());
            if skip_parm_decl && matches!(kind, CursorKind::ParmDecl) {
                continue;
            }
            if matches!(
                kind,
                CursorKind::ParmDecl
                    | CursorKind::DeclRefExpr
                    | CursorKind::IntegerLiteral
                    | CursorKind::FloatingLiteral
                    | CursorKind::StringLiteral
                    | CursorKind::CharacterLiteral
                    | CursorKind::ImplicitCastExpr
                    | CursorKind::UnexposedExpr
                    | CursorKind::CStyleCastExpr
                    | CursorKind::DeclStmt
            ) {
                init_cursor = Some(cursor);
                break;
            }
        }
    }

    if let Some(init_cursor) = init_cursor {
        let init_val = lower_expr(init_cursor, ctx)?;

        if matches!(&ty, Type::Struct(_)) {
            // struct init: route through lower_assignment which emits MemCopy
            let lhs = ExprValue::LValue(ty, c32_ir::Value::Local(local_id));
            crate::expr::lower_assignment(lhs, init_val, ctx)?;
        } else {
            // Scalar/pointer init (original path)
            let init_val = crate::expr::decay_if_array(init_val, ctx)?;
            let init_val = materialize_rvalue(init_val, ctx)?;
            let init_ty = init_val.ty().clone();
            // convert initializer value to variable type if needed (C init semantics).
            // skip conversion for aggregate types (Array, Struct),  these are not scalar-assignable
            let needs_cast =
                init_ty != ty && !matches!(ty, Type::Void | Type::Array(_, _) | Type::Struct(_));
            let store_val = if needs_cast {
                let converted = crate::expr::lower_cast(init_val, &ty, ctx)?;
                converted.into_raw()
            } else {
                init_val.into_raw()
            };
            ctx.add_inst(c32_ir::Inst::Store {
                ty: ty.clone(),
                value: store_val,
                ptr: c32_ir::Value::Local(local_id),
            });
        }
    }

    Ok(())
}

/// lower a static local variable by promoting it to a global
///
/// `static int x = 42;` inside a function becomes a global with mangled name
/// `__static_{func}_{var}`. References to the variable use GlobalRef
fn lower_static_local_var(
    child: &ClangCursor,
    name: &str,
    ty: Type,
    ctx: &mut FunctionContext,
) -> LoweringResult<()> {
    let func_name = ctx.function_name();
    let mangled = format!("__static_{}_{}", func_name, name);

    // evalute the initializer (if any) as a compile-time constant.
    let mut direct_children = child.children();
    let direct_children = direct_children.collect_direct();

    let init = if direct_children.is_empty() {
        // No initializer: zero-init
        c32_ir::GlobalInit::Zero
    } else {
        let init_cursor = direct_children.last().unwrap();
        let init_kind = CursorKind::from(init_cursor.kind());

        if matches!(&ty, Type::Array(_, _)) && init_kind == CursorKind::InitListExpr {
            // arrays with InitListExpr: lower each element as a constant.
            let mut list_children = init_cursor.children();
            let list_direct = list_children.collect_direct();

            // check if this is an array of references (plain pointers or function pointers).
            // those elements can use symbol and string literal initializers instead of plain integer constants.
            let is_ptr_array = matches!(
                &ty,
                Type::Array(inner, _)
                    if matches!(inner.as_ref(), Type::Ptr(_) | Type::FnPtr { .. })
            );

            let mut elems: Vec<c32_ir::Const> = Vec::with_capacity(list_direct.len());
            for lc in &list_direct {
                if is_ptr_array {
                    // for pointer arrays, handle string literals and NULL
                    let val = lower_static_array_ptr_element(lc, ctx)?;
                    elems.push(val);
                } else {
                    let val = crate::size::eval_const_int(lc, ctx)?;
                    elems.push(c32_ir::Const::Int(val));
                }
            }
            // if all zeros, use Zero init for compactness
            if let Type::Array(_, n) = &ty {
                if elems.iter().all(|e| matches!(e, c32_ir::Const::Int(0)))
                    && elems.len() == *n as usize
                {
                    c32_ir::GlobalInit::Zero
                } else {
                    c32_ir::GlobalInit::Array(elems)
                }
            } else {
                c32_ir::GlobalInit::Array(elems)
            }
        } else if matches!(&ty, Type::Struct(_)) && init_kind == CursorKind::InitListExpr {
            // struct with InitListExpr: lower each field as a constant
            let mut list_children = init_cursor.children();
            let list_direct = list_children.collect_direct();
            let mut fields: Vec<c32_ir::Const> = Vec::with_capacity(list_direct.len());
            for lc in &list_direct {
                let lc_kind = CursorKind::from(lc.kind());
                if lc_kind == CursorKind::InitListExpr {
                    // Nested InitListExpr (e.g., union/struct fields), zero for now
                    fields.push(c32_ir::Const::Int(0));
                } else {
                    let val = crate::size::eval_const_int(lc, ctx)?;
                    fields.push(c32_ir::Const::Int(val));
                }
            }
            if fields.iter().all(|e| matches!(e, c32_ir::Const::Int(0))) {
                c32_ir::GlobalInit::Zero
            } else {
                c32_ir::GlobalInit::Struct(fields)
            }
        } else if init_kind == CursorKind::StringLiteral {
            // string literal initializer: "static const char s[] = "hello""
            let spelling = init_cursor.spelling();
            let bytes = crate::stmt::parse_string_literal_bytes(&spelling);
            c32_ir::GlobalInit::Const(c32_ir::Const::Bytes(bytes))
        } else {
            // scalar: evaluate as a target-aware compile-time constant
            let val = crate::size::eval_const_int(init_cursor, ctx)?;
            c32_ir::GlobalInit::Const(c32_ir::Const::Int(val))
        }
    };

    let gid = c32_ir_base::GlobalId(0); // placeholder, will be reassigned when flushed
    let global = c32_ir::Global {
        id: gid,
        name: mangled,
        ty: ty.clone(),
        init,
        is_const: false,
    };

    ctx.register_static_local(name, ty, global);
    Ok(())
}

/// lower a pointer array element in a static local initializer.
/// handles string literals (-> GlobalRef to string constant), NULL/0 (-> Int(0)), and enum/integer constants.
fn lower_static_array_ptr_element(
    cursor: &ClangCursor,
    ctx: &mut FunctionContext,
) -> LoweringResult<c32_ir::Const> {
    let kind = CursorKind::from(cursor.kind());
    match kind {
        CursorKind::StringLiteral => {
            let spelling = cursor.spelling();
            let bytes = parse_string_literal_bytes(&spelling);
            let label = ctx.register_string_literal(bytes);
            Ok(c32_ir::Const::GlobalRef(label))
        }
        CursorKind::ImplicitCastExpr | CursorKind::UnexposedExpr | CursorKind::CStyleCastExpr | CursorKind::ParenExpr => {
            // Unwrap cast/paren wrappers and recurse
            let mut children = cursor.children();
            let direct = children.collect_direct();
            if let Some(first) = direct.first() {
                lower_static_array_ptr_element(first, ctx)
            } else {
                // empty wrapper: treat as NULL
                Ok(c32_ir::Const::Int(0))
            }
        }
        CursorKind::IntegerLiteral => {
            // NULL represented as integer 0
            let val = cursor.evaluate_as_int().unwrap_or(0);
            Ok(c32_ir::Const::Int(val))
        }
        CursorKind::DeclRefExpr => {
            let name = cursor.spelling();
            // try enum constant
            if let Some(val) = ctx.tu.get_enum_constant(&name) {
                return Ok(c32_ir::Const::Int(val));
            }
            // try function reference
            if ctx.tu.get_func_as_fnptr_type(&name).is_some() {
                return Ok(c32_ir::Const::GlobalRef(name));
            }
            Err(LoweringError::UnsupportedExpr(format!(
                "static pointer array element refers to unknown constant: {}",
                name
            )))
        }
        _ => {
            // Fallback to integer evaluation
            let val = crate::size::eval_const_int(cursor, ctx)?;
            Ok(c32_ir::Const::Int(val))
        }
    }
}
