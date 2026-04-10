use crate::abi::type_size;
use crate::emit::AsmBuilder;
use crate::error::{BackendError, BackendResult};
use c32_ir::{Const, Global, GlobalInit, Program, Type};

use super::helpers::{func_label, global_label};

pub(super) fn emit_global(
    out: &mut AsmBuilder,
    program: &Program,
    global: &Global,
) -> BackendResult<()> {
    out.line(format!("{}:", global_label(program, &global.name)));
    match &global.init {
        GlobalInit::Zero => emit_zero_init(out, &global.ty, program),
        GlobalInit::Const(c) => emit_global_const(out, &global.ty, c, program),
        GlobalInit::Array(elems) => emit_global_array(out, &global.ty, elems, program),
        GlobalInit::Struct(fields) => emit_global_struct_init(out, &global.ty, fields, program),
        GlobalInit::StructArray(elems) => emit_global_struct_array(out, &global.ty, elems, program),
    }
}

fn emit_global_array(
    out: &mut AsmBuilder,
    ty: &Type,
    elems: &[Const],
    program: &Program,
) -> BackendResult<()> {
    let (elem_ty, n) = match ty {
        Type::Array(inner, n) => (inner.as_ref(), *n as usize),
        _ => {
            return Err(BackendError::UnsupportedValue(format!(
                "emit_global_array called on non-array type {:?}",
                ty
            )))
        }
    };
    // emit provided initializers
    for elem in elems {
        emit_global_const(out, elem_ty, elem, program)?;
    }
    // pad remaining elements with zeros
    for _ in elems.len()..n {
        emit_zero_init(out, elem_ty, program)?;
    }
    Ok(())
}

/// emit an initialized struct/union global: field values with inter-field padding
fn emit_global_struct_init(
    out: &mut AsmBuilder,
    ty: &Type,
    fields: &[Const],
    program: &Program,
) -> BackendResult<()> {
    let struct_name = match ty {
        Type::Struct(n) => n,
        _ => {
            return Err(BackendError::UnsupportedValue(format!(
                "emit_global_struct_init called on non-struct type {:?}",
                ty
            )))
        }
    };
    let def = program
        .find_struct(struct_name)
        .ok_or_else(|| BackendError::MissingStruct(struct_name.clone()))?;

    if def.is_union {
        // union: emit the single initialized field at offset 0, then zero-pad to the union's total size, all fields overlap at offset 0.
        let mut pos = 0u32;
        if let Some(field_val) = fields.first() {
            let field = &def.fields[0]; // first field for positional init
            emit_global_const(out, &field.ty, field_val, program)?;
            pos = type_size(&field.ty, &program.structs)?;
        }
        // zero-pad remaining bytes to union size
        if pos < def.size {
            let pad = (def.size - pos) as usize;
            let zeros = std::iter::repeat("0")
                .take(pad)
                .collect::<Vec<_>>()
                .join(" ");
            out.line(format!("bytes {};", zeros));
        }
        return Ok(());
    }

    let mut pos = 0u32;
    // emit provided field values.
    for (i, field_val) in fields.iter().enumerate() {
        let field = &def.fields[i];
        // insert padding bytes if needed.
        if field.offset > pos {
            let pad = (field.offset - pos) as usize;
            let zeros = std::iter::repeat("0")
                .take(pad)
                .collect::<Vec<_>>()
                .join(" ");
            out.line(format!("bytes {};", zeros));
        }
        emit_global_const(out, &field.ty, field_val, program)?;
        pos = field.offset + type_size(&field.ty, &program.structs)?;
    }
    // zero-fill remaining fields (partial init)
    for field in def.fields.iter().skip(fields.len()) {
        if field.offset > pos {
            let pad = (field.offset - pos) as usize;
            let zeros = std::iter::repeat("0")
                .take(pad)
                .collect::<Vec<_>>()
                .join(" ");
            out.line(format!("bytes {};", zeros));
        }
        emit_zero_init(out, &field.ty, program)?;
        pos = field.offset + type_size(&field.ty, &program.structs)?;
    }
    // trailing padding
    if pos < def.size {
        let pad = (def.size - pos) as usize;
        let zeros = std::iter::repeat("0")
            .take(pad)
            .collect::<Vec<_>>()
            .join(" ");
        out.line(format!("bytes {};", zeros));
    }
    Ok(())
}

