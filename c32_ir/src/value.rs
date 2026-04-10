/// Values and operands used in C32 instructions.
///
/// A value is either a constant or a reference to a local variable slot.
use c32_ir_base::LocalId;
use c32_ir_base::Type;

/// An operand used in an instruction.
/// This is either a constant value or a reference to a local variable.
/// There is no SSA: locals are mutable slots on the stack frame.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Value {
    /// A constant value.
    Const(Const),
    /// Reference to a local variable slot (parameter or alloca).
    Local(LocalId),
}

/// A constant value.
/// All constant integers are stored as i64 for convenience,
/// but only the low bits are meaningful depending on the context type.
/// The actual type is always carried alongside the constant in the IR.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Const {
    Int(i64),
    /// Null pointer constant (value 0).
    Null,
    /// Reference to a global by name. Produces a u32 (address).
    GlobalRef(String),
    /// Raw bytes (for string literals and constant data).
    Bytes(Vec<u8>),
    /// Zero-initialized value of the given type.
    ZeroInit(Type),
    /// IEEE 754 single-precision float bit pattern (stored as u32).
    F32Bits(u32),
}
