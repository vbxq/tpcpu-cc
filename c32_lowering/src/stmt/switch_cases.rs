//! switch case collection and constant extraction

use crate::context::FunctionContext;
use crate::errors::{LoweringError, LoweringResult};
use crate::kinds::CursorKind;
use crate::types::parse_int_token;
use c32_frontend_clang::clang::ClangCursor;

/// recursively collect case/default entries from switch body children
///
/// clang's AST for switch bodies has nested structure:
/// - CaseStmt: child 0 = constant, remaining children = body stmts (but a CaseStmt body can itself start with another CaseStmt for fallthrough chains)
/// - DefaultStmt: children = body stmts
/// - Other statements between cases are collected into the most recent case's body.
pub(super) fn collect_switch_cases(
    children: &[ClangCursor],
    cases: &mut Vec<(i64, Vec<ClangCursor>)>,
    default_body: &mut Vec<ClangCursor>,
    has_default: &mut bool,
    ctx: &FunctionContext,
) -> LoweringResult<()> {
    for child in children {
        let kind = CursorKind::from(child.kind());
        match kind {
            CursorKind::CaseStmt => {
                collect_case_stmt(child, cases, default_body, has_default, ctx)?;
            }
            CursorKind::DefaultStmt => {
                *has_default = true;
                let mut dc = child.children();
                let default_children = dc.collect_direct();
                for dc_child in &default_children {
                    let dc_kind = CursorKind::from(dc_child.kind());
                    if matches!(dc_kind, CursorKind::CaseStmt) {
                        collect_case_stmt(dc_child, cases, default_body, has_default, ctx)?;
                    } else if matches!(dc_kind, CursorKind::DefaultStmt) {
                        // Nested default (shouldn't happen but handle)
                        let mut inner = dc_child.children();
                        let inner_children = inner.collect_direct();
                        for ic in &inner_children {
                            default_body.push(ic.clone());
                        }
                    } else {
                        default_body.push(dc_child.clone());
                    }
                }
            }
            _ => {
                // statement between cases, append to the most recent case or default
                if *has_default {
                    default_body.push(child.clone());
                } else if let Some(last_case) = cases.last_mut() {
                    last_case.1.push(child.clone());
                }
                // Otherwise: statement before first case, ignored per C semantics
            }
        }
    }
    Ok(())
}

/// Collect a single CaseStmt and its body.
/// Clang AST for a case:
///   CaseStmt
///     |- IntegerLiteral (or DeclRefExpr for enum constant, the case value
///     +- body statements (or another CaseStmt for fallthrough chain)
pub(super) fn collect_case_stmt(
    cursor: &ClangCursor,
    cases: &mut Vec<(i64, Vec<ClangCursor>)>,
    default_body: &mut Vec<ClangCursor>,
    has_default: &mut bool,
    ctx: &FunctionContext,
) -> LoweringResult<()> {
    let mut children = cursor.children();
    let all_children = children.collect_direct();

    if all_children.is_empty() {
        return Err(LoweringError::UnsupportedStmt(
            "case statement with no children".to_string(),
        ));
    }

    // first child is the case value constant
    let case_value = extract_case_constant(&all_children[0], ctx)?;
    // remaining children are body statements
    let mut body_stmts: Vec<ClangCursor> = Vec::new();
    for child in all_children[1..].iter() {
        let kind = CursorKind::from(child.kind());
        if matches!(kind, CursorKind::CaseStmt) {
            // this is a fallthrough chain: case 1: case 2: body
            // the current case gets an empty body (will fallthrough), and we recurse for the next case.
            cases.push((case_value, body_stmts));
            return collect_case_stmt(child, cases, default_body, has_default, ctx);
        } else if matches!(kind, CursorKind::DefaultStmt) {
            // case N: default: body, empty case body, then default
            cases.push((case_value, body_stmts));
            *has_default = true;
            let mut dc = child.children();
            let default_children = dc.collect_direct();
            for dc_child in &default_children {
                default_body.push(dc_child.clone());
            }
            return Ok(());
        } else {
            body_stmts.push(child.clone());
        }
    }

    cases.push((case_value, body_stmts));
    Ok(())
}

/// extrract an integer constant from a case label expression.
/// Handles IntegerLiteral, DeclRefExpr (enum constants), and wrapped expressions
pub(super) fn extract_case_constant(
    cursor: &ClangCursor,
    ctx: &FunctionContext,
) -> LoweringResult<i64> {
    // fast path: try libclang's evaluate API, handles all constant expressions.
    if let Some(value) = cursor.evaluate_as_int() {
        return Ok(value);
    }

    let kind = CursorKind::from(cursor.kind());
    match kind {
        CursorKind::IntegerLiteral => {
            let spelling = cursor.spelling();
            if let Ok(v) = spelling.parse::<i64>() {
                return Ok(v);
            }
            // fallback: tokenize to get the actual literal text.
            if let Some(token) = cursor.first_token() {
                if let Some(v) = parse_int_token(&token) {
                    return Ok(v);
                }
            }
            Err(LoweringError::UnsupportedExpr(format!(
                "case label integer literal not parseable: {}",
                spelling
            )))
        }
        CursorKind::DeclRefExpr => {
            let name = cursor.spelling();
            if let Some(value) = ctx.get_enum_constant(&name) {
                Ok(value)
            } else {
                Err(LoweringError::UnsupportedExpr(format!(
                    "case label refers to unknown constant: {}",
                    name
                )))
            }
        }
        CursorKind::ImplicitCastExpr | CursorKind::UnexposedExpr | CursorKind::ParenExpr => {
            // unrap wrapper expressions
            let mut cc = cursor.children();
            let cc_children = cc.collect_direct();
            if let Some(inner) = cc_children.first() {
                extract_case_constant(inner, ctx)
            } else {
                Err(LoweringError::UnsupportedExpr(
                    "case label with empty wrapper expression".to_string(),
                ))
            }
        }
        CursorKind::CharacterLiteral => {
            let spelling = cursor.spelling();
            // Character literal -- single char
            if spelling.len() == 1 {
                Ok(spelling.as_bytes()[0] as i64)
            } else {
                Err(LoweringError::UnsupportedExpr(format!(
                    "case label character literal not supported: {}",
                    spelling
                )))
            }
        }
        CursorKind::UnaryOperator => {
            // handle negation: case -1: -> UnaryOperator(-) -> IntegerLiteral(1)
            let mut cc = cursor.children();
            let cc_children = cc.collect_direct();
            if let Some(inner) = cc_children.first() {
                let inner_val = extract_case_constant(inner, ctx)?;
                // detect the operator from spelling or tokenization.
                let spelling = cursor.spelling();
                let op = if spelling.is_empty() {
                    cursor.operator_token().unwrap_or_else(|| "-".to_string())
                } else {
                    spelling
                };
                match op.as_str() {
                    "-" => Ok(-inner_val),
                    "+" => Ok(inner_val),
                    "~" => Ok(!inner_val),
                    _ => Err(LoweringError::UnsupportedExpr(format!(
                        "case label unary operator '{}' not supported",
                        op
                    ))),
                }
            } else {
                Err(LoweringError::UnsupportedExpr(
                    "case label unary operator with no operand".to_string(),
                ))
            }
        }
        _ => Err(LoweringError::UnsupportedExpr(format!(
            "case label expression kind {} not supported",
            cursor.kind()
        ))),
    }
}
