//! switch statement lowering

use crate::context::FunctionContext;
use crate::errors::{LoweringError, LoweringResult};
use crate::expr::materialize_rvalue;
use crate::kinds::CursorKind;
use c32_frontend_clang::clang::ClangCursor;
use c32_ir::Terminator;

use super::lower_stmt;
use super::start_dead_block_for_remaining_stmts;
use super::lower_expr_dispatch::lower_expr;
use super::switch_cases::collect_switch_cases;

/// lower a switch statement.
/// clang AST structure for switch:
///   SwitchStmt
///     |- condition expression (child 0)
///     +- CompoundStmt (child 1)
///           |- CaseStmt
///           |     |- constant expression (child 0)
///           |     +- body statement(s) (child 1+)
///           |- CaseStmt ...
///           +- DefaultStmt
///                 +- body statement(s) (child 0+)
/// lowering strategy: emit `Terminator::Switch` (because the IR already supports it)
/// the backend will lower it to a chain of cmp+branch
/// fallthrough: C semantics, if a case body does not end with `break` execution falls through to the next case's body block.
pub(super) fn lower_switch_stmt(
    cursor: &ClangCursor,
    ctx: &mut FunctionContext,
) -> LoweringResult<()> {
    let mut children = cursor.children();
    let all_children = children.collect_direct();

    if all_children.len() < 2 {
        return Err(LoweringError::UnsupportedStmt(
            "switch requires condition and body".to_string(),
        ));
    }

    // child 0 is the condition expression
    let cond_cursor = &all_children[0];
    let cond = lower_expr(cond_cursor, ctx)?;
    let cond = materialize_rvalue(cond, ctx)?;
    let discr_val = cond.into_raw();

    // child 1 is typically a CompoundStmt containing CaseStmt/DefaultStmt
    let body_cursor = &all_children[1];
    let body_kind = CursorKind::from(body_cursor.kind());
    // collct case/default entries from the body
    let body_children = if matches!(body_kind, CursorKind::CompoundStmt) {
        let mut bc = body_cursor.children();
        bc.collect_direct()
    } else {
        // single case/default without compound (unlikely but handle)
        vec![body_cursor.clone()]
    };

    // parse cases and default from the body children
    let mut cases: Vec<(i64, Vec<ClangCursor>)> = Vec::new();
    let mut default_body: Vec<ClangCursor> = Vec::new();
    let mut has_default = false;

    // clang nests case statements: each CaseStmt child 0 is the constant, and subsequent children are the body statements.
    // but Clang can also nest CaseStmt inside CaseStmt for fallthrough chains
    // we flatten them into a list of (constant_value, body_stmts)
    collect_switch_cases(
        &body_children,
        &mut cases,
        &mut default_body,
        &mut has_default,
        ctx,
    )?;

    // allocate blocks: one per case + one for default + one for after_switch
    let after_block_id = ctx.next_block_id();
    let default_block_id = ctx.next_block_id();

    let mut case_block_ids: Vec<c32_ir_base::BlockId> = Vec::new();
    for _ in 0..cases.len() {
        case_block_ids.push(ctx.next_block_id());
    }

    // build the Switch terminator
    let ir_cases: Vec<(c32_ir::Const, c32_ir_base::BlockId)> = cases
        .iter()
        .enumerate()
        .map(|(i, (val, _))| (c32_ir::Const::Int(*val), case_block_ids[i]))
        .collect();

    ctx.set_terminator(Terminator::Switch {
        discr: discr_val,
        cases: ir_cases,
        default: if has_default {
            default_block_id
        } else {
            after_block_id
        },
    });

    ctx.push_switch_break_target(after_block_id);

    // emit case body blocks, order matters for fallthrough
    for (i, (_val, body_stmts)) in cases.iter().enumerate() {
        ctx.start_new_block(case_block_ids[i]);
        for (stmt_idx, stmt) in body_stmts.iter().enumerate() {
            lower_stmt(stmt, ctx)?;
            start_dead_block_for_remaining_stmts(ctx, stmt_idx + 1 < body_stmts.len());
        }
        // if the case body didn't terminate (no break/return), implement fallthrough to the next case or default or after
        if !ctx.has_terminator() {
            let fallthrough_target = if i + 1 < cases.len() {
                case_block_ids[i + 1]
            } else if has_default {
                default_block_id
            } else {
                after_block_id
            };
            ctx.finalize_block(Terminator::Jump {
                target: fallthrough_target,
            });
        }
    }

    // emit default block
    if has_default {
        ctx.start_new_block(default_block_id);
        for (stmt_idx, stmt) in default_body.iter().enumerate() {
            lower_stmt(stmt, ctx)?;
            start_dead_block_for_remaining_stmts(ctx, stmt_idx + 1 < default_body.len());
        }
        if !ctx.has_terminator() {
            ctx.finalize_block(Terminator::Jump {
                target: after_block_id,
            });
        }
    }

    ctx.pop_switch_break_target();
    ctx.start_new_block(after_block_id);

    Ok(())
}
