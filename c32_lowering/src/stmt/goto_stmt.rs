//! goto and label statement lowering

use crate::context::FunctionContext;
use crate::errors::{LoweringError, LoweringResult};
use c32_frontend_clang::clang::ClangCursor;
use c32_ir::Terminator;

use super::lower_stmt;

pub(super) fn lower_label_stmt(
    cursor: &ClangCursor,
    ctx: &mut FunctionContext,
) -> LoweringResult<()> {
    let label_name = cursor.spelling();
    if label_name.is_empty() {
        return Err(LoweringError::UnsupportedStmt(
            "label statement without a name".to_string(),
        ));
    }

    let label_block_id = ctx.get_label_block(&label_name).ok_or_else(|| {
        LoweringError::NotFound(format!(
            "label '{}' was not registered during pre-scan",
            label_name
        ))
    })?;

    if !ctx.has_terminator() {
        ctx.finalize_block(Terminator::Jump {
            target: label_block_id,
        });
    }

    ctx.start_new_block(label_block_id);

    let mut children = cursor.children();
    let label_children = children.collect_direct();
    let labeled_stmt = label_children.first().ok_or_else(|| {
        LoweringError::UnsupportedStmt(format!("label '{}' has no statement body", label_name))
    })?;

    lower_stmt(labeled_stmt, ctx)
}

pub(super) fn lower_goto_stmt(
    cursor: &ClangCursor,
    ctx: &mut FunctionContext,
) -> LoweringResult<()> {
    let mut children = cursor.children();
    let target_name = children
        .collect_direct()
        .into_iter()
        .find_map(|child| {
            let spelling = child.spelling();
            if spelling.is_empty() {
                None
            } else {
                Some(spelling)
            }
        })
        .ok_or_else(|| {
            LoweringError::UnsupportedStmt("goto statement without target label".to_string())
        })?;

    let label_block_id = ctx.get_label_block(&target_name).ok_or_else(|| {
        LoweringError::NotFound(format!("goto target label '{}' not found", target_name))
    })?;

    ctx.set_terminator(Terminator::Jump {
        target: label_block_id,
    });

    let dead_block_id = ctx.next_block_id();
    ctx.start_new_block(dead_block_id);
    Ok(())
}
