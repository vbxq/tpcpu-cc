//! loop statement lowering (while, for, do-while)

use crate::context::FunctionContext;
use crate::errors::{LoweringError, LoweringResult};
use crate::expr::{materialize_rvalue, ExprValue};
use crate::kinds::CursorKind;
use c32_frontend_clang::clang::ClangCursor;
use c32_ir::Terminator;

use super::lower_body_block;
use super::lower_expr_dispatch::lower_expr;
use super::lower_stmt;

#[derive(Debug, Clone, Copy)]
struct ForHeaderShape {
    has_init: bool,
    has_cond: bool,
    has_step: bool,
}

fn parse_for_header_shape(cursor: &ClangCursor) -> LoweringResult<ForHeaderShape> {
    let tokens = cursor.all_tokens();
    let for_idx = tokens
        .iter()
        .position(|token| token == "for")
        .ok_or_else(|| LoweringError::UnsupportedStmt("for statement missing `for` token".to_string()))?;
    let open_paren_idx = tokens[for_idx + 1..]
        .iter()
        .position(|token| token == "(")
        .map(|idx| idx + for_idx + 1)
        .ok_or_else(|| {
            LoweringError::UnsupportedStmt("for statement missing opening `(`".to_string())
        })?;

    let mut slots = [false; 3];
    let mut slot_idx = 0usize;
    let mut depth = 1usize;
    let mut found_close = false;

    for token in tokens.iter().skip(open_paren_idx + 1) {
        match token.as_str() {
            "(" => {
                depth += 1;
                slots[slot_idx] = true;
            }
            ")" => {
                if depth == 1 {
                    found_close = true;
                    break;
                }
                depth -= 1;
                slots[slot_idx] = true;
            }
            ";" if depth == 1 => {
                if slot_idx >= 2 {
                    return Err(LoweringError::UnsupportedStmt(
                        "for statement has too many `;` separators".to_string(),
                    ));
                }
                slot_idx += 1;
            }
            _ => slots[slot_idx] = true,
        }
    }

    if !found_close {
        return Err(LoweringError::UnsupportedStmt(
            "for statement missing closing `)`".to_string(),
        ));
    }
    if slot_idx != 2 {
        return Err(LoweringError::UnsupportedStmt(
            "for statement header must contain exactly two `;` separators".to_string(),
        ));
    }

    Ok(ForHeaderShape {
        has_init: slots[0],
        has_cond: slots[1],
        has_step: slots[2],
    })
}

pub fn lower_while(
    cond: ExprValue,
    body_cursor: &ClangCursor,
    ctx: &mut FunctionContext,
    cond_start_block: c32_ir_base::BlockId,
) -> LoweringResult<()> {
    let body_block_id = ctx.next_block_id();
    let after_block_id = ctx.next_block_id();

    // finalize the condition result block (may differ from cond_start_block, when the condition uses short-circuit operators like && or ||)
    let cond = materialize_rvalue(cond, ctx)?;
    let cond_val = cond.into_raw();
    ctx.set_terminator(Terminator::Branch {
        cond: cond_val,
        then_block: body_block_id,
        else_block: after_block_id,
    });

    // body block, loop backedge must target cond_start_block so the entire condition (including short-circuit branches) is re-evaluated.
    ctx.start_new_block(body_block_id);
    ctx.push_loop_targets(after_block_id, cond_start_block);
    let body_result = lower_body_block(body_cursor, ctx);
    ctx.pop_loop_targets();
    body_result?;
    if !ctx.has_terminator() {
        ctx.finalize_block(Terminator::Jump {
            target: cond_start_block,
        });
    }

    ctx.start_new_block(after_block_id);

    Ok(())
}

