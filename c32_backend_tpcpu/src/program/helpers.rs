use c32_ir::{BinOp, BitOp, CmpOp, Function, Program, ShiftOp};

pub(super) fn func_label(program: &Program, name: &str) -> String {
    if program.find_function(name).is_some() {
        format!("__c32__f.{}", sanitize(name))
    } else {
        // rename extern symbols that collide with TPCPU assembler reserved words
        match asm_reserved_rename(name) {
            Some(safe) => safe.to_string(),
            None => sanitize(name),
        }
    }
}

/// map C identifiers that collide with TPCPU assembler instruction to safe label names.
/// the runtime .tasm stubs must use the same labels.
/// right now only `memcpy` needs renaming because the TPCPU assembler treats `memcpy` as a reserved word
pub(super) fn asm_reserved_rename(name: &str) -> Option<&'static str> {
    match name {
        "memcpy" => Some("__c32__rt.memcpy"),
        _ => None,
    }
}

pub(super) fn global_label(program: &Program, name: &str) -> String {
    if program.find_global(name).is_some() {
        format!("__c32__g.{}", sanitize(name))
    } else {
        sanitize(name)
    }
}

pub(super) fn block_label(function: &Function, block_id: c32_ir::BlockId) -> String {
    format!("__c32__b.{}.{}", sanitize(&function.name), block_id.0)
}

pub(super) fn block_target_label(function: &Function, target: c32_ir::BlockId) -> String {
    format!("__c32__b.{}.{}", sanitize(&function.name), target.0)
}

pub(super) fn sanitize(name: &str) -> String {
    name.chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() || ch == '_' || ch == '.' {
                ch
            } else {
                '_'
            }
        })
        .collect()
}

pub(super) fn binop_opcode(op: BinOp) -> &'static str {
    match op {
        BinOp::Add => "iadd",
        BinOp::Sub => "isub",
        BinOp::Mul => "imul",
        BinOp::UDiv => "udiv",
        BinOp::SDiv => "idiv",
        BinOp::UMod => "umod",
        BinOp::SMod => "imod",
    }
}

pub(super) fn bitop_opcode(op: BitOp) -> &'static str {
    match op {
        BitOp::And => "bitand",
        BitOp::Or => "bitor",
        BitOp::Xor => "bitxor",
    }
}

pub(super) fn shift_opcode(op: ShiftOp) -> &'static str {
    match op {
        ShiftOp::Shl => "shl",
        ShiftOp::ShrL => "shr",
        ShiftOp::ShrA => "shra",
    }
}

pub(super) fn cmp_opcode(op: CmpOp) -> &'static str {
    match op {
        CmpOp::Ult => "ult",
        CmpOp::Ugt => "ugt",
        CmpOp::Ule => "ulte",
        CmpOp::Uge => "ugte",
        CmpOp::Slt => "ilt",
        CmpOp::Sgt => "igt",
        CmpOp::Sle => "ilte",
        CmpOp::Sge => "igte",
        CmpOp::Eq => "ieq",
        CmpOp::Ne => "ineq",
    }
}

pub(super) fn format_i64(value: i64) -> String {
    if value < 0 {
        format!("({})", value)
    } else {
        value.to_string()
    }
}

pub(super) fn format_u32(value: u32) -> String {
    value.to_string()
}

pub(super) fn format_paren_u32(value: u32) -> String {
    format!("({})", value)
}
