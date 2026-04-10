//! struct initialization helpers for initializer lists

use crate::context::FunctionContext;
use crate::errors::{LoweringError, LoweringResult};
use crate::kinds::CursorKind;
use c32_frontend_clang::clang::ClangCursor;

use super::init_field::{emit_init_field_value, emit_zero_fill_field};

/// check whether a raw cursor kind is a designated-initializer MemberRef marker
/// clang uses CXCursor_MemberRef (kind 47) for designated init field markers in InitListExpr children.
/// that's distinct from CXCursor_MemberRefExpr (kind 102) which is used for struct field access expressions like s.field
const DESIGNATED_INIT_MEMBER_REF: i32 = 47; // CXCursor_MemberRef

pub(super) fn is_designated_init_marker(raw_kind: i32) -> bool {
    raw_kind == DESIGNATED_INIT_MEMBER_REF
}
/// unwrap a designated initializer element, extracting the field name if present
/// Clang wraps `{.x = val}` elements as an UnexposedExpr containing a MemberRef (the designator with field name) + the actual value expression.
/// returns `(Some(field_name), value_cursor)` for designated init, or `(None, cursor)` for positional init
pub(super) fn unwrap_designated_init_with_field(
    cursor: &ClangCursor,
) -> (Option<String>, ClangCursor) {
    let kind = CursorKind::from(cursor.kind());
    if matches!(kind, CursorKind::UnexposedExpr) {
        let mut children = cursor.children();
        let all = children.collect_direct();
        // pattern: [MemberRef(designator), ValueExpr]
        if all.len() == 2 && is_designated_init_marker(all[0].kind()) {
            let field_name = all[0].spelling();
            if !field_name.is_empty() {
                return (Some(field_name), all[1].clone());
            }
            return (None, all[1].clone());
        }
        // pattern: [MemberRef, MemberRef, ..., ValueExpr] (nested designators)
        if all.len() >= 2 {
            if let Some(last) = all.last() {
                if all
                    .iter()
                    .take(all.len() - 1)
                    .all(|c| is_designated_init_marker(c.kind()))
                {
                    // Use the first designator's field name for the top-level field
                    let field_name = all[0].spelling();
                    if !field_name.is_empty() {
                        return (Some(field_name), last.clone());
                    }
                    return (None, last.clone());
                }
            }
        }
    }
    (None, cursor.clone())
}

/// unwrap a designated initializer marker from a cursor (legacy compat)
/// Returns just the value expression, discarding the field name.
pub(super) fn unwrap_designated_init(cursor: &ClangCursor) -> ClangCursor {
    unwrap_designated_init_with_field(cursor).1
}

