use crate::abi::{return_slot_offset, type_size};
use crate::emit::AsmBuilder;
use crate::error::{BackendError, BackendResult};
use crate::frame::FrameLayout;
use c32_ir::{Const, Function, Inst, Program, Terminator, Type, Value};

use super::emit_call::{emit_call, emit_call_indirect};
use super::emit_values::{
    emit_cast_op, emit_const, emit_local_addr, emit_mem_read, emit_mem_write, emit_offset_addr,
    emit_pointer_value, emit_scalar_value, emit_store_local, emit_value_like_const,
    try_emit_array_decl_marker_noop,
};
use super::helpers::{
    binop_opcode, bitop_opcode, block_target_label, cmp_opcode, format_u32, global_label,
    shift_opcode,
};

pub(super) fn emit_inst(
    out: &mut AsmBuilder,
    program: &Program,
    function: &Function,
    frame: &FrameLayout,
    inst: &Inst,
) -> BackendResult<()> {
    match inst {
        Inst::Const { result, ty, value } => {
            emit_value_like_const(out, program, ty, value)?;
            emit_store_local(out, frame, *result, ty)?;
        }
        Inst::GlobalAddr { result, name } => {
            out.line(format!("    {}", global_label(program, name)));
            emit_store_local(out, frame, *result, &Type::Ptr(Box::new(Type::Void)))?;
        }
        Inst::Cast {
            result,
            op,
            ty_src,
            src,
            ty_dst,
        } => {
            emit_scalar_value(out, program, frame, src)?;
            emit_cast_op(out, op, ty_src, ty_dst)?;
            emit_store_local(out, frame, *result, ty_dst)?;
        }
        Inst::BinOp {
            result,
            op,
            ty,
            lhs,
            rhs,
        } => {
            emit_scalar_value(out, program, frame, lhs)?;
            emit_scalar_value(out, program, frame, rhs)?;
            out.line(format!("    {}", binop_opcode(*op)));
            emit_store_local(out, frame, *result, ty)?;
        }
        Inst::BitOp {
            result,
            op,
            ty,
            lhs,
            rhs,
        } => {
            emit_scalar_value(out, program, frame, lhs)?;
            emit_scalar_value(out, program, frame, rhs)?;
            out.line(format!("    {}", bitop_opcode(*op)));
            emit_store_local(out, frame, *result, ty)?;
        }
        Inst::Shift {
            result,
            op,
            ty,
            value,
            amount,
        } => {
            emit_scalar_value(out, program, frame, value)?;
            emit_scalar_value(out, program, frame, amount)?;
            out.line(format!("    {}", shift_opcode(*op)));
            emit_store_local(out, frame, *result, ty)?;
        }
        Inst::Cmp {
            result,
            op,
            lhs,
            rhs,
            ..
        } => {
            emit_scalar_value(out, program, frame, lhs)?;
            emit_scalar_value(out, program, frame, rhs)?;
            out.line(format!("    {}", cmp_opcode(*op)));
            emit_store_local(out, frame, *result, &Type::I32)?;
        }
        Inst::Neg { result, ty, value } => {
            emit_scalar_value(out, program, frame, value)?;
            out.line("    ineg");
            emit_store_local(out, frame, *result, ty)?;
        }
        Inst::BitNot { result, ty, value } => {
            emit_scalar_value(out, program, frame, value)?;
            out.line("    compl");
            emit_store_local(out, frame, *result, ty)?;
        }
        Inst::LogNot { result, value, .. } => {
            emit_scalar_value(out, program, frame, value)?;
            out.line("    not");
            emit_store_local(out, frame, *result, &Type::I32)?;
        }
        Inst::Load { result, ty, ptr } => {
            emit_pointer_value(out, program, frame, ptr)?;
            emit_mem_read(out, ty)?;
            emit_store_local(out, frame, *result, ty)?;
        }
        Inst::Store { ty, value, ptr } => {
            if try_emit_array_decl_marker_noop(program, frame, ty, value, ptr)? {
                return Ok(());
            }
            if matches!(ty, Type::Ptr(_) | Type::FnPtr { .. }) {
                emit_pointer_value(out, program, frame, value)?;
            } else {
                emit_scalar_value(out, program, frame, value)?;
            }
            emit_pointer_value(out, program, frame, ptr)?;
            emit_mem_write(out, ty)?;
        }
        Inst::AddrOf { result, local, .. } => {
            emit_local_addr(out, frame, *local)?;
            emit_store_local(out, frame, *result, &Type::Ptr(Box::new(Type::Void)))?;
        }
        Inst::Gep {
            result,
            elem_ty,
            base,
            index,
        } => {
            emit_pointer_value(out, program, frame, base)?;
            emit_scalar_value(out, program, frame, index)?;
            out.line(format!(
                "    {}",
                format_u32(type_size(elem_ty, &program.structs)?)
            ));
            out.line("    imul");
            out.line("    iadd");
            emit_store_local(out, frame, *result, &Type::Ptr(Box::new(elem_ty.clone())))?;
        }
        Inst::FieldAddr {
            result,
            struct_name,
            base,
            field_index,
        } => {
            emit_pointer_value(out, program, frame, base)?;
            let def = program
                .find_struct(struct_name)
                .ok_or_else(|| BackendError::MissingStruct(struct_name.clone()))?;
            let field = def.fields.get(*field_index as usize).ok_or_else(|| {
                BackendError::MissingField {
                    struct_name: struct_name.clone(),
                    field_index: *field_index,
                }
            })?;
            out.line(format!("    {}", format_u32(field.offset)));
            out.line("    iadd");
            emit_store_local(out, frame, *result, &Type::Ptr(Box::new(field.ty.clone())))?;
        }
        Inst::Call {
            result,
            ret_ty,
            func_name,
            args,
        } => {
            if try_emit_inline_memcpy(out, program, frame, func_name, args)?
                || try_emit_inline_memset(out, program, frame, func_name, args)?
            {
                // inline emission succeeded; return value (dst) is on the stack.
                emit_store_local(out, frame, *result, ret_ty)?;
            } else {
                emit_call(out, program, frame, ret_ty, func_name, args)?;
                emit_store_local(out, frame, *result, ret_ty)?;
            }
        }
        Inst::CallVoid { func_name, args } => {
            emit_call(out, program, frame, &Type::Void, func_name, args)?;
        }
        Inst::Copy { dst, src } => {
            let dst_ty = frame.local_type(*dst)?.clone();
            emit_scalar_value(out, program, frame, src)?;
            emit_store_local(out, frame, *dst, &dst_ty)?;
        }
        Inst::MemCopy { dst, src, size } => {
            if *size > 0 {
                // inline blkcpy: push dst, push src, push size, blkcpy.
                // TPCPU blkcpy consumes 3 stack values: dst_addr, src_addr, byte_count
                emit_pointer_value(out, program, frame, dst)?;
                emit_pointer_value(out, program, frame, src)?;
                out.line(format!("    {}", format_u32(*size)));
                out.line("    blkcpy");
            }
            // size == 0: skip blkcpy entirely (no-op)
        }
        Inst::InlineAsm { code } => {
            out.line(format!("    {}", code));
        }
        Inst::Nop => out.line("    nop"),
        Inst::Alloca { .. } => {
            return Err(BackendError::UnsupportedInst(
                "alloca is not emitted by the current frontend and is unsupported in backend"
                    .to_string(),
            ))
        }
        Inst::CallIndirect {
            result,
            ret_ty,
            fn_ptr,
            args,
        } => {
            emit_call_indirect(out, program, frame, ret_ty, fn_ptr, args)?;
            if *ret_ty != Type::Void {
                emit_store_local(out, frame, *result, ret_ty)?;
            }
        }
        // float binary ops -> soft-float function calls
        Inst::F32Add { dst, lhs, rhs } => {
            emit_sf_binop(out, program, frame, "__sf_add", lhs, rhs)?;
            emit_store_local(out, frame, *dst, &Type::F32)?;
        }
        Inst::F32Sub { dst, lhs, rhs } => {
            emit_sf_binop(out, program, frame, "__sf_sub", lhs, rhs)?;
            emit_store_local(out, frame, *dst, &Type::F32)?;
        }
        Inst::F32Mul { dst, lhs, rhs } => {
            emit_sf_binop(out, program, frame, "__sf_mul", lhs, rhs)?;
            emit_store_local(out, frame, *dst, &Type::F32)?;
        }
        Inst::F32Div { dst, lhs, rhs } => {
            emit_sf_binop(out, program, frame, "__sf_div", lhs, rhs)?;
            emit_store_local(out, frame, *dst, &Type::F32)?;
        }
        Inst::F32Fmod { dst, lhs, rhs } => {
            emit_sf_binop(out, program, frame, "__sf_fmod", lhs, rhs)?;
            emit_store_local(out, frame, *dst, &Type::F32)?;
        }
        // float comparisons -> soft-float calls returning I32
        Inst::F32Eq { dst, lhs, rhs } => {
            emit_sf_binop(out, program, frame, "__sf_eq", lhs, rhs)?;
            emit_store_local(out, frame, *dst, &Type::I32)?;
        }
        Inst::F32Ne { dst, lhs, rhs } => {
            emit_sf_binop(out, program, frame, "__sf_ne", lhs, rhs)?;
            emit_store_local(out, frame, *dst, &Type::I32)?;
        }
        Inst::F32Lt { dst, lhs, rhs } => {
            emit_sf_binop(out, program, frame, "__sf_lt", lhs, rhs)?;
            emit_store_local(out, frame, *dst, &Type::I32)?;
        }
        Inst::F32Le { dst, lhs, rhs } => {
            emit_sf_binop(out, program, frame, "__sf_le", lhs, rhs)?;
            emit_store_local(out, frame, *dst, &Type::I32)?;
        }
        Inst::F32Gt { dst, lhs, rhs } => {
            emit_sf_binop(out, program, frame, "__sf_gt", lhs, rhs)?;
            emit_store_local(out, frame, *dst, &Type::I32)?;
        }
        Inst::F32Ge { dst, lhs, rhs } => {
            emit_sf_binop(out, program, frame, "__sf_ge", lhs, rhs)?;
            emit_store_local(out, frame, *dst, &Type::I32)?;
        }
        // float unary ops
        Inst::F32Neg { dst, src } => {
            emit_sf_unop(out, program, frame, "__sf_neg", src)?;
            emit_store_local(out, frame, *dst, &Type::F32)?;
        }
        Inst::F32Abs { dst, src } => {
            emit_sf_unop(out, program, frame, "__sf_abs", src)?;
            emit_store_local(out, frame, *dst, &Type::F32)?;
        }
        Inst::I32ToF32 { dst, src } => {
            emit_sf_unop(out, program, frame, "__sf_i2f", src)?;
            emit_store_local(out, frame, *dst, &Type::F32)?;
        }
        Inst::F32ToI32 { dst, src } => {
            emit_sf_unop(out, program, frame, "__sf_f2i", src)?;
            emit_store_local(out, frame, *dst, &Type::I32)?;
        }
        Inst::F32Sqrt { dst, src } => {
            emit_sf_unop(out, program, frame, "__sf_sqrt", src)?;
            emit_store_local(out, frame, *dst, &Type::F32)?;
        }
        Inst::F32Floor { dst, src } => {
            emit_sf_unop(out, program, frame, "__sf_floor", src)?;
            emit_store_local(out, frame, *dst, &Type::F32)?;
        }
        Inst::F32Ceil { dst, src } => {
            emit_sf_unop(out, program, frame, "__sf_ceil", src)?;
            emit_store_local(out, frame, *dst, &Type::F32)?;
        }
        Inst::F32Round { dst, src } => {
            emit_sf_unop(out, program, frame, "__sf_round", src)?;
            emit_store_local(out, frame, *dst, &Type::F32)?;
        }
    }

    let _ = function;
    Ok(())
}

