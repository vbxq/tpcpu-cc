//! literal and variable reference lowering

use super::{ExprValue, TMP_DECAY};
use crate::context::FunctionContext;
use crate::errors::{LoweringError, LoweringResult};
use c32_ir::{Const, Inst, Value};
use c32_ir_base::Type;

/// Lower a reference to a string literal global, the string data has already been registered; this returns a pointer to it
pub fn lower_string_literal_ref(label: &str) -> LoweringResult<ExprValue> {
    Ok(ExprValue::Value(
        Type::Ptr(Box::new(Type::I8)),
        Value::Const(Const::GlobalRef(label.to_string())),
    ))
}

pub fn lower_integer_literal(value: i64, expected_ty: Option<&Type>) -> LoweringResult<ExprValue> {
    let ty = match expected_ty {
        Some(t) => t.clone(),
        None => Type::I32,
    };
    Ok(ExprValue::Value(ty, Value::Const(Const::Int(value))))
}

pub fn lower_float_literal(value: f64, expected_ty: Option<&Type>) -> LoweringResult<ExprValue> {
    let f = value as f32;
    let bits = f.to_bits();
    let ty = match expected_ty {
        Some(t) if *t == Type::F32 => Type::F32,
        _ => Type::F32,
    };
    Ok(ExprValue::Value(ty, Value::Const(Const::F32Bits(bits))))
}

pub fn lower_var_ref(name: &str, ctx: &FunctionContext) -> LoweringResult<ExprValue> {
    // check static local aliases first (before regular locals, since the static local should not be a stack slot)
    if let Some((mangled_name, ty)) = ctx.find_static_local(name) {
        return Ok(ExprValue::LValue(
            ty.clone(),
            Value::Const(Const::GlobalRef(mangled_name.clone())),
        ));
    }
    if let Some(local_id) = ctx.get_local(name) {
        let ty = ctx.get_local_type(local_id).ok_or_else(|| {
            LoweringError::Internal(format!(
                "variable '{}' (local {:?}) has no type (internal compiler error)",
                name, local_id
            ))
        })?;
        Ok(ExprValue::LValue(ty, Value::Local(local_id)))
    } else if let Some(ty) = ctx.find_global_type(name) {
        Ok(ExprValue::LValue(
            ty,
            Value::Const(Const::GlobalRef(name.to_string())),
        ))
    } else if let Some(enum_value) = ctx.get_enum_constant(name) {
        // enum constant reference: emit the integer value directly
        Ok(ExprValue::Value(
            Type::I32,
            Value::Const(Const::Int(enum_value)),
        ))
    } else if let Some(fnptr_ty) = ctx.get_func_as_fnptr_type(name) {
        // function-to-pointer decay: a function name used as a value decays to a function pointer (its address = the function label).
        Ok(ExprValue::Value(
            fnptr_ty,
            Value::Const(Const::GlobalRef(name.to_string())),
        ))
    } else {
        Err(LoweringError::NotFound(format!(
            "variable not found: {}",
            name
        )))
    }
}

/// if the expression is an array lvalue, decay it to a pointer to the first element.
/// otherwise, return the expression unchanged
pub fn decay_if_array(expr: ExprValue, ctx: &mut FunctionContext) -> LoweringResult<ExprValue> {
    match expr {
        ExprValue::LValue(Type::Array(inner, _), addr) => {
            // array decay: array -> pointer to first element
            let ptr_ty = Type::Ptr(inner.clone());
            let elem_ptr_local = ctx.alloc_local(TMP_DECAY, ptr_ty.clone());
            let gep_inst = Inst::Gep {
                result: elem_ptr_local,
                elem_ty: *inner,
                base: addr,
                index: Value::Const(Const::Int(0)),
            };
            ctx.add_inst(gep_inst);
            Ok(ExprValue::Value(ptr_ty, Value::Local(elem_ptr_local)))
        }
        _ => Ok(expr),
    }
}
