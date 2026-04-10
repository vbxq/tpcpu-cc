//! global lowering helpers.

mod global_array;
mod global_struct;

use crate::context::LoweringContext;
use crate::errors::{LoweringError, LoweringResult};
use crate::kinds::CursorKind;
use c32_frontend_clang::clang::ClangCursor;
use c32_ir::{Const, Global, GlobalId, GlobalInit, Type};

/// returns true if `ty` is an element type acceptable in a global array
/// accepts scalars, pointers, and structs (for zero-init struct arrays)
fn is_array_element_type(ty: &Type) -> bool {
    matches!(
        ty,
        Type::I32
            | Type::U32
            | Type::I8
            | Type::U8
            | Type::I16
            | Type::U16
            | Type::F32
            | Type::Ptr(_)
            | Type::FnPtr { .. }
            | Type::Struct(_)
            | Type::Array(_, _)
    )
}

/// lower a global initializer element to a Const value, handle integer constants, enum constants, function references, and string literals (for pointer fields in global structs/arrays)
pub(crate) fn lower_global_const(
    cursor: &ClangCursor,
    ctx: &mut LoweringContext,
) -> LoweringResult<Const> {
    match CursorKind::from(cursor.kind()) {
        CursorKind::DeclRefExpr => {
            let name = cursor.spelling();
            if let Some(val) = ctx.get_enum_constant(&name) { // try enum constant first
                return Ok(Const::Int(val));
            }
            // try function reference (for function pointer fields in global structs), check both defined functions (via return type map) and extern declarations.
            if ctx.is_known_function(&name) {
                return Ok(Const::GlobalRef(name));
            }
            // try global variable reference (for global arrays referencing other globals,
            // like const char *names[] = { other_global_string, ... }).
            if ctx.get_global(&name).is_some() {
                return Ok(Const::GlobalRef(name));
            }
            Err(LoweringError::UnsupportedExpr(format!(
                "global initializer refers to unknown constant or function: {}",
                name
            )))
        }
        CursorKind::StringLiteral => {
            // string literal in a global initializer: create a global bytes constant and return a reference to it.
            let spelling = cursor.spelling();
            let bytes = crate::stmt::parse_string_literal_bytes(&spelling);
            let label = ctx.register_global_string_literal(bytes);
            Ok(Const::GlobalRef(label))
        }
        CursorKind::ImplicitCastExpr
        | CursorKind::UnexposedExpr
        | CursorKind::CStyleCastExpr
        | CursorKind::ParenExpr => {
            let mut children = cursor.children();
            let all_children = children.collect_direct();
            let first = all_children.first().ok_or_else(|| {
                LoweringError::UnsupportedExpr(
                    "global initializer cast wrapper is empty".to_string(),
                )
            })?;
            lower_global_const(first, ctx)
        }
        _ => {
            // fall through to integer initializer for all other kinds
            let val = lower_simple_integer_initializer(cursor, ctx)?;
            Ok(Const::Int(val))
        }
    }
}

pub(crate) fn lower_simple_integer_initializer(
    cursor: &ClangCursor,
    ctx: &LoweringContext,
) -> LoweringResult<i64> {
    crate::size::eval_const_int(cursor, ctx)
}

fn find_initializer_child(cursor: &ClangCursor) -> LoweringResult<Option<ClangCursor>> {
    let mut children = cursor.children();
    let all_children = children.collect_direct();

    let mut initializer = None;

    for child in all_children {
        match CursorKind::from(child.kind()) {
            CursorKind::TypeRef => {}
            CursorKind::IntegerLiteral
            | CursorKind::FloatingLiteral
            | CursorKind::StringLiteral
            | CursorKind::ImplicitCastExpr
            | CursorKind::UnaryOperator
            | CursorKind::UnexposedExpr
            | CursorKind::DeclRefExpr
            | CursorKind::BinaryOperator
            | CursorKind::ParenExpr
            | CursorKind::ConditionalOperator
            | CursorKind::UnaryExpr
            | CursorKind::CStyleCastExpr
            | CursorKind::InitListExpr => {
                if initializer.is_none() {
                    initializer = Some(child);
                } else {
                    return Err(LoweringError::UnsupportedExpr(
                        "global initializer has multiple value candidates".to_string(),
                    ));
                }
            }
            other => {
                return Err(LoweringError::UnsupportedExpr(format!(
                    "global initializer kind {} is not supported",
                    match other {
                        CursorKind::Unknown(kind) => kind.to_string(),
                        _ => child.kind().to_string(),
                    }
                )));
            }
        }
    }

    Ok(initializer)
}

/// check if a cursor represents an extern declaration.
/// uses libclang's `clang_Cursor_getStorageClass` API instead of reading the source file to check for the `extern` keyword (yes)
pub(crate) fn is_extern_decl(cursor: &ClangCursor) -> bool {
    cursor.is_extern_storage()
}

pub fn lower_top_level_global(
    cursor: &ClangCursor,
    ctx: &mut LoweringContext,
) -> LoweringResult<Option<Global>> {
    let name = cursor.spelling();
    if name.is_empty() {
        return Err(LoweringError::UnsupportedStmt(
            "anonymous global variables are not supported".to_string(),
        ));
    }

    let type_spelling = cursor.type_spelling().ok_or_else(|| {
        LoweringError::UnsupportedType(format!("unable to determine type of '{}'", name))
    })?;
    let ty = crate::types::clang_type_to_c32_ctx(&type_spelling, &ctx.typedef_map).map_err(|_| {
        LoweringError::UnsupportedType(format!(
            "'{}' declared with unsupported type '{}'",
            name, type_spelling
        ))
    })?;

    // accept scalar types, pointers, function pointers, structs, and arrays.
    match &ty {
        Type::I32
        | Type::U32
        | Type::I8
        | Type::U8
        | Type::I16
        | Type::U16
        | Type::F32
        | Type::Ptr(_)
        | Type::FnPtr { .. } => {}
        Type::Struct(_) => {}
        Type::Array(elem_ty, _) => {
            if !is_array_element_type(elem_ty) {
                return Err(LoweringError::UnsupportedType(format!(
                    "array element type is not supported for '{}'",
                    name
                )));
            }
        }
        _ => {
            return Err(LoweringError::UnsupportedType(format!(
                "type '{}' is not supported for '{}'",
                type_spelling, name
            )));
        }
    }

    if matches!(&ty, Type::Array(_, _)) {  // arrays globals need special handling for initializers.
        return global_array::lower_global_array(cursor, ctx, name, ty);
    }

    if matches!(&ty, Type::Struct(_)) { // struct globals need special handling for initializers as well
        return global_struct::lower_global_struct(cursor, ctx, name, ty);
    }

    let initializer = find_initializer_child(cursor)?;
    let is_extern = is_extern_decl(cursor);

    if is_extern {
        if initializer.is_some() {
            return Err(LoweringError::UnsupportedStmt(format!(
                "extern global '{}' with initializer is out of scope in phase 5F.3",
                name
            )));
        }

        ctx.register_global_extern(name, ty)?;
        return Ok(None);
    }

    let init = match initializer {
        Some(init_cursor) => {
            let value = lower_global_const(&init_cursor, ctx)?;
            GlobalInit::Const(value)
        }
        None => GlobalInit::Zero,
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
