//! if statement lowering

use crate::context::FunctionContext;
use crate::errors::{LoweringError, LoweringResult};
use crate::expr::{materialize_rvalue, ExprValue};
use c32_frontend_clang::clang::ClangCursor;
use c32_ir::Terminator;

use super::lower_body_block;
use super::lower_expr_dispatch::lower_expr;

pub fn lower_if(
    cond: ExprValue,
    then_cursor: &ClangCursor,
    else_cursor: Option<&ClangCursor>,
    ctx: &mut FunctionContext,
) -> LoweringResult<()> {
    let cond = materialize_rvalue(cond, ctx)?;
    let cond_val = cond.into_raw();

    let then_block_id = ctx.next_block_id();
    let else_block_id = ctx.next_block_id();
    let after_block_id = ctx.next_block_id();

    let branch = Terminator::Branch {
        cond: cond_val,
        then_block: then_block_id,
        else_block: else_block_id,
    };
    ctx.set_terminator(branch);

    ctx.start_new_block(then_block_id);
    lower_body_block(then_cursor, ctx)?;
    if !ctx.has_terminator() {
        ctx.finalize_block(Terminator::Jump {
            target: after_block_id,
        });
    }

    if let Some(else_body) = else_cursor {
        ctx.start_new_block(else_block_id);
        lower_body_block(else_body, ctx)?;
        if !ctx.has_terminator() {
            ctx.finalize_block(Terminator::Jump {
                target: after_block_id,
            });
        }
    } else {
        ctx.start_new_block(else_block_id);
        ctx.finalize_block(Terminator::Jump {
            target: after_block_id,
        });
    }

    ctx.start_new_block(after_block_id);

    Ok(())
}

pub(super) fn lower_if_stmt(cursor: &ClangCursor, ctx: &mut FunctionContext) -> LoweringResult<()> {
    let mut children = cursor.children();
    let all_children = children.collect_direct();

    if all_children.is_empty() {
        return Err(LoweringError::UnsupportedExpr(
            "empty if statement".to_string(),
        ));
    }

    let cond_cursor = &all_children[0];
    let cond = lower_expr(cond_cursor, ctx)?;

    let then_cursor = all_children
        .get(1)
        .ok_or_else(|| LoweringError::UnsupportedExpr("if without then block".to_string()))?;

    // clang exposes the optional else-body as the third direct child, even when it is a single bare statement such as `return foo();`
    // or `break;`, filtering to only IfStmt/CompoundStmt drops valid else branches
    let else_cursor = all_children.get(2);

    lower_if(cond, then_cursor, else_cursor, ctx)
}
