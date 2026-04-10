//! function lowering

use crate::context::{FunctionContext, LoweringContext, TUContext};
use crate::errors::{LoweringResult, ResultExt};
use crate::function_body::{collect_function_labels, lower_function_body};
use c32_frontend_clang::clang::ClangCursor;
use c32_ir::{FuncId, Function, Inst, Value};
use c32_ir_base::Type;

/// adjust a C function parameter type for ABI lowering
/// - narrow integers promote to I32
/// - array parameters decay to pointers to their first element
fn adjust_param_type(ty: Type) -> Type {
    match ty {
        Type::I8 | Type::I16 | Type::U8 | Type::U16 => Type::I32,
        Type::Array(inner, _) => Type::Ptr(inner),
        other => other,
    }
}

pub fn lower_function_from_cursor(
    name: &str,
    cursor: &ClangCursor,
    ctx: &mut LoweringContext,
    tu: &TUContext,
) -> LoweringResult<(Function, Vec<(String, Vec<u8>)>, Vec<c32_ir::Global>)> {
    let type_spelling = cursor.type_spelling().ok_or_else(|| {
        crate::errors::LoweringError::UnsupportedType(format!(
            "function '{}' has no type spelling from Clang",
            name
        ))
    })?;
    let params = cursor.function_params();

    let ret_ty = crate::types::get_return_type_ctx(&type_spelling, &tu.typedef_map).map_err(|e| {
        crate::errors::LoweringError::UnsupportedType(format!(
            "function '{}' return type: {}",
            name, e
        ))
    })?;

    // promote narrow return types to I32 (C integer promotion rules).
    // On TPCPU's 32-bit stack machine, all return values occupy 4-byte slots.
    let ret_ty = match ret_ty {
        Type::I8 | Type::I16 | Type::U8 | Type::U16 => Type::I32,
        other => other,
    };

    // validate return type, allow any 32-bit scalar, void, or struct (by-value via sret)
    match ret_ty {
        Type::I32 | Type::U32 | Type::F32 | Type::Ptr(_) | Type::Void | Type::Struct(_) | Type::FnPtr { .. } => {}
        _ => {
            return Err(crate::errors::LoweringError::UnsupportedType(format!(
                "function '{}' has unsupported return type: {:?} (must be int, unsigned, pointer, void, or struct)",
                name, ret_ty
            )))
        }
    }

    // original C-level parameter types (may contain Struct types)
    let orig_param_types: Vec<Type> = params
        .iter()
        .map(|(ty_spelling, _)| {
            let ty = crate::types::clang_type_to_c32_ctx(ty_spelling, &tu.typedef_map).map_err(|e| {
                crate::errors::LoweringError::UnsupportedType(format!(
                    "function '{}' parameter type '{}': {}",
                    name, ty_spelling, e
                ))
            })?;
            Ok(adjust_param_type(ty))
        })
        .collect::<LoweringResult<Vec<_>>>()?;

    let orig_param_names: Vec<Option<String>> =
        params.iter().map(|(_, name)| name.clone()).collect();

    // ABI: struct by-value transformation
    // Detect struct params and struct return type. Transform at the IR level:
    // - struct return -> hidden sret ptr param (first), ret_ty becomes Void
    // - struct params -> ptr<struct> params (callee copies at entry)
    // The original C-level types are registered in the context so call sites can detect when transformation is needed.
    let has_sret = matches!(&ret_ty, Type::Struct(_));
    let sret_struct_ty = if has_sret { Some(ret_ty.clone()) } else { None };

    // build IR-level (ABI-transformed) param types and names.
    let mut ir_param_types: Vec<Type> = Vec::new();
    let mut ir_param_names: Vec<Option<String>> = Vec::new();
    // track which original params are byval structs: (ir_param_index, struct_type)
    let mut byval_params: Vec<(usize, Type)> = Vec::new();

    if has_sret {
        ir_param_types.push(Type::Ptr(Box::new(ret_ty.clone())));
        ir_param_names.push(Some("__sret".to_string()));
    }

    for (i, ty) in orig_param_types.iter().enumerate() {
        if let Type::Struct(_) = ty {
            ir_param_types.push(Type::Ptr(Box::new(ty.clone())));
            byval_params.push((ir_param_types.len() - 1, ty.clone()));
        } else {
            ir_param_types.push(ty.clone());
        }
        ir_param_names.push(orig_param_names[i].clone());
    }

    let ir_ret_ty = if has_sret { Type::Void } else { ret_ty.clone() };

    // Register original C-level types for call site lookups
    let is_variadic = cursor.is_function_variadic();

    let func_id = FuncId(ctx.next_func_id());
    ctx.register_function(name, func_id);
    ctx.register_func_return_type(name, ret_ty.clone());
    ctx.register_func_param_types(name, orig_param_types.clone());
    if is_variadic {
        ctx.register_variadic(name);
    }

    let mut function = Function::new(func_id, name.to_string(), ir_ret_ty.clone());
    function.is_variadic = is_variadic;

    for (i, ty) in ir_param_types.iter().enumerate() {
        let pname = ir_param_names.get(i).and_then(|n| n.as_ref());
        function.add_param(ty.clone(), pname.map(|s| s.clone()));
    }

    let string_label_start = ctx.string_label_counter();

    // for the FunctionContext, we pass the IR-level types but need to adjust param names for byval params
    // the user-visible name maps to the local copy, not the ptr param, we give ptr params internal names
    let mut ctx_param_names: Vec<Option<String>> = ir_param_names.clone();
    for &(ir_idx, _) in &byval_params {
        // the user-visible name is at ir_idx in ir_param_names.
        // we rename the ptr param to an internal name; the user name will be reassigned to the local copy below.
        if let Some(Some(user_name)) = ctx_param_names.get(ir_idx) {
            let internal_name = format!("__byval_ptr_{}", user_name);
            ctx_param_names[ir_idx] = Some(internal_name);
        }
    }

    let mut func_ctx = FunctionContext::new(
        name.to_string(),
        ir_ret_ty.clone(),
        ir_param_types.clone(),
        &ctx_param_names,
        tu,
        string_label_start,
        is_variadic,
    );

    collect_function_labels(cursor, &mut func_ctx).at_cursor(cursor.location())?;

    // store sret info in the function context for use by return lowering
    func_ctx.sret_local = if has_sret {
        Some(func_ctx.locals[0]) // first param is the sret pointer
    } else {
        None
    };
    func_ctx.sret_struct_ty = sret_struct_ty;

    // Emit byval copies at function entry
    // for each struct param, allocate a local copy and emit MemCopy from the pointer param to the local copy.
    // map the user-visible name to the local copy.
    for &(ir_idx, ref struct_ty) in &byval_params {
        let ptr_param_id = func_ctx.locals[ir_idx];
        let user_name = ir_param_names[ir_idx]
            .clone()
            .unwrap_or_else(|| format!("param_{}", ir_idx));

        // look up struct size
        let struct_name = match struct_ty {
            Type::Struct(n) => n.clone(),
            _ => unreachable!(),
        };
        let struct_def = func_ctx.find_struct(&struct_name).ok_or_else(|| {
            crate::errors::LoweringError::NotFound(format!(
                "struct '{}' not found for byval param copy",
                struct_name
            ))
        })?;
        let struct_size = struct_def.size;

        // allocate local copy with the user-visible name
        let copy_local = func_ctx.alloc_local(&user_name, struct_ty.clone());

        // AddrOf for destination (local copy)
        let dst_addr = func_ctx.alloc_local("__byval_dst", Type::Ptr(Box::new(struct_ty.clone())));
        func_ctx.add_inst(Inst::AddrOf {
            result: dst_addr,
            ty: struct_ty.clone(),
            local: copy_local,
        });

        // load pointer value from the ptr param (it holds the caller's struct address)
        let src_addr = func_ctx.alloc_local("__byval_src", Type::Ptr(Box::new(struct_ty.clone())));
        func_ctx.add_inst(Inst::Load {
            result: src_addr,
            ty: Type::Ptr(Box::new(struct_ty.clone())),
            ptr: Value::Local(ptr_param_id),
        });

        // emit MemCopy
        func_ctx.add_inst(Inst::MemCopy {
            dst: Value::Local(dst_addr),
            src: Value::Local(src_addr),
            size: struct_size,
        });
    }

    lower_function_body(cursor, &mut func_ctx).at_cursor(cursor.location())?;

    // update the string label counter in the global context
    ctx.set_string_label_counter(func_ctx.string_label_counter());

    let string_globals = std::mem::take(&mut func_ctx.pending_string_globals);
    let static_globals = std::mem::take(&mut func_ctx.pending_static_globals);

    // add locals from function context (excluding parameters)
    let param_count = ir_param_types.len();
    for i in param_count..func_ctx.locals.len() {
        let local_id = func_ctx.locals[i];
        let ty = func_ctx.get_local_type(local_id).ok_or_else(|| {
            crate::errors::LoweringError::Internal(format!(
                "function '{}': local {:?} has no type (internal compiler error)",
                name, local_id
            ))
        })?;
        let _ = function.add_local(ty, None);
    }

    let blocks = func_ctx.into_blocks();
    for block in blocks {
        function.blocks.push(block);
    }

    Ok((function, string_globals, static_globals))
}
