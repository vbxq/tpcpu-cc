//! size/layout helpers for lowering.

use crate::context::{ConstEvalContext, FunctionContext};
use crate::errors::{LoweringError, LoweringResult};
use c32_frontend_clang::clang::ClangCursor;
use c32_ir::{Const, Inst, Value};
use c32_ir_base::Type;
use std::convert::TryFrom;

// Re-export eval_const_int from const_eval so existing callers using
// crate::size::eval_const_int still work.
pub(crate) use crate::const_eval::eval_const_int;

/// get the size in bytes of a type without requiring context.
/// works for all non-struct types. Structs require context for layout.
pub fn type_size_bytes(ty: &Type) -> LoweringResult<u32> {
    match ty {
        Type::Void => Err(LoweringError::UnsupportedType(
            "sizeof(void) is not supported".to_string(),
        )),
        Type::I8 | Type::U8 => Ok(1),
        Type::I16 | Type::U16 => Ok(2),
        Type::I32 | Type::U32 | Type::F32 | Type::Ptr(_) | Type::FnPtr { .. } => Ok(4),
        Type::Array(inner, n) => {
            let elem_size = type_size_bytes(inner)?;
            let total = (elem_size as u64).checked_mul(*n).ok_or_else(|| {
                LoweringError::UnsupportedType(format!("array size overflows for type {:?}", ty))
            })?;
            u32::try_from(total).map_err(|_| {
                LoweringError::UnsupportedType(format!(
                    "array size overflows u32 for type {:?}",
                    ty
                ))
            })
        }
        Type::Struct(name) => Err(LoweringError::UnsupportedType(format!(
            "struct '{}' size requires context; use type_size() instead",
            name
        ))),
    }
}

pub(crate) fn type_size(ty: &Type, ctx: &FunctionContext) -> LoweringResult<u32> {
    match ty {
        Type::Void => Err(LoweringError::UnsupportedType(
            "sizeof(void) is not supported".to_string(),
        )),
        Type::I8 | Type::U8 => Ok(1),
        Type::I16 | Type::U16 => Ok(2),
        Type::I32 | Type::U32 | Type::F32 | Type::Ptr(_) | Type::FnPtr { .. } => Ok(4),
        Type::Array(inner, n) => {
            let elem_size = type_size(inner, ctx)?;
            let total = (elem_size as u64).checked_mul(*n).ok_or_else(|| {
                LoweringError::UnsupportedType(format!(
                    "array size overflows u64 for type {:?}",
                    ty
                ))
            })?;
            u32::try_from(total).map_err(|_| {
                LoweringError::UnsupportedType(format!(
                    "array size overflows u32 for type {:?}",
                    ty
                ))
            })
        }
        Type::Struct(name) => {
            let def = ctx.find_struct(name).ok_or_else(|| {
                LoweringError::NotFound(format!("struct definition not found: {}", name))
            })?;
            Ok(def.size)
        }
    }
}

fn operand_type_from_cursor(cursor: &ClangCursor) -> LoweringResult<Type> {
    let type_spelling = cursor.type_spelling().ok_or_else(|| {
        LoweringError::UnsupportedExpr("sizeof operand is missing type information".to_string())
    })?;

    crate::types::clang_type_to_c32(&type_spelling)
}