pub(super) fn lower_for_stmt(
    cursor: &ClangCursor,
    ctx: &mut FunctionContext,
) -> LoweringResult<()> {
    let mut children = cursor.children();
    let all_children = children.collect_direct();
    let shape = parse_for_header_shape(cursor)?;

    if all_children.is_empty() {
        return Err(LoweringError::UnsupportedStmt(
            "empty for statement".to_string(),
        ));
    }

    let (body_cursor, header_children) = all_children
        .split_last()
        .ok_or_else(|| LoweringError::UnsupportedStmt("empty for statement".to_string()))?;

    let body_kind = CursorKind::from(body_cursor.kind());
    if matches!(body_kind, CursorKind::DeclStmt) {
        return Err(LoweringError::UnsupportedStmt(
            "for statement body cannot be a declaration statement".to_string(),
        ));
    }

    let expected_header_children =
        usize::from(shape.has_init) + usize::from(shape.has_cond) + usize::from(shape.has_step);
    if header_children.len() != expected_header_children {
        return Err(LoweringError::UnsupportedStmt(format!(
            "for header shape mismatch: parsed {} non-empty slot(s), AST has {} child cursor(s)",
            expected_header_children,
            header_children.len()
        )));
    }

    let mut header_iter = header_children.iter();
    let init_cursor = shape.has_init.then(|| header_iter.next().unwrap());
    let cond_cursor = shape.has_cond.then(|| header_iter.next().unwrap());
    let step_cursor = shape.has_step.then(|| header_iter.next().unwrap());

    let cond_block_id = cond_cursor.map(|_| ctx.next_block_id());
    let body_block_id = ctx.next_block_id();
    let step_block_id = step_cursor.map(|_| ctx.next_block_id());
    let after_block_id = ctx.next_block_id();

    let loop_head_block_id = cond_block_id.unwrap_or(body_block_id);
    let continue_target = step_block_id.unwrap_or(loop_head_block_id);

    if let Some(init_cursor) = init_cursor {
        lower_stmt(init_cursor, ctx)?;
    }
    ctx.set_terminator(Terminator::Jump {
        target: loop_head_block_id,
    });

    if let Some(cond_block_id) = cond_block_id {
        let cond_cursor = cond_cursor.expect("cond cursor must exist when cond block exists");
        ctx.start_new_block(cond_block_id);
        let cond = lower_expr(cond_cursor, ctx)?;
        let cond = materialize_rvalue(cond, ctx)?;
        ctx.set_terminator(Terminator::Branch {
            cond: cond.into_raw(),
            then_block: body_block_id,
            else_block: after_block_id,
        });
    }

    ctx.start_new_block(body_block_id);
    ctx.push_loop_targets(after_block_id, continue_target);
    let body_result = lower_body_block(body_cursor, ctx);
    ctx.pop_loop_targets();
    body_result?;
    if !ctx.has_terminator() {
        ctx.finalize_block(Terminator::Jump {
            target: continue_target,
        });
    }

    if let Some(step_block_id) = step_block_id {
        let step_cursor = step_cursor.expect("step cursor must exist when step block exists");
        ctx.start_new_block(step_block_id);
        lower_stmt(step_cursor, ctx)?;
        if !ctx.has_terminator() {
            ctx.finalize_block(Terminator::Jump {
                target: loop_head_block_id,
            });
        }
    }

    ctx.start_new_block(after_block_id);
    Ok(())
}

pub(super) fn lower_do_while_stmt(
    cursor: &ClangCursor,
    ctx: &mut FunctionContext,
) -> LoweringResult<()> {
    let mut children = cursor.children();
    let all_children = children.collect_direct();

    if all_children.len() < 2 {
        return Err(LoweringError::UnsupportedStmt(
            "do-while requires body and condition".to_string(),
        ));
    }

    let body_cursor = &all_children[0];
    let cond_cursor = &all_children[1];

    let body_block_id = ctx.next_block_id();
    let cond_block_id = ctx.next_block_id();
    let after_block_id = ctx.next_block_id();

    // jump to body (unconditional entry)
    ctx.set_terminator(Terminator::Jump {
        target: body_block_id,
    });

    // body block
    ctx.start_new_block(body_block_id);
    ctx.push_loop_targets(after_block_id, cond_block_id);
    let body_result = lower_body_block(body_cursor, ctx);
    ctx.pop_loop_targets();
    body_result?;
    if !ctx.has_terminator() {
        ctx.finalize_block(Terminator::Jump {
            target: cond_block_id,
        });
    }

    // conditon block: evaluate condition, loop back if true
    ctx.start_new_block(cond_block_id);
    let cond = lower_expr(cond_cursor, ctx)?;
    let cond = materialize_rvalue(cond, ctx)?;
    let cond_val = cond.into_raw();
    ctx.set_terminator(Terminator::Branch {
        cond: cond_val,
        then_block: body_block_id,
        else_block: after_block_id,
    });

    ctx.start_new_block(after_block_id);
    Ok(())
}

pub(super) fn lower_while_stmt(
    cursor: &ClangCursor,
    ctx: &mut FunctionContext,
) -> LoweringResult<()> {
    let mut children = cursor.children();
    let all_children = children.collect_direct();

    if all_children.is_empty() {
        return Err(LoweringError::UnsupportedExpr(
            "empty while statement".to_string(),
        ));
    }

    let cond_cursor = &all_children[0];
    let body_cursor = all_children
        .get(1)
        .ok_or_else(|| LoweringError::UnsupportedExpr("while without body".to_string()))?;

    // create a dedicated condition block so that loop-back re-evaluate the condition
    let cond_block_id = ctx.next_block_id();
    ctx.set_terminator(Terminator::Jump {
        target: cond_block_id,
    });
    ctx.start_new_block(cond_block_id);

    // ovulate condition in the dedicated cond block
    let cond = lower_expr(cond_cursor, ctx)?;

    lower_while(cond, body_cursor, ctx, cond_block_id)
}
