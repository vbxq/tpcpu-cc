//! indrect function call lowering through function pointers

use super::{lower_cast, materialize_rvalue, ExprValue, TMP_ICALL, TMP_ICALL_VOID};
use crate::context::FunctionContext;
use crate::errors::{LoweringError, LoweringResult};
use c32_ir::{Const, Inst, Value};
use c32_ir_base::Type;

/// lower an indirect function call through a function pointer. the callee is a Value (loaded from a function pointer variable)
/// The FnPtr type carries the signature for type-checking
pub fn lower_call_indirect(
    fn_ptr_val: Value,
    fn_ptr_ty: &Type,
    arg_cursors: Vec<c32_frontend_clang::clang::ClangCursor>,
    ctx: &mut FunctionContext,
) -> LoweringResult<ExprValue> {
    const MAX_ARGS: usize = 8;

    let (param_types, ret_ty) = match fn_ptr_ty {
        Type::FnPtr { params, ret } => (params.clone(), ret.as_ref().clone()),
        _ => {
            return Err(LoweringError::TypeMismatch(
                "called object is not a function pointer".to_string(),
            ))
        }
    };

    if arg_cursors.len() > MAX_ARGS {
        return Err(LoweringError::UnsupportedExpr(format!(
            "indirect call has too many arguments (max {})",
            MAX_ARGS
        )));
    }

    if arg_cursors.len() != param_types.len() {
        return Err(LoweringError::TypeMismatch(format!(
            "too {} arguments to function call: expected {}, have {}",
            if arg_cursors.len() > param_types.len() { "many" } else { "few" },
            param_types.len(),
            arg_cursors.len()
        )));
    }

    let returns_struct = matches!(&ret_ty, Type::Struct(_));

    // build argument list
    let mut args: Vec<Value> = Vec::new();

    // if struct return: allocate temp and prepend sret pointer
    let sret_temp = if returns_struct {
        let temp = ctx.alloc_local("__icall_sret_tmp", ret_ty.clone());
        let temp_addr = ctx.alloc_local("__icall_sret_addr", Type::Ptr(Box::new(ret_ty.clone())));
        ctx.add_inst(Inst::AddrOf {
            result: temp_addr,
            ty: ret_ty.clone(),
            local: temp,
        });
        args.push(Value::Local(temp_addr));
        Some(temp)
    } else {
        None
    };

    // lower each argument, mirror lower_call's struct param handling
    for (i, arg_cursor) in arg_cursors.iter().enumerate() {
        let is_struct_param = param_types
            .get(i)
            .map_or(false, |t| matches!(t, Type::Struct(_)));

        if is_struct_param {
            // struct by-value param: pass address of the struct
            let arg_val = crate::stmt::lower_expr(arg_cursor, ctx)?;
            let arg_val = super::literal::decay_if_array(arg_val, ctx)?;
            if arg_val.is_lvalue() {
                let struct_ty = arg_val.ty().clone();
                let addr = arg_val.into_raw();
                match addr {
                    Value::Local(local_id) => {
                        let local_ty = ctx.get_local_type(local_id);
                        if local_ty
                            .as_ref()
                            .map_or(false, |t| matches!(t, Type::Struct(_)))
                        {
                            let addr_local =
                                ctx.alloc_local("__icall_byval", Type::Ptr(Box::new(struct_ty)));
                            ctx.add_inst(Inst::AddrOf {
                                result: addr_local,
                                ty: local_ty.unwrap(),
                                local: local_id,
                            });
                            args.push(Value::Local(addr_local));
                        } else {
                            args.push(Value::Local(local_id));
                        }
                    }
                    other => args.push(other),
                }
            } else {
                // struct rvalue (for example from another struct-returning call)
                let val = arg_val.into_raw();
                if let Value::Local(local_id) = val {
                    let struct_ty = param_types[i].clone();
                    let addr_local =
                        ctx.alloc_local("__icall_byval", Type::Ptr(Box::new(struct_ty.clone())));
                    ctx.add_inst(Inst::AddrOf {
                        result: addr_local,
                        ty: struct_ty,
                        local: local_id,
                    });
                    args.push(Value::Local(addr_local));
                } else {
                    return Err(LoweringError::UnsupportedExpr(
                        "struct by-value argument to indirect call must be addressable".to_string(),
                    ));
                }
            }
        } else {
            let arg_val = crate::stmt::lower_expr(arg_cursor, ctx)?;
            let arg_val = super::literal::decay_if_array(arg_val, ctx)?;
            let arg_val = materialize_rvalue(arg_val, ctx)?;
            let arg_val = lower_cast(arg_val, &param_types[i], ctx)?;
            args.push(arg_val.into_raw());
        }
    }

    if returns_struct {
        let result_local = ctx.alloc_local(TMP_ICALL_VOID, Type::I32);
        let inst = Inst::CallIndirect {
            result: result_local,
            ret_ty: Type::Void,
            fn_ptr: fn_ptr_val,
            args,
        };
        ctx.add_inst(inst);
        let temp = sret_temp.unwrap();
        Ok(ExprValue::LValue(ret_ty, Value::Local(temp)))
    } else if ret_ty == Type::Void {
        let result_local = ctx.alloc_local(TMP_ICALL_VOID, Type::I32);
        let inst = Inst::CallIndirect {
            result: result_local,
            ret_ty: Type::Void,
            fn_ptr: fn_ptr_val,
            args,
        };
        ctx.add_inst(inst);
        Ok(ExprValue::Value(Type::Void, Value::Const(Const::Int(0))))
    } else {
        let result_local = ctx.alloc_local(TMP_ICALL, ret_ty.clone());
        let inst = Inst::CallIndirect {
            result: result_local,
            ret_ty: ret_ty.clone(),
            fn_ptr: fn_ptr_val,
            args,
        };
        ctx.add_inst(inst);
        Ok(ExprValue::Value(ret_ty, Value::Local(result_local)))
    }
}
