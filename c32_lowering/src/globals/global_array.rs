//! global array declaration lowering

use super::{is_extern_decl, lower_global_const, lower_simple_integer_initializer};
use crate::context::LoweringContext;
use crate::errors::{LoweringError, LoweringResult};
use crate::kinds::CursorKind;
use c32_frontend_clang::clang::ClangCursor;
use c32_ir::{Const, Global, GlobalId, GlobalInit, Type};

/// lower a global array declaration (zero-init or with an InitListExpr)
pub(crate) fn lower_global_array(
    cursor: &ClangCursor,
    ctx: &mut LoweringContext,
    name: String,
    ty: Type,
) -> LoweringResult<Option<Global>> {
    let (elem_ty, n) = match &ty {
        Type::Array(elem, n) => (elem.as_ref().clone(), *n),
        _ => unreachable!("lower_global_array called on non-array type"),
    };

    // static (file-scope internal linkage) arrays are treated the same as external in single-TU mode
    if is_extern_decl(cursor) { // extern array declarations, register without emitting storage.
        ctx.register_global_extern(name, ty)?;
        return Ok(None);
    }
    // look for an InitListExpr child.
    let mut children = cursor.children();
    let all_children = children.collect_direct();

    let init_list = all_children
        .iter()
        .find(|c| CursorKind::from(c.kind()) == CursorKind::InitListExpr);

    let init = if let Some(list) = init_list {
        let mut list_children = list.children();
        let list_direct = list_children.collect_direct();

        if let Type::Struct(ref struct_name) = elem_ty {
            // struct array with nested InitListExpr
            let num_fields = ctx
                .find_struct(struct_name)
                .ok_or_else(|| {
                    LoweringError::UnsupportedType(format!(
                        "struct '{}' not found for array global '{}'",
                        struct_name, name
                    ))
                })?
                .fields
                .len();

            let mut struct_elems: Vec<Vec<Const>> = Vec::with_capacity(list_direct.len());
            for child in &list_direct {
                let kind = CursorKind::from(child.kind());
                if kind != CursorKind::InitListExpr {
                    return Err(LoweringError::UnsupportedExpr(format!(
                        "expected InitListExpr for struct array element in '{}', got {:?}",
                        name, kind
                    )));
                }
                let mut inner_children = child.children();
                let inner_direct = inner_children.collect_direct();
                if inner_direct.len() > num_fields {
                    return Err(LoweringError::UnsupportedExpr(format!(
                        "struct array '{}' element has {} initialisers but struct has {} fields",
                        name,
                        inner_direct.len(),
                        num_fields
                    )));
                }
                let mut fields: Vec<Const> = Vec::with_capacity(inner_direct.len());
                for field_child in &inner_direct {
                    let value = lower_global_const(field_child, ctx)?;
                    fields.push(value);
                }
                struct_elems.push(fields);
            }
            if struct_elems.len() > n as usize {
                return Err(LoweringError::UnsupportedExpr(format!(
                    "struct array '{}' has {} elements but declared size is {}",
                    name,
                    struct_elems.len(),
                    n
                )));
            }
            GlobalInit::StructArray(struct_elems)
        } else if matches!(elem_ty, Type::Ptr(_) | Type::FnPtr { .. }) {
            // pointer array with InitListExpr (for example const char *names[] = {"a","b"}).
            let mut elems: Vec<Const> = Vec::with_capacity(list_direct.len());
            for child in &list_direct {
                let value = lower_global_const(child, ctx)?;
                elems.push(value);
            }
            if elems.len() > n as usize {
                return Err(LoweringError::UnsupportedExpr(format!(
                    "global pointer array '{}' has {} initialisers but declared size is {}",
                    name,
                    elems.len(),
                    n
                )));
            }
            GlobalInit::Array(elems)
        } else {
            // scalar array with flat InitListExpr
            let mut elems: Vec<Const> = Vec::with_capacity(list_direct.len());
            for child in &list_direct {
                let value = lower_simple_integer_initializer(child, ctx)?;
                elems.push(Const::Int(value));
            }
            if elems.len() > n as usize {
                return Err(LoweringError::UnsupportedExpr(format!(
                    "global array '{}' has {} initialisers but declared size is {}",
                    name,
                    elems.len(),
                    n
                )));
            }
            // if all elements are zero, collapse to Zero for compactness
            if elems.iter().all(|e| matches!(e, Const::Int(0))) && elems.len() == n as usize {
                GlobalInit::Zero
            } else {
                GlobalInit::Array(elems)
            }
        }
    } else {
        GlobalInit::Zero
    };

    let id = GlobalId(ctx.next_global_id());
    ctx.register_global_definition(name.clone(), ty.clone(), id)?;

    Ok(Some(Global {
        id,
        name,
        ty,
        init,
        is_const: false,
    }))
}
