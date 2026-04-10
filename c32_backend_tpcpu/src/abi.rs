use crate::error::{BackendError, BackendResult};
use c32_ir::Type;

pub const DEFAULT_MEM_POW2: u8 = 24;
pub const DEFAULT_ENTRYPOINT: u32 = 3;
pub const DEFAULT_STACK_SIZE: u32 = 2_097_152; // 2MB, matches CBAS reference
pub const DEFAULT_FIXED_PREC: u8 = 15;
pub const DEFAULT_DEVNAME: &str = "BASIC.STDIO.DEVICE";

pub fn type_size(ty: &Type, structs: &[c32_ir::StructDef]) -> BackendResult<u32> {
    match ty {
        Type::Void => Ok(0),
        Type::I8 | Type::U8 => Ok(1),
        Type::I16 | Type::U16 => Ok(2),
        Type::I32 | Type::U32 | Type::F32 | Type::Ptr(_) | Type::FnPtr { .. } => Ok(4),
        Type::Array(inner, n) => {
            let elem = type_size(inner, structs)?;
            elem.checked_mul(*n as u32)
                .ok_or_else(|| BackendError::UnsupportedType(format!("array too large: {:?}", ty)))
        }
        Type::Struct(name) => structs
            .iter()
            .find(|def| def.name == *name)
            .map(|def| def.size)
            .ok_or_else(|| BackendError::MissingStruct(name.clone())),
    }
}

pub fn type_align(ty: &Type, structs: &[c32_ir::StructDef]) -> BackendResult<u32> {
    match ty {
        Type::Void => Ok(1),
        Type::I8 | Type::U8 => Ok(1),
        Type::I16 | Type::U16 => Ok(2),
        Type::I32 | Type::U32 | Type::F32 | Type::Ptr(_) | Type::FnPtr { .. } => Ok(4),
        Type::Array(inner, _) => type_align(inner, structs),
        Type::Struct(name) => structs
            .iter()
            .find(|def| def.name == *name)
            .map(|def| def.align)
            .ok_or_else(|| BackendError::MissingStruct(name.clone())),
    }
}

pub fn stack_slot_size(ty: &Type, structs: &[c32_ir::StructDef]) -> BackendResult<u32> {
    let size = type_size(ty, structs)?;
    Ok(if size == 0 { 0 } else { align_up(size, 4) })
}

pub fn align_up(value: u32, align: u32) -> u32 {
    if align <= 1 {
        return value;
    }
    let rem = value % align;
    if rem == 0 {
        value
    } else {
        value + (align - rem)
    }
}

pub fn return_slot_offset(param_count: usize, ret_ty: &Type) -> BackendResult<i32> {
    match ret_ty {
        Type::Void => Err(BackendError::UnsupportedReturnType(ret_ty.clone())),
        // all scalar types use a 4-byte stack slot on TPCPU
        Type::I8
        | Type::U8
        | Type::I16
        | Type::U16
        | Type::I32
        | Type::U32
        | Type::F32
        | Type::Ptr(_)
        | Type::FnPtr { .. } => {
            let offset = if param_count <= 1 {
                12
            } else {
                8 + (param_count as i32 * 4)
            };
            Ok(-(offset as i32))
        }
        _ => Err(BackendError::UnsupportedReturnType(ret_ty.clone())),
    }
}

pub fn param_slot_offset(param_index: usize, ty: &Type) -> BackendResult<i32> {
    match ty {
        Type::I8
        | Type::U8
        | Type::I16
        | Type::U16
        | Type::I32
        | Type::U32
        | Type::F32
        | Type::Ptr(_)
        | Type::FnPtr { .. } => Ok(-12 - (param_index as i32 * 4)),
        _ => Err(BackendError::UnsupportedType(format!(
            "parameter ABI slot not implemented for {:?}",
            ty
        ))),
    }
}
