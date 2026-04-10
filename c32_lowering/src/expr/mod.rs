//! expression lowering
//!
//! split into sub-modules for maintainability:
//! - literal: string/integer/variable references, array decay
//! - binop: binary operators and comparisons
//! - unaryop: unary operators
//! - cast: type casts
//! - assign: assignment lowering
//! - compound_assign: compound assignment (+=, -=, etc.)
//! - incdec: pre/post increment/decrement
//! - pointer_arith: pointer arithmetic
//! - logical: short-circuit && and ||
//! - subscript: array subscript
//! - call: direct and indirect function calls
//! - member: struct member access

mod assign;
mod binop;
mod call;
mod call_indirect;
mod cast;
mod comparison;
mod compound_assign;
mod float_ops;
mod incdec;
mod literal;
mod logical;
mod member;
mod pointer_arith;
mod subscript;
mod unaryop;

use crate::context::FunctionContext;
use crate::errors::LoweringResult;
use c32_ir::{Inst, Value};
use c32_ir_base::Type;

// ~~~~~~~~~~~~~ INTERNAL TEMPORARY NAMES ~~~~~~~~~~~~~~~~
//
// named constants for compiler-generated temporary locals
// these names are never visible to the user, they exist only in the IR for debugging/printing.
pub(super) const TMP_LOAD: &str = "_load";
pub(super) const TMP_BINOP: &str = "_binop";
pub(super) const TMP_CMP: &str = "_cmp";
pub(super) const TMP_NEG: &str = "_neg";
pub(super) const TMP_NOT: &str = "_not";
pub(super) const TMP_BNOT: &str = "_bnot";
pub(super) const TMP_CAST: &str = "_cast";
pub(super) const TMP_CAST_WIDE: &str = "_cast_w";
pub(super) const TMP_COMPOUND: &str = "_compound";
pub(super) const TMP_COMPOUND_CUR: &str = "_compound_cur";
pub(super) const TMP_COMPOUND_TRUNC: &str = "_compound_trunc";
pub(super) const TMP_INCDEC: &str = "_incdec";
pub(super) const TMP_INCDEC_CUR: &str = "_incdec_cur";
pub(super) const TMP_INCDEC_TRUNC: &str = "_incdec_trunc";
pub(super) const TMP_POSTINC_OLD: &str = "_postinc_old";
pub(super) const TMP_POSTINC_NEW: &str = "_postinc_new";
pub(super) const TMP_POSTINC_TRUNC: &str = "_postinc_trunc";
pub(super) const TMP_AND: &str = "_and";
pub(super) const TMP_AND_RHS: &str = "_and_rhs_bool";
pub(super) const TMP_OR: &str = "_or";
pub(super) const TMP_OR_RHS: &str = "_or_rhs_bool";
pub(super) const TMP_CALL: &str = "_call";
pub(super) const TMP_ICALL: &str = "_icall";
pub(super) const TMP_ICALL_VOID: &str = "_icall_void";
pub(super) const TMP_DECAY: &str = "_decay_ptr";
pub(super) const TMP_ARR_ELEM: &str = "_arr_elem";
pub(super) const TMP_PTR_ADD: &str = "_ptr_add";
pub(super) const TMP_PTR_SUB: &str = "_ptr_sub";
pub(super) const TMP_PTR_DIFF_BYTES: &str = "_ptr_diff_bytes";
pub(super) const TMP_PTR_DIFF: &str = "_ptr_diff";
pub(super) const TMP_NEG_IDX: &str = "_neg_idx";
pub(super) const TMP_PTR_INCDEC: &str = "_ptr_incdec";
pub(super) const TMP_PTR_POSTINC_OLD: &str = "_ptr_postinc_old";

#[derive(Debug)]
pub enum ExprValue {
    Value(Type, Value),
    LValue(Type, Value),
}

impl ExprValue {
    pub fn ty(&self) -> &Type {
        match self {
            ExprValue::Value(ty, _) | ExprValue::LValue(ty, _) => ty,
        }
    }

    /// extract the raw IR Value from this expression.
    ///
    /// for `Value(_, v)`: returns v (the computed value).
    /// for `LValue(_, addr)`: returns addr (the address and not a load)
    ///
    /// README: this does not insert a load for lvalues. though if you need the *value at the address*, call `materialize_rvalue()` first, you'd like this method if you want :
    /// - The address of an lvalue (for Store, AddrOf, GEP)
    /// - The raw value of a computed expression
    pub fn into_raw(self) -> Value {
        match self {
            ExprValue::Value(_, v) => v,
            ExprValue::LValue(_ty, addr) => addr,
        }
    }

    pub fn is_lvalue(&self) -> bool {
        matches!(self, ExprValue::LValue(..))
    }
}

/// convert an expression to an rvalue, inserting a load when needed
pub(crate) fn materialize_rvalue(
    expr: ExprValue,
    ctx: &mut FunctionContext,
) -> LoweringResult<ExprValue> {
    match expr {
        ExprValue::Value(_, _) => Ok(expr),
        ExprValue::LValue(ty, addr) => {
            let result_local = ctx.alloc_local(TMP_LOAD, ty.clone());
            ctx.add_inst(Inst::Load {
                result: result_local,
                ty: ty.clone(),
                ptr: addr,
            });
            Ok(ExprValue::Value(ty, Value::Local(result_local)))
        }
    }
}

/// given a Value that refers to a struct (either a struct local or a pointer), produce a Value that is a pointer to that struct's memory
/// if the value is a Local of struct type, emit AddrOf, otherwise return as-is
pub fn emit_struct_addr(val: Value, struct_ty: &Type, ctx: &mut FunctionContext) -> Value {
    if let Value::Local(id) = val {
        let local_ty = ctx.get_local_type(id);
        if local_ty
            .as_ref()
            .map_or(false, |t| matches!(t, Type::Struct(_)))
        {
            let addr = ctx.alloc_local("__struct_addr", Type::Ptr(Box::new(struct_ty.clone())));
            ctx.add_inst(Inst::AddrOf {
                result: addr,
                ty: struct_ty.clone(),
                local: id,
            });
            return Value::Local(addr);
        }
    }
    val
}

// Re-export all public items so `crate::expr::X` paths continue to work.
pub use assign::lower_assignment;
pub use binop::{is_comparison_op, is_logical_op, lower_binop, lower_comparison};
pub use call::lower_call;
pub use call_indirect::lower_call_indirect;
pub use cast::lower_cast;
pub use compound_assign::lower_compound_assignment;
pub use incdec::{lower_post_inc_dec, lower_pre_inc_dec};
pub use float_ops::lower_float_neg;
pub use literal::{decay_if_array, lower_float_literal, lower_integer_literal, lower_string_literal_ref, lower_var_ref};
pub use logical::{lower_logical_and, lower_logical_or};
pub use member::{lower_member_ref_from_cursors, lower_member_ref_from_name};
pub use subscript::lower_array_subscript;
pub use unaryop::lower_unaryop;
