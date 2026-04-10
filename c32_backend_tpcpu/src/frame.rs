use crate::abi::{align_up, param_slot_offset, stack_slot_size, type_align};
use crate::error::{BackendError, BackendResult};
use c32_ir::{Function, LocalId, Type};
use std::collections::{HashMap, HashSet};

const CALL_SCRATCH_BYTES: u32 = 0;

#[derive(Debug, Clone, Copy)]
pub struct Slot {
    pub offset: i32,
}

#[derive(Debug, Clone)]
pub struct FrameLayout {
    frame_size: u32,
    slots: HashMap<LocalId, Slot>,
    local_types: HashMap<LocalId, Type>,
    result_locals: HashSet<LocalId>,
}

impl FrameLayout {
    pub fn for_function(function: &Function, structs: &[c32_ir::StructDef]) -> BackendResult<Self> {
        let mut frame_size = 0u32;
        let mut slots = HashMap::new();
        let mut local_types = HashMap::new();
        let mut result_locals = HashSet::new();

        for block in &function.blocks {
            for inst in &block.insts {
                if let Some(local) = inst_result_local(inst) {
                    result_locals.insert(local);
                }
            }
        }

        for (idx, local) in function.locals.iter().enumerate() {
            local_types.insert(local.id, local.ty.clone());
            if idx < function.params.len() {
                let offset = param_slot_offset(idx, &local.ty)?;
                slots.insert(local.id, Slot { offset });
                continue;
            }

            if frame_size == 0 && CALL_SCRATCH_BYTES > 0 {
                frame_size = CALL_SCRATCH_BYTES;
            }
            let align = type_align(&local.ty, structs)?.min(4);
            frame_size = align_up(frame_size, align.max(1));
            let offset = frame_size as i32;
            // narrow types (i8, u8, i16, u16) get 4-byte slots on the stack
            // for alignment and also to simplify the whole model the backend emits narrow load/store instructions (mread8/mwrite8/etc.) to access only the relevant bytes
            let size = match local.ty {
                Type::I8 | Type::U8 | Type::I16 | Type::U16 => 4,
                _ => stack_slot_size(&local.ty, structs)?,
            };
            slots.insert(local.id, Slot { offset });
            frame_size += size;
        }

        frame_size = align_up(frame_size, 4);

        Ok(Self {
            frame_size,
            slots,
            local_types,
            result_locals,
        })
    }

    pub fn frame_size(&self) -> u32 {
        self.frame_size
    }

    pub fn slot(&self, local: LocalId) -> BackendResult<Slot> {
        self.slots.get(&local).copied().ok_or_else(|| {
            BackendError::InvalidFrame(format!("missing slot for local {:?}", local))
        })
    }

    pub fn local_type(&self, local: LocalId) -> BackendResult<&Type> {
        self.local_types.get(&local).ok_or_else(|| {
            BackendError::InvalidFrame(format!("missing type for local {:?}", local))
        })
    }

    pub fn is_result_local(&self, local: LocalId) -> bool {
        self.result_locals.contains(&local)
    }
}

fn inst_result_local(inst: &c32_ir::Inst) -> Option<LocalId> {
    match inst {
        c32_ir::Inst::Const { result, .. }
        | c32_ir::Inst::GlobalAddr { result, .. }
        | c32_ir::Inst::Cast { result, .. }
        | c32_ir::Inst::BinOp { result, .. }
        | c32_ir::Inst::BitOp { result, .. }
        | c32_ir::Inst::Shift { result, .. }
        | c32_ir::Inst::Cmp { result, .. }
        | c32_ir::Inst::Neg { result, .. }
        | c32_ir::Inst::BitNot { result, .. }
        | c32_ir::Inst::LogNot { result, .. }
        | c32_ir::Inst::Alloca { result, .. }
        | c32_ir::Inst::Load { result, .. }
        | c32_ir::Inst::AddrOf { result, .. }
        | c32_ir::Inst::Gep { result, .. }
        | c32_ir::Inst::FieldAddr { result, .. }
        | c32_ir::Inst::Call { result, .. }
        | c32_ir::Inst::CallIndirect { result, .. } => Some(*result),
        // float ops with dst
        c32_ir::Inst::F32Add { dst, .. }
        | c32_ir::Inst::F32Sub { dst, .. }
        | c32_ir::Inst::F32Mul { dst, .. }
        | c32_ir::Inst::F32Div { dst, .. }
        | c32_ir::Inst::F32Fmod { dst, .. }
        | c32_ir::Inst::F32Neg { dst, .. }
        | c32_ir::Inst::F32Abs { dst, .. }
        | c32_ir::Inst::F32Eq { dst, .. }
        | c32_ir::Inst::F32Ne { dst, .. }
        | c32_ir::Inst::F32Lt { dst, .. }
        | c32_ir::Inst::F32Le { dst, .. }
        | c32_ir::Inst::F32Gt { dst, .. }
        | c32_ir::Inst::F32Ge { dst, .. }
        | c32_ir::Inst::I32ToF32 { dst, .. }
        | c32_ir::Inst::F32ToI32 { dst, .. }
        | c32_ir::Inst::F32Sqrt { dst, .. }
        | c32_ir::Inst::F32Floor { dst, .. }
        | c32_ir::Inst::F32Ceil { dst, .. }
        | c32_ir::Inst::F32Round { dst, .. } => Some(*dst),
        c32_ir::Inst::Copy { dst, .. } => Some(*dst),
        c32_ir::Inst::Store { .. }
        | c32_ir::Inst::CallVoid { .. }
        | c32_ir::Inst::MemCopy { .. }
        | c32_ir::Inst::InlineAsm { .. }
        | c32_ir::Inst::Nop => None,
    }
}
