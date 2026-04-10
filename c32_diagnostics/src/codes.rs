#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorCode {
    UnsupportedType,
    TypeMismatch,
    UndeclaredIdent,
    ImplicitFunctionDecl,
    NoMember,
    UnknownTypeName,
    NotAStructOrUnion,
    UnsupportedExpr,
    UnsupportedStmt,
    UnsupportedOp,
    InternalError,
    ValidationError,
    PragmaInvalid,
    ReconcileConflict,
}

impl ErrorCode {
    pub fn group(self) -> &'static str {
        match self {
            ErrorCode::UnsupportedType => "unsupported-type",
            ErrorCode::TypeMismatch => "incompatible-types",
            ErrorCode::UndeclaredIdent => "undeclared-identifier",
            ErrorCode::ImplicitFunctionDecl => "implicit-function-declaration",
            ErrorCode::NoMember => "no-member",
            ErrorCode::UnknownTypeName => "unknown-type-name",
            ErrorCode::NotAStructOrUnion => "not-a-struct-or-union",
            ErrorCode::UnsupportedExpr => "unsupported-expression",
            ErrorCode::UnsupportedStmt => "unsupported-statement",
            ErrorCode::UnsupportedOp => "invalid-operands",
            ErrorCode::InternalError => "internal-error",
            ErrorCode::ValidationError => "ir-validation",
            ErrorCode::PragmaInvalid => "pragma",
            ErrorCode::ReconcileConflict => "conflicting-declaration",
        }
    }
}

impl std::fmt::Display for ErrorCode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.group())
    }
}
