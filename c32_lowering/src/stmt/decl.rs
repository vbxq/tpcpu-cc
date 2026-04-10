//! declaration statement lowering

use crate::context::FunctionContext;
use crate::errors::{LoweringError, LoweringResult};
use crate::kinds::CursorKind;
use c32_frontend_clang::clang::ClangCursor;

use super::var_decl::lower_var_decl;

pub(super) fn lower_decl_stmt(
    cursor: &ClangCursor,
    ctx: &mut FunctionContext,
) -> LoweringResult<()> {
    let mut children = cursor.children();
    let all_children = children.collect_direct();

    for child in all_children.iter() {
        let kind = CursorKind::from(child.kind());
        match kind {
            CursorKind::VarDecl => {
                lower_var_decl(child, ctx)?;
            }
            CursorKind::EnumDecl => {
                // local enum declaration inside function body, collect enum constants and register them in the function context
                lower_local_enum_decl(child, ctx)?;
            }
            _ => {
                return Err(LoweringError::UnsupportedStmt(format!(
                    "declaration kind {} in block not supported",
                    child.kind()
                )));
            }
        }
    }

    Ok(())
}

/// lower a local enum declaration inside a function body
/// registers the enum constants in the FunctionContext so they can be referenced in subsequent expressions within the same function.
pub(super) fn lower_local_enum_decl(
    cursor: &ClangCursor,
    ctx: &mut FunctionContext,
) -> LoweringResult<()> {
    let mut children = cursor.children();
    let all_children = children.collect_direct();

    for child in all_children.iter() {
        if !matches!(CursorKind::from(child.kind()), CursorKind::EnumConstantDecl) {
            continue;
        }
        let name = child.spelling();
        if name.is_empty() {
            continue;
        }
        let value = child.enum_constant_value().unwrap_or(0);
        ctx.register_enum_constant(name, value);
    }
    Ok(())
}
