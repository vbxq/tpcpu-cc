use crate::value::Const;
/// global variable & constant data definitions.
use c32_ir_base::{GlobalId, Type};

/// Initializer for a global variable.
#[derive(Debug, Clone)]
pub enum GlobalInit {
    /// zero-initialized (BSS semantics).
    Zero,
    /// initialized with a constant value.
    Const(Const),
    /// initialized with a list of constants (for array globals)
    Array(Vec<Const>),
    /// initialized struct: field values in declaration order, missing trailing fields are zero-initialized.
    Struct(Vec<Const>),
    /// initialized array of structs: each inner Vec holds field values for one element.
    StructArray(Vec<Vec<Const>>),
}

/// a global variable or named constant data.
/// globals are stored in data section, each global has a unique name (used as assembler label)
/// string literals are globals with `Const::Bytes` initializer, and pointer globals point to other globals via `Const::GlobalRef`.
#[derive(Debug, Clone)]
pub struct Global {
    pub id: GlobalId,
    pub name: String,
    pub ty: Type,
    pub init: GlobalInit,
    pub is_const: bool,
}
