//! compile-time constant integer expression evaluation

use crate::context::ConstEvalContext;
use crate::errors::{LoweringError, LoweringResult};
use crate::kinds::CursorKind;
use c32_frontend_clang::clang::ClangCursor;

use crate::size::{try_target_sizeof_from_child, try_target_sizeof_from_tokens};

/// Evaluate a compile-time integer constant expression using target-aware sizes
/// Handles: integer literals, enum constants, unary operators, sizeof, binary/ternary operators, parenthesized expressions,
/// and implicit casts, falls back to libclang's evaluate_as_int() for complex expressions (binary ops, ternary) and unresolvable sizeof operands.
pub(crate) fn eval_const_int(
    cursor: &ClangCursor,
    ctx: &dyn ConstEvalContext,
) -> LoweringResult<i64> {
    match CursorKind::from(cursor.kind()) {
        CursorKind::DeclRefExpr => {
            let name = cursor.spelling();
            ctx.get_enum_constant(&name).ok_or_else(|| {
                LoweringError::UnsupportedExpr(format!(
                    "constant initializer refers to unknown constant: {}",
                    name
                ))
            })
        }
        CursorKind::IntegerLiteral => {
            if let Some(value) = cursor.evaluate_as_int() {
                return Ok(value);
            }
            let spelling = cursor.spelling();
            if let Ok(value) = spelling.parse() {
                return Ok(value);
            }
            if let Some(token) = cursor.first_token() {
                if let Some(value) = crate::types::parse_int_token(&token) {
                    return Ok(value);
                }
            }
            Err(LoweringError::UnsupportedExpr(format!(
                "constant integer literal is not a valid integer: {}",
                cursor.spelling()
            )))
        }
        CursorKind::ImplicitCastExpr | CursorKind::UnexposedExpr => {
            let mut children = cursor.children();
            let all_children = children.collect_direct();
            let first = all_children.first().ok_or_else(|| {
                LoweringError::UnsupportedExpr(
                    "constant initializer cast wrapper is empty".to_string(),
                )
            })?;
            eval_const_int(first, ctx)
        }
        CursorKind::UnaryOperator => {
            let op = cursor.spelling();
            let mut children = cursor.children();
            let all_children = children.collect_direct();
            let first = all_children.first().ok_or_else(|| {
                LoweringError::UnsupportedExpr(
                    "constant unary operator is missing an operand".to_string(),
                )
            })?;
            let value = eval_const_int(first, ctx)?;
            match op.as_str() {
                "-" => Ok(-value),
                "+" => Ok(value),
                _ => cursor.evaluate_as_int().ok_or_else(|| {
                    LoweringError::UnsupportedExpr(format!(
                        "constant unary operator '{}' is not a compile-time constant",
                        op
                    ))
                }),
            }
        }
        CursorKind::ParenExpr => {
            let mut children = cursor.children();
            let all_children = children.collect_direct();
            let first = all_children.first().ok_or_else(|| {
                LoweringError::UnsupportedExpr(
                    "constant parenthesized expression is empty".to_string(),
                )
            })?;
            eval_const_int(first, ctx)
        }
        CursorKind::UnaryExpr => {
            // sizeof, use target-aware sizes to avoid host-size contamination
            if let Some(size) = try_target_sizeof_from_tokens(cursor, ctx) {
                return Ok(size);
            }
            let mut children = cursor.children();
            let all_children = children.collect_direct();
            if let Some(operand) = all_children.first() {
                if let Some(size) = try_target_sizeof_from_child(operand, ctx) {
                    return Ok(size);
                }
            }
            // fallback for types we can't resolve
            cursor.evaluate_as_int().ok_or_else(|| {
                LoweringError::UnsupportedExpr(
                    "sizeof in constant initializer could not be evaluated".to_string(),
                )
            })
        }
        CursorKind::BinaryOperator | CursorKind::ConditionalOperator => {
            cursor.evaluate_as_int().ok_or_else(|| {
                LoweringError::UnsupportedExpr(format!(
                    "constant expression (kind {}) is not a compile-time integer constant",
                    cursor.kind()
                ))
            })
        }
        CursorKind::CharacterLiteral => cursor.evaluate_as_int().ok_or_else(|| {
            LoweringError::UnsupportedExpr("character literal could not be evaluated".to_string())
        }),
        // CStyleCastExpr, example ((void*)0) for NULL; unwrap to child
        CursorKind::CStyleCastExpr => {
            // try direct evaluation first (works for numeric casts)
            if let Some(val) = cursor.evaluate_as_int() {
                return Ok(val);
            }
            // unwrap: evaluate the cast operand (e.g. the 0 inside (void*)0)
            let mut children = cursor.children();
            let all_children = children.collect_direct();
            let first = all_children.first().ok_or_else(|| {
                LoweringError::UnsupportedExpr(
                    "C-style cast in constant initializer has no operand".to_string(),
                )
            })?;
            eval_const_int(first, ctx)
        }
        // InitListExpr: for scalar initializers like `{0}` or `{{0}}`, unwrap and evaluate.
        CursorKind::InitListExpr => {
            let mut children = cursor.children();
            let all_children = children.collect_direct();
            if let Some(first) = all_children.first() {
                eval_const_int(first, ctx)
            } else {
                // Empty InitListExpr: zero-init
                Ok(0)
            }
        }
        _ => Err(LoweringError::UnsupportedExpr(format!(
            "constant initializer kind {} is not supported",
            cursor.kind()
        ))),
    }
}
