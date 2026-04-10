use crate::emit::AsmBuilder;
use crate::error::{BackendError, BackendResult};
use crate::frame::FrameLayout;
use c32_ir::{CastOp, Const, Program, Type, Value};

use super::helpers::{format_i64, format_u32, func_label, global_label};

pub(super) fn emit_scalar_value(
    out: &mut AsmBuilder,
    program: &Program,
    frame: &FrameLayout,
    value: &Value,
) -> BackendResult<()> {
    match value {
        Value::Const(c) => emit_const(out, program, c),
        Value::Local(id) => {
            let ty = frame.local_type(*id)?.clone();
            emit_local_addr(out, frame, *id)?;
            emit_mem_read(out, &ty)?;
            Ok(())
        }
    }
}

pub(super) fn emit_pointer_value(
    out: &mut AsmBuilder,
    program: &Program,
    frame: &FrameLayout,
    value: &Value,
) -> BackendResult<()> {
    match value {
        Value::Const(Const::GlobalRef(name)) => {
            // a GlobalRef can refer to either a global variable or a function.
            if program.find_function(name).is_some() {
                out.line(format!("    {}", func_label(program, name)));
            } else {
                out.line(format!("    {}", global_label(program, name)));
            }
            Ok(())
        }
        Value::Const(Const::Null) => {
            out.line("    im0");
            Ok(())
        }
        Value::Const(Const::Int(v)) => {
            out.line(format!("    {}", format_i64(*v)));
            Ok(())
        }
        Value::Local(id) => {
            if frame.is_result_local(*id) {
                let ty = frame.local_type(*id)?.clone();
                emit_local_addr(out, frame, *id)?;
                emit_mem_read(out, &ty)?;
            } else {
                emit_local_addr(out, frame, *id)?;
            }
            Ok(())
        }
        Value::Const(other) => Err(BackendError::UnsupportedValue(format!(
            "cannot use constant {:?} as pointer operand",
            other
        ))),
    }
}

pub(super) fn emit_local_addr(
    out: &mut AsmBuilder,
    frame: &FrameLayout,
    local: c32_ir::LocalId,
) -> BackendResult<()> {
    let slot = frame.slot(local)?;
    emit_offset_addr(out, slot.offset);
    Ok(())
}

pub(super) fn emit_store_local(
    out: &mut AsmBuilder,
    frame: &FrameLayout,
    local: c32_ir::LocalId,
    ty: &Type,
) -> BackendResult<()> {
    emit_local_addr(out, frame, local)?;
    emit_mem_write(out, ty)
}

pub(super) fn emit_offset_addr(out: &mut AsmBuilder, offset: i32) {
    out.line(format!("    {} bprel", format_i64(offset as i64)));
}

pub(super) fn emit_mem_read(out: &mut AsmBuilder, ty: &Type) -> BackendResult<()> {
    match ty {
        Type::I32 | Type::U32 | Type::F32 | Type::Ptr(_) | Type::FnPtr { .. } => {
            out.line("    mread32")
        }
        Type::I8 | Type::U8 => {
            out.line("    mread8");
            if matches!(ty, Type::I8) {
                out.line("    se8");
            }
        }
        Type::I16 | Type::U16 => {
            out.line("    mread16");
            if matches!(ty, Type::I16) {
                out.line("    se16");
            }
        }
        Type::Array(_, _) | Type::Struct(_) => {
            // composite read: just leave the address on the stack.
            // arrays and structs are always accessed by reference
        }
        other => {
            return Err(BackendError::UnsupportedType(format!(
                "memory read for {:?} is out of scope",
                other
            )))
        }
    }
    Ok(())
}

