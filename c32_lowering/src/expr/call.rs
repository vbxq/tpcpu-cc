//! direct function call lowering

use super::{lower_cast, materialize_rvalue, ExprValue, TMP_CALL};
use crate::context::FunctionContext;
use crate::errors::{LoweringError, LoweringResult};
use c32_ir::{Const, Inst, Value};
use c32_ir_base::Type;

/// lower a function call expression
///
/// supports :
/// - direct calls to locally defined and extern functions
/// - scalar and pointer arguments
/// - struct by-value arguments (S1: passed as pointer, callee copies)
/// - struct by-value return (S1: hidden sret pointer, callee writes to it)
pub fn lower_call(
    func_name: &str,
    arg_cursors: Vec<c32_frontend_clang::clang::ClangCursor>,
    ctx: &mut FunctionContext,
) -> LoweringResult<ExprValue> {
    const MAX_ARGS: usize = 16;

    if arg_cursors.len() > MAX_ARGS {
        return Err(LoweringError::UnsupportedExpr(format!(
            "too many arguments to function '{}'; maximum is {}",
            func_name, MAX_ARGS
        )));
    }

    let is_variadic = ctx.tu.is_variadic_function(func_name);

    // look up the original C-level signature (before ABI transformation)
    let (orig_param_types, orig_ret_ty) = ctx.get_func_signature(func_name).ok_or_else(|| {
        LoweringError::NotFound(format!(
            "implicit declaration of function '{}'; did you forward-declare it?",
            func_name
        ))
    })?;

    let returns_struct = matches!(&orig_ret_ty, Type::Struct(_));

    // build argument list
    let mut args: Vec<Value> = Vec::new();

    // if struct return: allocate temp and prepend sret pointer
    let sret_temp = if returns_struct {
        let temp = ctx.alloc_local("__sret_tmp", orig_ret_ty.clone());
        let temp_addr = ctx.alloc_local("__sret_addr", Type::Ptr(Box::new(orig_ret_ty.clone())));
        ctx.add_inst(Inst::AddrOf {
            result: temp_addr,
            ty: orig_ret_ty.clone(),
            local: temp,
        });
        args.push(Value::Local(temp_addr));
        Some(temp)
    } else {
        None
    };

    // validate argument count: non-variadic must match exactly, variadic must have >= fixed count
    if !is_variadic && arg_cursors.len() != orig_param_types.len() {
        return Err(LoweringError::UnsupportedExpr(format!(
            "function '{}' expects {} arguments, got {}",
            func_name,
            orig_param_types.len(),
            arg_cursors.len()
        )));
    }

    if is_variadic && arg_cursors.len() < orig_param_types.len() {
        return Err(LoweringError::UnsupportedExpr(format!(
            "variadic function '{}' requires at least {} fixed arguments, got {}",
            func_name,
            orig_param_types.len(),
            arg_cursors.len()
        )));
    }

    // lower each argument
    for (i, arg_cursor) in arg_cursors.iter().enumerate() {
        let orig_param_ty = orig_param_types.get(i);
        let is_struct_param = orig_param_ty.map_or(false, |t| matches!(t, Type::Struct(_)));

        if is_struct_param {
            // struct by-value param: pass address of the struct, not its value, the callee will copy from this address at entry.
            let arg_val = crate::stmt::lower_expr(arg_cursor, ctx)?;
            let arg_val = super::literal::decay_if_array(arg_val, ctx)?;
            if arg_val.is_lvalue() { // the arg should be an lvalue (struct variable), get its adress.
                let struct_ty = arg_val.ty().clone();
                let addr = arg_val.into_raw();
                // addr is already the address of the struct (lvalue semantics) but... we need to make it a proper pointer value
                match addr { // if it's a Local (stack address), emit AddrOf
                    Value::Local(local_id) => {
                        let local_ty = ctx.get_local_type(local_id);
                        if local_ty
                            .as_ref()
                            .map_or(false, |t| matches!(t, Type::Struct(_)))
                        {
                            // it's a struct local, AddrOf gives its stack address
                            let addr_local =
                                ctx.alloc_local("__byval_arg", Type::Ptr(Box::new(struct_ty)));
                            ctx.add_inst(Inst::AddrOf {
                                result: addr_local,
                                ty: local_ty.unwrap(),
                                local: local_id,
                            });
                            args.push(Value::Local(addr_local));
                        } else {
                            // it's already a pointer (from example from a previous load)
                            args.push(Value::Local(local_id));
                        }
                    }
                    other => {
                        // global ref or other, use as-is (because it's an address)
                        args.push(other);
                    }
                }
            } else {
                // RARE !!
                // struct rvalue ((from another struct-returning call)
                // the value is already in a temp local (from sret)
                let val = arg_val.into_raw();
                if let Value::Local(local_id) = val {
                    let struct_ty = orig_param_ty.unwrap().clone();
                    let addr_local =
                        ctx.alloc_local("__byval_arg", Type::Ptr(Box::new(struct_ty.clone())));
                    ctx.add_inst(Inst::AddrOf {
                        result: addr_local,
                        ty: struct_ty,
                        local: local_id,
                    });
                    args.push(Value::Local(addr_local));
                } else {
                    return Err(LoweringError::UnsupportedExpr(
                        "struct by-value argument must be addressable".to_string(),
                    ));
                }
            }
        } else {
            // normal scalar/pointer argument
            let arg_val = crate::stmt::lower_expr(arg_cursor, ctx)?;
            let arg_val = super::literal::decay_if_array(arg_val, ctx)?;
            let arg_val = materialize_rvalue(arg_val, ctx)?;
            let arg_val = if let Some(param_ty) = orig_param_ty {
                lower_cast(arg_val, param_ty, ctx)?
            } else {
                arg_val
            };
            args.push(arg_val.into_raw());
        }
    }

    // emit call here
    if returns_struct {
        // struct return: the ABI-level call is void (result written to sret)
        let inst = Inst::CallVoid {
            func_name: func_name.to_string(),
            args,
        };
        ctx.add_inst(inst);
        // return the sret temp as an lvalue, the result is at temp's address
        let temp = sret_temp.unwrap();
        Ok(ExprValue::LValue(orig_ret_ty, Value::Local(temp)))
    } else if orig_ret_ty == Type::Void {
        let inst = Inst::CallVoid {
            func_name: func_name.to_string(),
            args,
        };
        ctx.add_inst(inst);
        Ok(ExprValue::Value(Type::Void, Value::Const(Const::Int(0))))
    } else {
        let result_local = ctx.alloc_local(TMP_CALL, orig_ret_ty.clone());
        let inst = Inst::Call {
            result: result_local,
            ret_ty: orig_ret_ty.clone(),
            func_name: func_name.to_string(),
            args,
        };
        ctx.add_inst(inst);
        Ok(ExprValue::Value(orig_ret_ty, Value::Local(result_local)))
    }
}
