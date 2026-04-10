/// C32 type system.
///
/// all types correspond to C freestanding types on a 32-bit target (ILP32)
///
/// pointers are always 4 bytes. no i64/u64, but we have soft float

/// A C32 type.
///
/// # Invariants
/// - All pointers are 32-bit (4 bytes, align 4).
/// - `Ptr`, `Array`, `Struct`, `FnPtr` are the compound types.
/// - no generics, or fat pointers.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Type {
    /// `void`, zero-sized, used for function return types.
    Void,

    /// `signed char` (1 byte).
    I8,
    /// `unsigned char` (1 byte).
    U8,
    /// `signed short` (2 bytes).
    I16,
    /// `unsigned short` (2 bytes).
    U16,
    /// `signed int` / `signed long` in ILP32 (4 bytes).
    I32,
    /// `unsigned int` / `unsigned long` in ILP32 (4 bytes).
    U32,

    /// Pointer to another type. Always 4 bytes.
    ///
    /// The inner type determines the size of the pointed-to value
    /// for load/store operations, but the pointer itself is always 32-bit.
    Ptr(Box<Type>),

    /// Fixed-size array: `[T; N]`.
    ///
    /// Size = sizeof(T) * N. Align = alignof(T).
    Array(Box<Type>, u64),

    /// Named struct type. Size and offsets are computed externally.
    ///
    /// The string is the struct name, used to look up layout info.
    Struct(String),

    /// Function pointer: `fn(params) -> ret`.
    ///
    /// Always 4 bytes (a single address). The signature is carried
    /// for type-checking purposes only.
    FnPtr { params: Vec<Type>, ret: Box<Type> },
}

impl Type {
    /// Returns the size in bytes of this type on a 32-bit target.
    ///
    /// For `Struct`, returns 0 — the actual size must be looked up
    /// from the program's struct definitions.
    pub fn size(&self) -> u32 {
        match self {
            Type::Void => 0,
            Type::I8 | Type::U8 => 1,
            Type::I16 | Type::U16 => 2,
            Type::I32 | Type::U32 => 4,
            Type::Ptr(_) => 4,
            Type::FnPtr { .. } => 4,
            Type::Array(inner, n) => inner.size() * (*n as u32),
            Type::Struct(_) => 0, // must be resolved from struct defs
        }
    }

    /// Returns the natural alignment of this type on a 32-bit target.
    ///
    /// For `Struct`, returns 0 — the actual alignment must be looked up
    /// from the program's struct definitions.
    pub fn align(&self) -> u32 {
        match self {
            Type::Void => 1,
            Type::I8 | Type::U8 => 1,
            Type::I16 | Type::U16 => 2,
            Type::I32 | Type::U32 => 4,
            Type::Ptr(_) => 4,
            Type::FnPtr { .. } => 4,
            Type::Array(inner, _) => inner.align(),
            Type::Struct(_) => 0, // must be resolved from struct defs
        }
    }

    /// Returns true if this is an integer type (i8, u8, i16, u16, i32, u32).
    pub fn is_integer(&self) -> bool {
        matches!(
            self,
            Type::I8 | Type::U8 | Type::I16 | Type::U16 | Type::I32 | Type::U32
        )
    }

    /// Returns true if this type is signed.
    ///
    /// Returns false for non-integer types and pointers.
    pub fn is_signed(&self) -> bool {
        matches!(self, Type::I8 | Type::I16 | Type::I32)
    }

    /// Returns true if this is a pointer type (Ptr or FnPtr).
    pub fn is_pointer(&self) -> bool {
        matches!(self, Type::Ptr(_) | Type::FnPtr { .. })
    }
}
