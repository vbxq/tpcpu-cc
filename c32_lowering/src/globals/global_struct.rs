//! global struct declaration lowering

use super::{is_extern_decl, lower_global_const};
use crate::context::LoweringContext;
use crate::errors::{LoweringError, LoweringResult};
use crate::kinds::CursorKind;
use c32_frontend_clang::clang::ClangCursor;
use c32_ir::{Const, Global, GlobalId, GlobalInit, Type};

/// lower a single global struct declaration (zero-init or with an InitListExpr)
pub(crate) fn lower_global_struct(
    cursor: &ClangCursor,
    ctx: &mut LoweringContext,
    name: String,
    ty: Type,
) -> LoweringResult<Option<Global>> {
    let struct_name = match &ty {
        Type::Struct(n) => n.clone(),
        _ => unreachable!("lower_global_struct called on non-struct type"),
    };

    if is_extern_decl(cursor) {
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
        let num_fields = ctx
            .find_struct(&struct_name)
            .ok_or_else(|| {
                LoweringError::UnsupportedType(format!(
                    "struct '{}' not found for global '{}'",
                    struct_name, name
                ))
            })?
            .fields
            .len();

        let mut list_children = list.children();
        let list_direct = list_children.collect_direct();

        if list_direct.len() > num_fields {
            return Err(LoweringError::UnsupportedExpr(format!(
                "global struct '{}' has {} initialisers but struct '{}' has {} fields",
                name,
                list_direct.len(),
                struct_name,
                num_fields
            )));
        }

        let mut fields: Vec<Const> = Vec::with_capacity(list_direct.len());
        for child in &list_direct {
            let value = lower_global_const(child, ctx)?;
            fields.push(value);
        }

        // collapse to zero if all provided fields are zero and all fields covered.
        if fields.iter().all(|f| matches!(f, Const::Int(0))) && fields.len() == num_fields {
            GlobalInit::Zero
        } else {
            GlobalInit::Struct(fields)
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
