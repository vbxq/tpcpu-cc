//! # C32 IR Base, IDs and Type System
//! Foundation types shared across all C32 IR crates.
//! Typed IDs (FuncId, BlockId, LocalId, GlobalId)
//! Type system (void, i8..u32, ptr, array, struct, fnptr)
pub mod ids;
pub mod types;

pub use ids::{BlockId, FuncId, GlobalId, LocalId};
pub use types::{common_type, use_unsigned_op, use_unsigned_unary, Type};
