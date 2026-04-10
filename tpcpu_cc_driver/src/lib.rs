//! TPCPU C Compiler Driver
//!
//! This is the main entry point for the TPCPU C compiler.
//! orchestrates the frontend and prepares for backend code generation.
pub(crate) mod embedded;
pub mod compile;
pub mod compile_multi;
pub mod compile_types;
pub mod merge;
pub mod reconcile;

pub use compile::CompileResult;