/// Emit a soft-float binary operation via the standard call ABI.
/// Result is left on stack top.
fn emit_sf_binop(
    out: &mut AsmBuilder,
    program: &Program,
    frame: &FrameLayout,
    func_name: &str,
    lhs: &Value,
    rhs: &Value,
) -> BackendResult<()> {
    let args = vec![lhs.clone(), rhs.clone()];
    emit_call(out, program, frame, &Type::U32, func_name, &args)
}

/// Emit a soft-float unary operation via the standard call ABI.
/// Result is left on stack top.
fn emit_sf_unop(
    out: &mut AsmBuilder,
    program: &Program,
    frame: &FrameLayout,
    func_name: &str,
    src: &Value,
) -> BackendResult<()> {
    let args = vec![src.clone()];
    emit_call(out, program, frame, &Type::U32, func_name, &args)
}

pub(super) fn emit_terminator(
    out: &mut AsmBuilder,
    program: &Program,
    function: &Function,
    frame: &FrameLayout,
    term: &Terminator,
) -> BackendResult<()> {
    match term {
        Terminator::Ret { ty, value } => {
            emit_scalar_value(out, program, frame, value)?;
            let offset = return_slot_offset(function.params.len(), ty)?;
            emit_offset_addr(out, offset);
            emit_mem_write(out, ty)?;
            out.line("    ret");
        }
        Terminator::RetVoid => out.line("    ret"),
        Terminator::Jump { target } => {
            out.line(format!("    {}", block_target_label(function, *target)));
            out.line("    jmp");
        }
        Terminator::Branch {
            cond,
            then_block,
            else_block,
        } => {
            emit_scalar_value(out, program, frame, cond)?;
            out.line(format!("    {}", block_target_label(function, *then_block)));
            out.line("    jnz");
            out.line(format!("    {}", block_target_label(function, *else_block)));
            out.line("    jmp");
        }
        Terminator::Switch {
            discr,
            cases,
            default,
        } => {
            // lower switch as a chain of compare-and-branch instructions
            // for each case: load discr, push case_val, compare, branch if equal and after all cases: unconditional jump to default
            for (case_const, case_block) in cases {
                // load discriminant value
                emit_scalar_value(out, program, frame, discr)?;
                // push case constant
                emit_const(out, program, case_const)?;
                // compare for equality
                out.line("    ieq");
                // if equal, jump to case block
                out.line(format!("    {}", block_target_label(function, *case_block)));
                out.line("    jnz");
            }
            // no case matched, jump to default
            out.line(format!("    {}", block_target_label(function, *default)));
            out.line("    jmp");
        }
    }

    Ok(())
}

