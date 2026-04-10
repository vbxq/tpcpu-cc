//! struct member reference lowering

use super::{materialize_rvalue, ExprValue};
use crate::context::FunctionContext;
use crate::errors::{LoweringError, LoweringResult};
use c32_ir::{Inst, Value};
use c32_ir_base::Type;

/// lower a member reference expression (struct field access)
///
/// Supports:
/// - `s.field` where s is a struct variable
/// - returns an lvalue (address of field) for both read and write
///
/// though, it does not support:

/// lower a member reference from two cursors (base and field)
pub fn lower_member_ref_from_cursors(
    base_cursor: &c32_frontend_clang::clang::ClangCursor,
    field_cursor: &c32_frontend_clang::clang::ClangCursor,
    ctx: &mut FunctionContext,
) -> LoweringResult<ExprValue> {
    lower_member_ref_from_name(base_cursor, &field_cursor.spelling(), ctx)
}

pub fn lower_member_ref_from_name(
    base_cursor: &c32_frontend_clang::clang::ClangCursor,
    field_name: &str,
    ctx: &mut FunctionContext,
) -> LoweringResult<ExprValue> {
    let base_val = crate::stmt::lower_expr(base_cursor, ctx)?;
    let base_ty = base_val.ty().clone();

    // base can be struct (s.field) or pointer-to-struct (p->field)
    let (struct_name, base_addr) = match &base_ty {
        Type::Struct(name) => (name.clone(), base_val.into_raw()),
        Type::Ptr(inner) => match inner.as_ref() {
            Type::Struct(name) => {
                let base_rval = materialize_rvalue(base_val, ctx)?;
                (name.clone(), base_rval.into_raw())
            }
            _ => {
                return Err(LoweringError::TypeMismatch(
                    "member reference type is not a pointer to a structure or union".to_string(),
                ))
            }
        },
        _ => {
            return Err(LoweringError::TypeMismatch(
                "member reference base type is not a structure or union".to_string(),
            ))
        }
    };

    if field_name.is_empty() {
        return Err(LoweringError::UnsupportedExpr(
            "member reference missing field name".to_string(),
        ));
    }

    let struct_def = ctx.find_struct(&struct_name).ok_or_else(|| {
        LoweringError::NotFound(format!("unknown type name '{}'", struct_name))
    })?;

    // find field index and type, if not found directly, search anonymous union/struct fields for transparent access (field promotion)
    // this also handle Clang's anonymous field references: when field_name contains "(anonymous", it means Clang is accessing the implicit anonymous union/struct field.
    // we resolve it via the anon_type_map to our synthetic __anon_ name
    let effective_field_name = if field_name.contains("(anonymous") {
        // the Clang field name for anonymous members looks like "union S::(anonymous at file:line:col)".
        // the type_spelling stored in anon_type_map is e.g. "union (anonymous at file:line:col)"
        // try to match by extracting the "(anonymous at ...)" portion
        let anon_fragment = field_name.find("(anonymous").map(|pos| &field_name[pos..]);
        let mut resolved = None;
        if let Some(frag) = anon_fragment {
            for (clang_spelling, synth_name) in &ctx.tu.anon_type_map {
                if clang_spelling.contains(frag) {
                    resolved = Some(synth_name.clone());
                    break;
                }
            }
        }
        // fallback: find any __anon_ field in the struct
        if resolved.is_none() {
            resolved = struct_def
                .fields
                .iter()
                .find(|f| f.name.contains("__anon_"))
                .map(|f| f.name.clone());
        }
        resolved
    } else {
        None
    };
    let field_name_to_find = effective_field_name.as_deref().unwrap_or(field_name);

    let direct = struct_def
        .fields
        .iter()
        .enumerate()
        .find(|(_, f)| f.name == field_name_to_find)
        .map(|(i, f)| (i as u32, f.ty.clone()));

    if let Some((field_index, field_ty)) = direct {
        // direct field found
        let field_ptr_local = ctx.alloc_local("_field_ptr", Type::Ptr(Box::new(field_ty.clone())));
        ctx.add_inst(Inst::FieldAddr {
            result: field_ptr_local,
            struct_name: struct_name.clone(),
            base: base_addr,
            field_index,
        });
        return Ok(ExprValue::LValue(field_ty, Value::Local(field_ptr_local)));
    }

    // field not found directly, search anonymous members for transparent access.
    // clone struct_def fields to release the borrow on ctx before mutating it
    let fields_snapshot: Vec<(usize, String, c32_ir_base::Type)> = struct_def
        .fields
        .iter()
        .enumerate()
        .map(|(i, f)| (i, f.name.clone(), f.ty.clone()))
        .collect();

    // search le anonymous members
    for (outer_idx, _outer_name, outer_ty) in &fields_snapshot {
        if let Type::Struct(inner_name) = outer_ty {
            if inner_name.contains("__anon_") {
                // look up inner def and clone the match info before mutating ctx
                let match_info: Option<(u32, String, c32_ir_base::Type)> =
                    ctx.find_struct(inner_name).and_then(|inner_def| {
                        inner_def
                            .fields
                            .iter()
                            .enumerate()
                            .find(|(_, f)| f.name == field_name)
                            .map(|(i, f)| (i as u32, inner_name.clone(), f.ty.clone()))
                    });

                if let Some((inner_idx, inner_sname, inner_ty)) = match_info {
                    // two-level access: first get address of anonymous field...
                    let anon_ptr =
                        ctx.alloc_local("_anon_ptr", Type::Ptr(Box::new(outer_ty.clone())));
                    ctx.add_inst(Inst::FieldAddr {
                        result: anon_ptr,
                        struct_name: struct_name.clone(),
                        base: base_addr,
                        field_index: *outer_idx as u32,
                    });
                    // ... and then get address of inner field
                    let field_ptr =
                        ctx.alloc_local("_field_ptr", Type::Ptr(Box::new(inner_ty.clone())));
                    ctx.add_inst(Inst::FieldAddr {
                        result: field_ptr,
                        struct_name: inner_sname,
                        base: Value::Local(anon_ptr),
                        field_index: inner_idx,
                    });
                    return Ok(ExprValue::LValue(inner_ty, Value::Local(field_ptr)));
                }
            }
        }
    }

    Err(LoweringError::NotFound(format!(
        "no member named '{}' in '{}'",
        field_name, struct_name
    )))
}
