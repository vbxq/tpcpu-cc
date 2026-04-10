use c32_ir::{FuncId, LocalId, Type};
use std::error::Error;
use std::fmt::{Display, Formatter};

pub type BackendResult<T> = Result<T, BackendError>;

#[derive(Debug)]
pub enum BackendError {
    MissingStruct(String),
    MissingField {
        struct_name: String,
        field_index: u32,
    },
    MissingLocal {
        func: FuncId,
        local: LocalId,
    },
    MissingEntry(String),
    UnsupportedType(String),
    UnsupportedInst(String),
    UnsupportedTerminator(String),
    UnsupportedValue(String),
    InvalidProgram(String),
    InvalidFrame(String),
    UnsupportedReturnType(Type),
}

impl Display for BackendError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            BackendError::MissingStruct(name) => {
                write!(f, "backend: missing struct definition '{}'", name)
            }
            BackendError::MissingField {
                struct_name,
                field_index,
            } => write!(
                f,
                "backend: struct '{}' has no field index {}",
                struct_name, field_index
            ),
            BackendError::MissingLocal { func, local } => write!(
                f,
                "backend: missing local {:?} in function {:?}",
                local, func
            ),
            BackendError::MissingEntry(name) => {
                write!(f, "backend: entry function '{}' not found", name)
            }
            BackendError::UnsupportedType(msg) => write!(f, "backend: unsupported type: {}", msg),
            BackendError::UnsupportedInst(msg) => {
                write!(f, "backend: unsupported instruction: {}", msg)
            }
            BackendError::UnsupportedTerminator(msg) => {
                write!(f, "backend: unsupported terminator: {}", msg)
            }
            BackendError::UnsupportedValue(msg) => {
                write!(f, "backend: unsupported value: {}", msg)
            }
            BackendError::InvalidProgram(msg) => write!(f, "backend: invalid program: {}", msg),
            BackendError::InvalidFrame(msg) => write!(f, "backend: invalid frame: {}", msg),
            BackendError::UnsupportedReturnType(ty) => {
                write!(f, "backend: unsupported return type for ABI 6B: {:?}", ty)
            }
        }
    }
}

impl Error for BackendError {}