pub(super) fn emit_mem_write(out: &mut AsmBuilder, ty: &Type) -> BackendResult<()> {
    match ty {
        Type::I32 | Type::U32 | Type::F32 | Type::Ptr(_) | Type::FnPtr { .. } => {
            out.line("    mwrite32")
        }
        Type::I8 | Type::U8 => out.line("    mwrite8"),
        Type::I16 | Type::U16 => out.line("    mwrite16"),
        Type::Array(_, _) => {
            // composite write: stack has [src_addr, dst_addr], use blkcpy.
            let size = ty.size();
            if size > 0 {
                out.line(format!("    {} dup blkcpy", size));
            }
        }
        Type::Struct(_) => {
            // struct write via blkcpy (size must be resolved by caller if 0)
            let size = ty.size();
            if size > 0 {
                out.line(format!("    {} dup blkcpy", size));
            }
        }
        other => {
            return Err(BackendError::UnsupportedType(format!(
                "memory write for {:?} is out of scope",
                other
            )))
        }
    }
    Ok(())
}

pub(super) fn emit_const(out: &mut AsmBuilder, program: &Program, c: &Const) -> BackendResult<()> {
    match c {
        Const::Int(v) => out.line(format!("    {}", format_i64(*v))),
        Const::Null => out.line("    im0"),
        Const::GlobalRef(name) => {
            // either global variable or a function
            if program.find_function(name).is_some() {
                out.line(format!("    {}", func_label(program, name)));
            } else {
                out.line(format!("    {}", global_label(program, name)));
            }
        }
        Const::ZeroInit(_) => out.line("    im0"),
        Const::F32Bits(bits) => out.line(format!("    {}", format_u32(*bits))),
        Const::Bytes(_) => {
            return Err(BackendError::UnsupportedValue(
                "Const::Bytes is only valid in globals".to_string(),
            ))
        }
    }
    Ok(())
}

pub(super) fn emit_value_like_const(
    out: &mut AsmBuilder,
    program: &Program,
    ty: &Type,
    value: &Value,
) -> BackendResult<()> {
    match value {
        Value::Const(c) => emit_const(out, program, c),
        Value::Local(_) => Err(BackendError::UnsupportedValue(format!(
            "const instruction for {:?} cannot source from a local",
            ty
        ))),
    }
}

pub(super) fn emit_cast_op(
    out: &mut AsmBuilder,
    op: &CastOp,
    _src: &Type,
    dst: &Type,
) -> BackendResult<()> {
    match op {
        CastOp::Bitcast => {}
        CastOp::ZeroExt => match dst {
            Type::U8 => out.line("    ze8"),
            Type::U16 => out.line("    ze16"),
            Type::U32 | Type::I32 | Type::Ptr(_) | Type::FnPtr { .. } => {}
            _ => {
                return Err(BackendError::UnsupportedInst(format!(
                    "ZeroExt destination {:?} not supported",
                    dst
                )))
            }
        },
        CastOp::SignExt => match dst {
            Type::I8 => out.line("    se8"),
            Type::I16 => out.line("    se16"),
            Type::I32 | Type::U32 | Type::Ptr(_) | Type::FnPtr { .. } => {}
            _ => {
                return Err(BackendError::UnsupportedInst(format!(
                    "SignExt destination {:?} not supported",
                    dst
                )))
            }
        },
        CastOp::Trunc => match dst {
            Type::I8 | Type::U8 => {
                out.line("    255");
                out.line("    bitand");
            }
            Type::I16 | Type::U16 => {
                out.line("    65535");
                out.line("    bitand");
            }
            Type::I32 | Type::U32 | Type::Ptr(_) | Type::FnPtr { .. } => {}
            _ => {
                return Err(BackendError::UnsupportedInst(format!(
                    "Trunc destination {:?} not supported",
                    dst
                )))
            }
        },
    }
    Ok(())
}

pub(super) fn try_emit_array_decl_marker_noop(
    _program: &Program,
    frame: &FrameLayout,
    ty: &Type,
    value: &Value,
    ptr: &Value,
) -> BackendResult<bool> {
    match (ty, value, ptr) {
        (Type::Array(_, len), Value::Const(Const::Int(v)), Value::Local(local)) => {
            let local_ty = frame.local_type(*local)?;
            if local_ty == ty && *v == *len as i64 {
                return Ok(true);
            }
            Ok(false)
        }
        _ => Ok(false),
    }
}