/// initialize a struct at a given address from a sub-InitListExpr
/// used for nested struct fields in init lists
pub(super) fn emit_struct_init_at_addr(
    base_addr: c32_ir::Value,
    struct_ty: &c32_ir_base::Type,
    init_list_cursor: &ClangCursor,
    ctx: &mut FunctionContext,
) -> LoweringResult<()> {
    let struct_name = match struct_ty {
        c32_ir_base::Type::Struct(n) => n.clone(),
        _ => {
            return Err(LoweringError::UnsupportedExpr(
                "emit_struct_init_at_addr requires struct type".to_string(),
            ))
        }
    };
    let struct_def = ctx
        .find_struct(&struct_name)
        .ok_or_else(|| LoweringError::NotFound(format!("struct '{}' not found", struct_name)))?;
    let is_union = struct_def.is_union;
    let union_size = struct_def.size;
    let fields = struct_def.fields.clone();

    let mut init_children = init_list_cursor.children();
    let all_elements = init_children.collect_direct();

    // extract designators (same logic as top-level struct init)
    let elements_with_fields: Vec<(Option<String>, ClangCursor)> = all_elements
        .iter()
        .map(|c| unwrap_designated_init_with_field(c))
        .collect();

    let has_designators = elements_with_fields.iter().any(|(name, _)| name.is_some());

    // union nested init 
    if is_union {
        // zero-fill entire union first
        for byte_i in 0..union_size {
            let byte_ptr = ctx.alloc_local(
                "_union_zero",
                c32_ir_base::Type::Ptr(Box::new(c32_ir_base::Type::U8)),
            );
            ctx.add_inst(c32_ir::Inst::Gep {
                result: byte_ptr,
                elem_ty: c32_ir_base::Type::U8,
                base: base_addr.clone(),
                index: c32_ir::Value::Const(c32_ir::Const::Int(byte_i as i64)),
            });
            ctx.add_inst(c32_ir::Inst::Store {
                ty: c32_ir_base::Type::U8,
                value: c32_ir::Value::Const(c32_ir::Const::Int(0)),
                ptr: c32_ir::Value::Local(byte_ptr),
            });
        }
        // init the one field
        if let Some((field_name_opt, elem_cursor)) = elements_with_fields.first() {
            let field_idx = if let Some(field_name) = field_name_opt {
                fields
                    .iter()
                    .position(|f| f.name == *field_name)
                    .ok_or_else(|| {
                        LoweringError::UnsupportedExpr(format!(
                            "designated initializer '.{}' does not match any field in union '{}'",
                            field_name, struct_name
                        ))
                    })?
            } else {
                0
            };
            let field = &fields[field_idx];
            let field_addr = ctx.alloc_local(
                "_nested_field",
                c32_ir_base::Type::Ptr(Box::new(field.ty.clone())),
            );
            ctx.add_inst(c32_ir::Inst::FieldAddr {
                result: field_addr,
                struct_name: struct_name.clone(),
                base: base_addr.clone(),
                field_index: field_idx as u32,
            });
            emit_init_field_value(
                c32_ir::Value::Local(field_addr),
                field,
                elem_cursor,
                &struct_name,
                ctx,
            )?;
        }
        return Ok(());
    }

    // struct nested init

    // build field -> init cursor mapping (by name or position)
    let mut field_inits: Vec<Option<ClangCursor>> = vec![None; fields.len()];
    if has_designators {
        for (field_name_opt, elem_cursor) in &elements_with_fields {
            if let Some(field_name) = field_name_opt {
                let field_idx = fields.iter().position(|f| f.name == *field_name)
                    .ok_or_else(|| {
                        LoweringError::UnsupportedExpr(format!(
                            "nested designated initializer '.{}' does not match any field in struct '{}'",
                            field_name, struct_name
                        ))
                    })?;
                field_inits[field_idx] = Some(elem_cursor.clone());
            } else {
                return Err(LoweringError::UnsupportedExpr(format!(
                    "mixed positional and designated initializers in nested struct '{}' are not supported",
                    struct_name
                )));
            }
        }
    } else {
        for (i, (_, elem_cursor)) in elements_with_fields.iter().enumerate() {
            if i < fields.len() {
                field_inits[i] = Some(elem_cursor.clone());
            }
        }
    }

    for (i, maybe_init) in field_inits.iter().enumerate() {
        let field = &fields[i];
        let field_addr = ctx.alloc_local(
            "_nested_field",
            c32_ir_base::Type::Ptr(Box::new(field.ty.clone())),
        );
        ctx.add_inst(c32_ir::Inst::FieldAddr {
            result: field_addr,
            struct_name: struct_name.clone(),
            base: base_addr.clone(),
            field_index: i as u32,
        });

        let elem_cursor = match maybe_init {
            Some(cursor) => cursor,
            None => {
                // zero-fill uninitialized field
                emit_zero_fill_field(c32_ir::Value::Local(field_addr), &field.ty, ctx)?;
                continue;
            }
        };

        emit_init_field_value(
            c32_ir::Value::Local(field_addr),
            field,
            elem_cursor,
            &struct_name,
            ctx,
        )?;
    }
    Ok(())
}
