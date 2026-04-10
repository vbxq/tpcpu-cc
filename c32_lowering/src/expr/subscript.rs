//! array subscript lowering

use super::{materialize_rvalue, ExprValue, TMP_ARR_ELEM};
use crate::context::FunctionContext;
use crate::errors::{LoweringError, LoweringResult};
use c32_ir::{Inst, Value};
use c32_ir_base::Type;

/// lower an array subscript expression (e.g., `arr[i]`)
///
/// this support:
/// - array variable indexing: `arr[i]`
/// - pointer indexing: `ptr[i]`
/// - integer index
/// - multidimensional arrays: `a[i][j]`
pub fn lower_array_subscript(
    base_cursor: &c32_frontend_clang::clang::ClangCursor,
    index_cursor: &c32_frontend_clang::clang::ClangCursor,
    ctx: &mut FunctionContext,
) -> LoweringResult<ExprValue> {
    // lower both children first, then choose the array/pointer side as the base.
    // clang's child order is not stable enough to trust blindly here.
    let first_val = crate::stmt::lower_expr(base_cursor, ctx)?;
    let second_val = crate::stmt::lower_expr(index_cursor, ctx)?;

    let first_is_base = matches!(first_val.ty(), Type::Array(_, _) | Type::Ptr(_));
    let second_is_base = matches!(second_val.ty(), Type::Array(_, _) | Type::Ptr(_));

    let (base_val, index_val) = if first_is_base && second_val.ty().is_integer() {
        (first_val, second_val)
    } else if second_is_base && first_val.ty().is_integer() {
        (second_val, first_val)
    } else {
        return Err(LoweringError::TypeMismatch(
            "subscripted value is not an array or pointer".to_string(),
        ));
    };

    // determine element type
    let element_ty = match base_val.ty() {
        Type::Array(inner, _) => inner.as_ref().clone(),
        Type::Ptr(inner) => inner.as_ref().clone(),
        _ => {
            return Err(LoweringError::UnsupportedExpr(
                "array subscript requires array or pointer type".to_string(),
            ))
        }
    };

    // Ensure index is integer
    if !index_val.ty().is_integer() {
        return Err(LoweringError::TypeMismatch(
            "array subscript is not an integer".to_string(),
        ));
    }

    let base_val = super::literal::decay_if_array(base_val, ctx)?;
    let base_val = materialize_rvalue(base_val, ctx)?;
    let base_addr = base_val.into_raw();
    let index = materialize_rvalue(index_val, ctx)?.into_raw();

    // allocate temporary for element pointer
    let elem_ptr_local = ctx.alloc_local(TMP_ARR_ELEM, Type::Ptr(Box::new(element_ty.clone())));
    let gep_inst = Inst::Gep {
        result: elem_ptr_local,
        elem_ty: element_ty.clone(),
        base: base_addr,
        index,
    };
    ctx.add_inst(gep_inst);
    // return rvvalue (address of element) so that caller can decide to load or store
    Ok(ExprValue::LValue(element_ty, Value::Local(elem_ptr_local)))
}
