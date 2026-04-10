use crate::value::Value;
/// C32 instructions.
/// Each instruction is either a body instruction (produces a value in a local)
/// or a terminator (ends a basic block).
/// This is not SSA: results go into named local slots, and locals are mutable.
use c32_ir_base::{BlockId, LocalId, Type};

// BINARY OPERATIONS
/// arithmetic binary operations.
/// all arithmetic is 32-bit
/// For types < 32 bits, the frontend must emit casts to extend before arithmetic, and truncate after
/// TPCPU mapping: add -> iadd, sub -> isub, mul -> imul,
/// udiv -> udiv, sdiv -> idiv, umod -> umod, smod-> imod
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    /// Unsigned division. TPCPU: udiv.
    UDiv,
    /// Signed division. TPCPU: idiv.
    SDiv,
    /// Unsigned modulo. TPCPU: umod.
    UMod,
    /// Signed modulo. TPCPU: imod.
    SMod,
}

/// Bitwise binary operations.
///
/// TPCPU mapping: And -> bitand, Or -> bitor, Xor -> bitxor
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BitOp {
    And,
    Or,
    Xor,
}

/// Shift operations.
///
/// distinction between logical and arithmetic right shift is necessary because C's `>>` on signed types is arithmetic,
/// and on unsigned it's logical.
///
/// TPCPU mapping: Shl->shl, ShrL->shr, ShrA->shra
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ShiftOp {
    /// shift left.
    Shl,
    /// shift right logical (zero-fill), for unsigned types.
    ShrL,
    /// shift right arithmetic (sign-fill), for signed types.
    ShrA,
}

/// Comparison operations.
///
/// Result is i32: 1 (true) or 0 (false).
///
/// TPCPU mapping: Ult -> ult, Ugt -> ugt, Ule -> ule, Uge -> uge,
///   Slt -> ilt, Sgt -> igt, Sle -> ile, Sge -> ige, Eq -> ieq, Ne -> ineq
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CmpOp {
    /// Unsigned less than
    Ult,
    /// Unsigned greater than
    Ugt,
    /// Unsigned less or equal.
    Ule,
    /// Unsigned greater or equal.
    Uge,
    /// Signed less than.
    Slt,
    /// Signed greater than.
    Sgt,
    /// Signed less or equal.
    Sle,
    /// Signed greater or equal.
    Sge,
    /// Equal (signed/unsigned agnostic).
    Eq,
    /// Not equal (signed/unsigned agnostic).
    Ne,
}

/// cast operation.
///
/// semantic of the conversion between two types
/// but the actual TPCPU opcode depends on source and destination sizes/signedness
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CastOp {
    /// zero-extend: small unsigned → larger unsigned.
    /// e.g. u8→u32 emits ze8, u16→u32 emits ze16.
    ZeroExt,
    /// Sign-extend: small signed → larger signed/unsigned.
    /// e.g. i8→i32 emits se8, i16→i32 emits se16.
    SignExt,
    /// Truncate: large → small. The backend masks the value.
    /// e.g. i32→i8: backend must ensure only low 8 bits matter.
    Trunc,
    /// Reinterpret between same-size types (int↔ptr, signed↔unsigned same size).
    /// No opcode needed on TPCPU for same-size.
    Bitcast,
}

/// A non-terminator instruction.
/// Each instruction either produces a value into a local slot,
/// or performs a side effect (store, call_void, memcpy, memset_zero).
/// The `result` field (when present) is the local where the output goes.
/// The `ty` field carries the type of the result or the type being operated on.
#[derive(Debug, Clone)]
pub enum Inst {
    /// Load a constant into a local.
    /// `%result = const <ty> <value>`
    Const {
        result: LocalId,
        ty: Type,
        value: Value,
    },

    /// Load the address of a global into a local.
    /// `%result = global_addr @name`
    /// Result type is always u32 (address).
    GlobalAddr { result: LocalId, name: String },

    /// Cast a value between types.
    /// `%result = cast <op> <ty_src> %src to <ty_dst>`
    Cast {
        result: LocalId,
        op: CastOp,
        ty_src: Type,
        src: Value,
        ty_dst: Type,
    },

    /// Binary arithmetic operation.
    /// `%result = <op> <ty> %lhs, %rhs`
    BinOp {
        result: LocalId,
        op: BinOp,
        ty: Type,
        lhs: Value,
        rhs: Value,
    },