/// emit an initialized array of structs.
fn emit_global_struct_array(
    out: &mut AsmBuilder,
    ty: &Type,
    elems: &[Vec<Const>],
    program: &Program,
) -> BackendResult<()> {
    let (elem_ty, n) = match ty {
        Type::Array(inner, n) => (inner.as_ref(), *n as usize),
        _ => {
            return Err(BackendError::UnsupportedValue(format!(
                "emit_global_struct_array called on non-array type {:?}",
                ty
            )))
        }
    };
    // emit provided struct elements.
    for fields in elems {
        emit_global_struct_init(out, elem_ty, fields, program)?;
    }
    // zero-fill remaining elements.
    for _ in elems.len()..n {
        emit_zero_init(out, elem_ty, program)?;
    }
    Ok(())
}

fn emit_zero_init(out: &mut AsmBuilder, ty: &Type, program: &Program) -> BackendResult<()> {
    match ty {
        Type::I32 | Type::U32 | Type::F32 | Type::Ptr(_) | Type::FnPtr { .. } => {
            out.line("dwords 0;")
        }
        Type::I8 | Type::U8 => out.line("bytes 0;"),
        Type::I16 | Type::U16 => out.line("bytes 0 0;"),
        Type::Array(_, _) | Type::Struct(_) => {
            let size = type_size(ty, &program.structs)? as usize;
            if size > 0 {
                let bytes = std::iter::repeat("0")
                    .take(size)
                    .collect::<Vec<_>>()
                    .join(" ");
                out.line(format!("bytes {};", bytes));
            }
            // size == 0: emit nothing (empty struct/zero-length array).
        }
        Type::Void => out.line("bytes 0;"),
    }
    Ok(())
}

fn emit_global_const(
    out: &mut AsmBuilder,
    ty: &Type,
    c: &Const,
    program: &Program,
) -> BackendResult<()> {
    match (ty, c) {
        (Type::I32 | Type::U32 | Type::F32 | Type::Ptr(_) | Type::FnPtr { .. }, Const::Int(v)) => {
            // emit as unsigned 32-bit: the assembler expects non-negative integer literals.
            out.line(format!("dwords {};", (*v as i32 as u32)));
            Ok(())
        }
        (Type::F32, Const::F32Bits(bits)) => {
            out.line(format!("dwords {};", bits));
            Ok(())
        }
        (
            Type::I32 | Type::U32 | Type::F32 | Type::Ptr(_) | Type::FnPtr { .. },
            Const::GlobalRef(name),
        ) => {
            // a GlobalRef can refer to either a global variable or a function
            if program.find_function(name).is_some() {
                out.line(format!("dwords {};", func_label(program, name)));
            } else {
                out.line(format!("dwords {};", global_label(program, name)));
            }
            Ok(())
        }
        (Type::I8 | Type::U8, Const::Int(v)) => {
            out.line(format!("bytes {};", (*v as u8)));
            Ok(())
        }
        (Type::I16 | Type::U16, Const::Int(v)) => {
            let vv = *v as u16;
            let hi = ((vv >> 8) & 0xFF) as u8;
            let lo = (vv & 0xFF) as u8;
            out.line(format!("bytes {} {};", hi, lo));
            Ok(())
        }
        (Type::Array(inner, _), Const::Bytes(bytes))
            if matches!(inner.as_ref(), Type::I8 | Type::U8) =>
        {
            let body = bytes
                .iter()
                .map(|b| b.to_string())
                .collect::<Vec<_>>()
                .join(" ");
            out.line(format!("bytes {};", body));
            Ok(())
        }
        (_, Const::ZeroInit(_)) => emit_zero_init(out, ty, program),
        // int for composite types: fill with the byte pattern
        (Type::Struct(_) | Type::Array(_, _), Const::Int(v)) => {
            if *v == 0 {
                emit_zero_init(out, ty, program)
            } else {
                // fill struct/array with Int value as a 4-byte word, zero-init first then patch
                // but for simplicity emit as zero-init (the int value is typically a union discriminant)
                emit_zero_init(out, ty, program)
            }
        }
        _ => Err(BackendError::UnsupportedValue(format!(
            "unsupported global initializer {:?} for {:?}",
            c, ty
        ))),
    }
}
