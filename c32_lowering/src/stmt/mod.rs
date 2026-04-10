//! statement lowering
//! split into sub-modules for modularity:

mod call;
mod decl;
mod expr_stmt;
mod goto_stmt;
mod if_stmt;
mod init_field;
pub(crate) mod lower_expr_dispatch;
mod loop_stmt;
mod return_stmt;
pub mod string_literal;
mod struct_init;
mod switch_cases;
mod switch_stmt;
pub(crate) mod var_decl;

use crate::context::FunctionContext;
use crate::errors::{LoweringError, LoweringResult};
use crate::kinds::CursorKind;
use c32_frontend_clang::clang::ClangCursor;
use c32_ir::Terminator;

// re-export public items that external code uses via crate::stmt::X
pub use if_stmt::lower_if;
pub use loop_stmt::lower_while;
pub use return_stmt::lower_return;
pub(crate) use lower_expr_dispatch::lower_expr;
pub use string_literal::parse_string_literal_bytes;

pub fn lower_break(ctx: &mut FunctionContext) -> LoweringResult<()> {
    let target = ctx.current_break_target_any().ok_or_else(|| {
        LoweringError::UnsupportedStmt("break outside of loop or switch".to_string())
    })?;
    ctx.set_terminator(Terminator::Jump { target });
    Ok(())
}

pub fn lower_continue(ctx: &mut FunctionContext) -> LoweringResult<()> {
    let target = ctx
        .current_continue_target()
        .ok_or_else(|| LoweringError::UnsupportedStmt("continue outside of loop".to_string()))?;
    ctx.set_terminator(Terminator::Jump { target });
    Ok(())
}

fn start_dead_block_for_remaining_stmts(ctx: &mut FunctionContext, has_more_stmts: bool) {
    if ctx.has_terminator() && has_more_stmts {
        let dead_block_id = ctx.next_block_id();
        ctx.start_new_block(dead_block_id);
    }
}

/// lower a GCC-style inline asm statement: __asm__("tpcpu instructions");
/// only basic asm (no operands/clobbers) is supported, the string literal is emitted verbatim as TPCPU assembly
fn lower_gcc_asm_stmt(cursor: &ClangCursor, ctx: &mut FunctionContext) -> LoweringResult<()> {
    // GCCAsmStmt stores the template string internally, not as a child cursor, so we use tokenization to extract the string literal from the source.
    let tokens = cursor.all_tokens();
    // tokens for `__asm__("1 syscall")` are: ["__asm__", "(", "\"1 syscall\"", ")", ";"]
    // find the first token that looks like a string literal (starts with ")
    for token in &tokens {
        if token.starts_with('"') && token.ends_with('"') && token.len() >= 2 {
            let code = token[1..token.len() - 1].to_string();
            if !code.is_empty() {
                ctx.add_inst(c32_ir::Inst::InlineAsm { code });
            }
            return Ok(());
        }
    }
    Err(LoweringError::UnsupportedStmt(
        "__asm statement without string literal template".to_string(),
    ))
}

pub fn lower_stmt(cursor: &ClangCursor, ctx: &mut FunctionContext) -> LoweringResult<()> {
    let kind = CursorKind::from(cursor.kind());

    match kind {
        CursorKind::CallExpr => call::lower_call_stmt(cursor, ctx),
        CursorKind::IfStmt => if_stmt::lower_if_stmt(cursor, ctx),
        CursorKind::WhileStmt => loop_stmt::lower_while_stmt(cursor, ctx),
        CursorKind::ForStmt => loop_stmt::lower_for_stmt(cursor, ctx),
        CursorKind::DoStmt => loop_stmt::lower_do_while_stmt(cursor, ctx),
        CursorKind::SwitchStmt => switch_stmt::lower_switch_stmt(cursor, ctx),
        CursorKind::BreakStmt => lower_break(ctx),
        CursorKind::ContinueStmt => lower_continue(ctx),
        CursorKind::ReturnStmt => return_stmt::lower_return_stmt(cursor, ctx),
        CursorKind::LabelStmt => goto_stmt::lower_label_stmt(cursor, ctx),
        CursorKind::GotoStmt => goto_stmt::lower_goto_stmt(cursor, ctx),
        CursorKind::BinaryOperator => expr_stmt::lower_expr_stmt(cursor, ctx),
        CursorKind::CompoundAssignOperator => expr_stmt::lower_expr_stmt(cursor, ctx),
        CursorKind::UnaryOperator => expr_stmt::lower_expr_stmt(cursor, ctx),
        CursorKind::UnaryExpr => expr_stmt::lower_expr_stmt(cursor, ctx),
        CursorKind::ArraySubscriptExpr => expr_stmt::lower_expr_stmt(cursor, ctx),
        CursorKind::ParenExpr => expr_stmt::lower_expr_stmt(cursor, ctx),
        CursorKind::CStyleCastExpr => expr_stmt::lower_expr_stmt(cursor, ctx),
        CursorKind::ConditionalOperator => {
            let _result = lower_expr(cursor, ctx);
            match _result {
                Ok(_) => Ok(()),
                Err(LoweringError::TypeMismatch(msg)) if msg.contains("Void") => Ok(()),
                Err(e) => Err(e),
            }
        }
        CursorKind::VarDecl => var_decl::lower_var_decl(cursor, ctx),
        CursorKind::DeclStmt => decl::lower_decl_stmt(cursor, ctx),
        CursorKind::CompoundStmt => lower_body_block(cursor, ctx),
        // expression-like kinds that appear as children in statement context
        CursorKind::ParmDecl
        | CursorKind::DeclRefExpr
        | CursorKind::TypeRef
        | CursorKind::UnexposedExpr
        | CursorKind::ImplicitCastExpr
        | CursorKind::MemberRefExpr
        | CursorKind::IntegerLiteral
        | CursorKind::FloatingLiteral
        | CursorKind::EnumDecl
        | CursorKind::EnumConstantDecl => Ok(()),
        // NullStmt: empty statement (bare `;` or from macro expansion)
        CursorKind::NullStmt => Ok(()),
        CursorKind::GCCAsmStmt => lower_gcc_asm_stmt(cursor, ctx),
        // CaseStmt / DefaultStmt should not appear outside of switch
        CursorKind::CaseStmt | CursorKind::DefaultStmt => Err(LoweringError::UnsupportedStmt(
            "case/default outside of switch statement".to_string(),
        )),
        _ => Err(LoweringError::UnsupportedStmt(format!(
            "statement kind {} not supported",
            cursor.kind()
        ))),
    }
}

pub fn lower_body_block(
    stmt_cursor: &ClangCursor,
    ctx: &mut FunctionContext,
) -> LoweringResult<()> {
    let kind = CursorKind::from(stmt_cursor.kind());

    // if the cursor is not a CompoundStmt, treat it as a single statement.
    // this handles cases like `if (cond) break;` where the then-body is a bare statement (BreakStmt, ContinueStmt, ReturnStmt, etc.), and not wrapped in braces
    if !matches!(kind, CursorKind::CompoundStmt) {
        return lower_stmt(stmt_cursor, ctx);
    }

    let mut children = stmt_cursor.children();
    let all_children = children.collect_direct();

    for (child_idx, child) in all_children.iter().enumerate() {
        lower_stmt(child, ctx)?;
        start_dead_block_for_remaining_stmts(ctx, child_idx + 1 < all_children.len());
    }

    Ok(())
}