    /// Bitwise binary operation.
    /// `%result = <op> <ty> %lhs, %rhs`
    BitOp {
        result: LocalId,
        op: BitOp,
        ty: Type,
        lhs: Value,
        rhs: Value,
    },

    /// Shift operation.
    /// `%result = <op> <ty> %value, %amount`
    Shift {
        result: LocalId,
        op: ShiftOp,
        ty: Type,
        value: Value,
        amount: Value,
    },

    /// Comparison operation.
    /// `%result = cmp_<op> <ty> %lhs, %rhs`
    /// Result is i32 (0 or 1).
    Cmp {
        result: LocalId,
        op: CmpOp,
        ty: Type,
        lhs: Value,
        rhs: Value,
    },

    /// Integer negation.
    /// `%result = neg <ty> %value`
    /// TPCPU: ineg.
    Neg {
        result: LocalId,
        ty: Type,
        value: Value,
    },

    /// Bitwise NOT (complement).
    /// `%result = bitnot <ty> %value`
    /// TPCPU: compl.
    BitNot {
        result: LocalId,
        ty: Type,
        value: Value,
    },

    /// Logical NOT.
    /// `%result = lognot <ty> %value`
    /// Result: 1 if value==0, 0 otherwise. Result type is i32.
    /// TPCPU: not.
    LogNot {
        result: LocalId,
        ty: Type,
        value: Value,
    },

    /// Allocate a stack slot for a local variable.
    /// `%result = alloca <ty>`
    /// Result type is ptr<ty>. The backend reserves space on the stack frame.
    Alloca { result: LocalId, ty: Type },

    /// Load a value from memory.
    /// `%result = load <ty> ptr %ptr`
    /// Reads sizeof(ty) bytes at the address in %ptr.
    /// TPCPU: mread8/mread16/mread32 + ze8/se8/ze16/se16 as needed.
    Load {
        result: LocalId,
        ty: Type,
        ptr: Value,
    },

    /// Store a value to memory.
    /// `store <ty> %value, ptr %ptr`
    /// Writes sizeof(ty) bytes at the address in %ptr.
    /// TPCPU: mwrite8/mwrite16/mwrite32.
    /// No result this is a side effect.
    Store { ty: Type, value: Value, ptr: Value },

    /// Get the address of a local variable.
    /// `%result = addr_of <ty> %local`
    /// Result type is ptr<ty>.
    /// TPCPU: computes bprel address of the local.
    AddrOf {
        result: LocalId,
        ty: Type,
        local: LocalId,
    },

    /// Get element pointer (array indexing).
    /// `%result = gep <elem_ty> ptr %base, i32 %index`
    /// Computes: base + index * sizeof(elem_ty).
    /// Result type is ptr<elem_ty>.
    /// TPCPU: imul (index * sizeof) then iadd (base + offset).
    Gep {
        result: LocalId,
        elem_ty: Type,
        base: Value,
        index: Value,
    },

    /// Get field address (struct field access).
    /// `%result = field_addr <struct_name> ptr %base, <field_index>`
    /// Computes: base + field_offset.
    /// Result type is ptr<field_type>.
    /// The backend must look up the field offset from struct definitions.
    FieldAddr {
        result: LocalId,
        struct_name: String,
        base: Value,
        field_index: u32,
    },

    /// Call a function with a return value.
    /// `%result = call <ret_ty> @fn_name(%arg1, %arg2, ...)`
    /// TPCPU: push args (reverse order), label call, pop args, result on stack top.
    Call {
        result: LocalId,
        ret_ty: Type,
        func_name: String,
        args: Vec<Value>,
    },

    /// Call a function without return value.
    /// `call_void @fn_name(%arg1, %arg2, ...)`
    CallVoid { func_name: String, args: Vec<Value> },

    /// Call through a function pointer.
    /// `%result = call_indirect <ret_ty> %fn_ptr(%arg1, ...)`
    /// TPCPU: push args, push fn_ptr value, call.
    CallIndirect {
        result: LocalId,
        ret_ty: Type,
        fn_ptr: Value,
        args: Vec<Value>,
    },

    /// Copy a value from one local to another.
    /// This is not SSA: it's a logical assignment.
    /// The backend may optimize this away.
    Copy { dst: LocalId, src: Value },

