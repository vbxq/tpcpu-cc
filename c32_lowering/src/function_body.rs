//! function body lowering and label collection

use crate::context::FunctionContext;
use crate::errors::LoweringResult;
use crate::kinds::CursorKind;
use crate::stmt as stmt_mod;
use c32_frontend_clang::clang::ClangCursor;
use c32_ir::Terminator;

pub(crate) fn lower_function_body(
    cursor: &ClangCursor,
    ctx: &mut FunctionContext,
) -> LoweringResult<()> {
    let mut children = cursor.children();
    let all_children = children.collect_direct();

    for child in all_children.iter() {
        match CursorKind::from(child.kind()) {
            CursorKind::ParmDecl => {}
            CursorKind::CompoundStmt => {
                stmt_mod::lower_body_block(child, ctx)?;
            }
            CursorKind::VarDecl | CursorKind::DeclStmt => {
                stmt_mod::lower_stmt(child, ctx)?;
            }
            _ => {}
        }

        if ctx.has_terminator() {
            break;
        }
    }

    if !ctx.has_terminator() {
        ctx.finalize_block(Terminator::RetVoid);
    }

    Ok(())
}

pub(crate) fn collect_function_labels(
    cursor: &ClangCursor,
    ctx: &mut FunctionContext,
) -> LoweringResult<()> {
    collect_function_labels_recursive(cursor, ctx)
}

fn collect_function_labels_recursive(
    cursor: &ClangCursor,
    ctx: &mut FunctionContext,
) -> LoweringResult<()> {
    if matches!(CursorKind::from(cursor.kind()), CursorKind::LabelStmt) {
        let label_name = cursor.spelling();
        if label_name.is_empty() {
            return Err(crate::errors::LoweringError::UnsupportedStmt(
                "label statement without a name".to_string(),
            ));
        }
        let block_id = ctx.next_block_id();
        ctx.register_label_block(label_name, block_id)?;
    }

    let mut children = cursor.children();
    for child in children.collect_direct() {
        collect_function_labels_recursive(&child, ctx)?;
    }

    Ok(())
}