/// lower `sizeof(...)` into a constant result without evaluating the operand
///
/// we must compute sizes using TPCPU target sizes (32-bit pointers = 4 bytes),
/// AND NOT the host sizes from libclang's evaluate API (which would give 8 for pointers on a 64-bit host) !!!
/// So we prefer our own type resolution first, and only fall back to evaluate_as_int for types we can't resolve ourselves.
/// NOTE: forced use -m32 now
pub fn lower_sizeof(
    cursor: &ClangCursor,
    ctx: &mut FunctionContext,
) -> LoweringResult<crate::expr::ExprValue> {
    // tokenization first: extract type name from sizeof(type) tokens
    // most accurate: captures the full type including pointer stars, which libclang's AST child may not expose
    // (TypeRef gives the base type, not the pointer type for sizeof(T *)).
    {
        let tokens = cursor.all_tokens();
        if tokens.len() >= 3 && tokens[0] == "sizeof" && tokens[1] == "(" {
            let end = tokens.len() - 1;
            if tokens[end] == ")" {
                let type_str = tokens[2..end].join(" ");
                if let Ok(operand_ty) = crate::types::clang_type_to_c32(&type_str) {
                    if let Ok(size) = type_size(&operand_ty, ctx) {
                        return emit_sizeof_const(size as i64, ctx);
                    }
                }
            }
        }
    }

    let mut children = cursor.children();
    let all_children = children.collect_direct();

    if all_children.len() > 1 {
        return Err(LoweringError::UnsupportedExpr(format!(
            "sizeof operand form not supported for cursor kind {}",
            cursor.kind()
        )));
    }

    // fallback: try child AST type (works for simple non-pointer types).
    if all_children.len() == 1 {
        let operand_cursor = all_children.first().expect("checked len == 1");
        if let Ok(operand_ty) = operand_type_from_cursor(operand_cursor) {
            let size = type_size(&operand_ty, ctx)?;
            return emit_sizeof_const(size as i64, ctx);
        }
    }

    // fallback: use libclang's evaluate API.
    // NOTE: This may give host-platform sizes for pointer types, but it's better than failing...
    // fallback for types we cannot resolve directly (e.g., sizeof(long long))
    if let Some(size_val) = cursor.evaluate_as_int() {
        return emit_sizeof_const(size_val, ctx);
    }

    Err(LoweringError::UnsupportedExpr(
        "sizeof operand could not be determined from AST".to_string(),
    ))
}

fn emit_sizeof_const(
    size: i64,
    ctx: &mut FunctionContext,
) -> LoweringResult<crate::expr::ExprValue> {
    let result_local = ctx.alloc_local("_sizeof", Type::U32);
    ctx.add_inst(Inst::Const {
        result: result_local,
        ty: Type::U32,
        value: Value::Const(Const::Int(size)),
    });
    Ok(crate::expr::ExprValue::Value(
        Type::U32,
        Value::Local(result_local),
    ))
}

// arget-aware sizeof for compile-time constant evaluation
// these functions compute sizeof using TPCPU target sizes (32-bit pointers = 4), not host sizes.
// they are generic over ConstEvalContext so both globals and
// static locals can use them.
/// Compute sizeof using TPCPU target sizes.
pub(crate) fn target_sizeof(ty: &Type, ctx: &dyn ConstEvalContext) -> LoweringResult<u32> {
    match ty {
        Type::Void => Err(LoweringError::UnsupportedType(
            "sizeof(void) is not supported".to_string(),
        )),
        Type::I8 | Type::U8 => Ok(1),
        Type::I16 | Type::U16 => Ok(2),
        Type::I32 | Type::U32 | Type::F32 | Type::Ptr(_) | Type::FnPtr { .. } => Ok(4),
        Type::Array(inner, n) => {
            let elem_size = target_sizeof(inner, ctx)?;
            Ok(elem_size * (*n as u32))
        }
        Type::Struct(name) => {
            let def = ctx.find_struct(name).ok_or_else(|| {
                LoweringError::NotFound(format!("struct '{}' not found for sizeof", name))
            })?;
            Ok(def.size)
        }
    }
}

/// Try to resolve sizeof from tokens (captures full type including pointer stars).
pub(crate) fn try_target_sizeof_from_tokens(
    cursor: &ClangCursor,
    ctx: &dyn ConstEvalContext,
) -> Option<i64> {
    let tokens = cursor.all_tokens();
    if tokens.len() < 3 || tokens[0] != "sizeof" || tokens[1] != "(" {
        return None;
    }
    let end = tokens.len() - 1;
    if tokens[end] != ")" {
        return None;
    }
    let type_str = tokens[2..end].join(" ");
    let ty = crate::types::clang_type_to_c32(&type_str).ok()?;
    target_sizeof(&ty, ctx).ok().map(|s| s as i64)
}

/// Try to resolve sizeof from a child cursor's type spelling.
pub(crate) fn try_target_sizeof_from_child(
    cursor: &ClangCursor,
    ctx: &dyn ConstEvalContext,
) -> Option<i64> {
    let type_spelling = cursor.type_spelling()?;
    let ty = crate::types::clang_type_to_c32(&type_spelling).ok()?;
    target_sizeof(&ty, ctx).ok().map(|s| s as i64)
}