    /// Bulk memory copy (struct copy / memcpy).
    /// `memcopy ptr %dst, ptr %src, <size_bytes>`
    /// Copies `size` bytes from the address in %src to the address in %dst.
    /// The backend emits an inline TPCPU `blkcpy` instruction.
    /// No result — this is a side effect.
    MemCopy { dst: Value, src: Value, size: u32 },

    /// Emit raw TPCPU assembly inline.
    /// `asm "instruction text"`
    /// The string is emitted verbatim by the backend. No stack manipulation.
    InlineAsm { code: String },

    /// No operation.
    Nop,
    
    /// Float addition: `%dst = f32_add %lhs, %rhs`
    /// Backend emits: call __sf_add
    F32Add { dst: LocalId, lhs: Value, rhs: Value },
    /// Float subtraction: `%dst = f32_sub %lhs, %rhs`
    F32Sub { dst: LocalId, lhs: Value, rhs: Value },
    /// Float multiplication: `%dst = f32_mul %lhs, %rhs`
    F32Mul { dst: LocalId, lhs: Value, rhs: Value },
    /// Float division: `%dst = f32_div %lhs, %rhs`
    F32Div { dst: LocalId, lhs: Value, rhs: Value },
    /// Float negation: `%dst = f32_neg %src`
    F32Neg { dst: LocalId, src: Value },
    /// Float absolute value: `%dst = f32_abs %src`
    F32Abs { dst: LocalId, src: Value },
    /// Float modulo: `%dst = f32_fmod %lhs, %rhs`
    F32Fmod { dst: LocalId, lhs: Value, rhs: Value },

    // Float comparisons (result is I32: 1=true, 0=false)
    /// `%dst = f32_eq %lhs, %rhs`
    F32Eq { dst: LocalId, lhs: Value, rhs: Value },
    /// `%dst = f32_ne %lhs, %rhs`
    F32Ne { dst: LocalId, lhs: Value, rhs: Value },
    /// `%dst = f32_lt %lhs, %rhs`
    F32Lt { dst: LocalId, lhs: Value, rhs: Value },
    /// `%dst = f32_le %lhs, %rhs`
    F32Le { dst: LocalId, lhs: Value, rhs: Value },
    /// `%dst = f32_gt %lhs, %rhs`
    F32Gt { dst: LocalId, lhs: Value, rhs: Value },
    /// `%dst = f32_ge %lhs, %rhs`
    F32Ge { dst: LocalId, lhs: Value, rhs: Value },

    // Float conversions
    /// `%dst = i32_to_f32 %src` (int -> float)
    I32ToF32 { dst: LocalId, src: Value },
    /// `%dst = f32_to_i32 %src` (float -> int, truncate toward zero)
    F32ToI32 { dst: LocalId, src: Value },

    // Float math functions
    /// `%dst = f32_sqrt %src`
    F32Sqrt { dst: LocalId, src: Value },
    /// `%dst = f32_floor %src`
    F32Floor { dst: LocalId, src: Value },
    /// `%dst = f32_ceil %src`
    F32Ceil { dst: LocalId, src: Value },
    /// `%dst = f32_round %src`
    F32Round { dst: LocalId, src: Value },
}

/// A terminator instruction that ends a basic block.
/// Every block must end with exactly one terminator.
#[derive(Debug, Clone)]
pub enum Terminator {
    /// Return from function with a value.
    /// `ret <ty> %value`
    /// TPCPU: value on stack top, then ret (restore sbp+pc).
    Ret { ty: Type, value: Value },

    /// Return from void function.
    /// `ret void`
    /// TPCPU: ret.
    RetVoid,

    /// Unconditional jump.
    /// `jump label %target`
    /// TPCPU: push label addr, jmp.
    Jump { target: BlockId },

    /// Conditional branch.
    /// `branch i32 %cond, label %then, label %else`
    /// If cond != 0: jump to then_block. Else: jump to else_block.
    /// TPCPU: push then/else addr, jnz or jz.
    Branch {
        cond: Value,
        then_block: BlockId,
        else_block: BlockId,
    },

    /// Switch / multi-way branch.
    /// `switch i32 %discr, [val => label, ...], default label %default`
    /// TPCPU: dispatch table or sequence of cmp+jmp.
    Switch {
        discr: Value,
        cases: Vec<(Const, BlockId)>,
        default: BlockId,
    },
}

/// Re-export Const for use in Terminator::Switch.
pub use crate::value::Const;
