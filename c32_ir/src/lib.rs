//! # C32 IR
//!
pub mod block;
pub mod func;
pub mod global;
pub mod inst;
pub mod program;
pub mod r#struct;
pub mod validate;
mod validate_inst;
pub mod value;

pub use block::Block;
pub use c32_ir_base::{BlockId, FuncId, GlobalId, LocalId, Type};
pub use func::{Function, Local};
pub use global::{Global, GlobalInit};
pub use inst::{BinOp, BitOp, CastOp, CmpOp, Inst, ShiftOp, Terminator};
pub use program::Program;
pub use r#struct::{StructDef, StructField};
pub use value::{Const, Value};

#[cfg(test)]
mod tests;
