/// Lightweight typed identifiers.
///
/// All IDs are `u32` wrappers. They are copyable, hashable, and cheap. they index into the corresponding vectors in `Program`.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct FuncId(pub u32);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct BlockId(pub u32);

/// Identifies a local variable (slot) within a function.
/// Locals include function parameters and locally-declared variables.
/// Each local has a fixed type and occupies a fixed slot on the stack frame.
/// There are no phi-nodes: this is not SSA (but we're kind of SSA like :))
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct LocalId(pub u32);

/// Identifies a global variable or named constant data.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct GlobalId(pub u32);