/// Try to emit an inline blkcpy for memcpy(dst, src, n).
/// Returns true if the call was handled inline (return value on stack).
/// only applies to extern memcpy (not user-defined)
fn try_emit_inline_memcpy(
    out: &mut AsmBuilder,
    program: &Program,
    frame: &FrameLayout,
    func_name: &str,
    args: &[Value],
) -> BackendResult<bool> {
    if func_name != "memcpy" || args.len() != 3 {
        return Ok(false);
    }
    // only inline extern memcpy (not user-defined!)
    if program.find_function("memcpy").is_some() {
        return Ok(false);
    }
    // emit: dst (return value), dst (for blkcpy), src, n, blkcpy
    // stack after: [dst]
    emit_scalar_value(out, program, frame, &args[0])?; // dst (kept as return value)
    out.line("    dup"); // duplicate dst for blkcpy
    emit_scalar_value(out, program, frame, &args[1])?; // src
    emit_scalar_value(out, program, frame, &args[2])?; // n
    out.line("    blkcpy");
    Ok(true)
}

/// try to emit an inline zfill for memset(dst, 0, n)
///
/// returns true if the call was handled inline (return value on stack).
/// only applies to extern memset with c==0 (known at compile time).
fn try_emit_inline_memset(
    out: &mut AsmBuilder,
    program: &Program,
    frame: &FrameLayout,
    func_name: &str,
    args: &[Value],
) -> BackendResult<bool> {
    if func_name != "memset" || args.len() != 3 {
        return Ok(false);
    }
    if program.find_function("memset").is_some() {
        return Ok(false);
    }
    // only inline when c is known to be 0 at compile time
    let c_is_zero = matches!(
        &args[1],
        Value::Const(Const::Int(0)) | Value::Const(Const::Null)
    );
    if !c_is_zero {
        return Ok(false);
    }
    // emit: dst (return value), dst (for zfill), n, zfill
    // stack after: [dst]
    emit_scalar_value(out, program, frame, &args[0])?; // dst (kept as return value)
    out.line("    dup"); // duplicate dst for zfill
    emit_scalar_value(out, program, frame, &args[2])?; // n
    out.line("    zfill");
    Ok(true)
}
