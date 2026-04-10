use clang_sys::CXCursorKind;

// NOTE: the former IMPLICIT_CAST_EXPR_KIND = 5 was removed because its numeric value collides with CXCursor_EnumDecl (= 5).  
// Clang does not expose a public  CXCursor_ImplicitCastExpr constant; implicit casts arrive as CXCursor_UnexposedExpr or are transparent wrappers already handled in expression lowering.
const MEMBER_REF_FIELD_MARKER: i32 = 102;
const UNEXPOSED_EXPR_MARKER: i32 = 100;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CursorKind {
    StructDecl,
    UnionDecl,
    FieldDecl,
    FunctionDecl,
    VarDecl,
    ParmDecl,
    DeclStmt,
    CompoundStmt,
    IfStmt,
    WhileStmt,
    ForStmt,
    DoStmt,
    SwitchStmt,
    CaseStmt,
    DefaultStmt,
    BreakStmt,
    ContinueStmt,
    ReturnStmt,
    LabelStmt,
    GotoStmt,
    BinaryOperator,
    CompoundAssignOperator,
    ConditionalOperator,
    UnaryOperator,
    UnaryExpr,
    CStyleCastExpr,
    ArraySubscriptExpr,
    MemberRefExpr,
    DeclRefExpr,
    TypeRef,
    IntegerLiteral,
    FloatingLiteral,
    StringLiteral,
    CharacterLiteral,
    ParenExpr,
    InitListExpr,
    ImplicitCastExpr,
    UnexposedExpr,
    CallExpr,
    EnumDecl,
    EnumConstantDecl,
    TypedefDecl,
    NullStmt,
    GCCAsmStmt,
    Unknown(i32),
}

impl From<CXCursorKind> for CursorKind {
    fn from(kind: CXCursorKind) -> Self {
        use clang_sys::*;

        if kind == CXCursor_StructDecl {
            CursorKind::StructDecl
        } else if kind == CXCursor_UnionDecl {
            CursorKind::UnionDecl
        } else if kind == CXCursor_FieldDecl {
            CursorKind::FieldDecl
        } else if kind == CXCursor_FunctionDecl {
            CursorKind::FunctionDecl
        } else if kind == CXCursor_VarDecl {
            CursorKind::VarDecl
        } else if kind == CXCursor_ParmDecl {
            CursorKind::ParmDecl
        } else if kind == CXCursor_DeclStmt {
            CursorKind::DeclStmt
        } else if kind == CXCursor_CompoundStmt {
            CursorKind::CompoundStmt
        } else if kind == CXCursor_IfStmt {
            CursorKind::IfStmt
        } else if kind == CXCursor_WhileStmt {
            CursorKind::WhileStmt
        } else if kind == CXCursor_ForStmt {
            CursorKind::ForStmt
        } else if kind == CXCursor_DoStmt {
            CursorKind::DoStmt
        } else if kind == CXCursor_SwitchStmt {
            CursorKind::SwitchStmt
        } else if kind == CXCursor_CaseStmt {
            CursorKind::CaseStmt
        } else if kind == CXCursor_DefaultStmt {
            CursorKind::DefaultStmt
        } else if kind == CXCursor_BreakStmt {
            CursorKind::BreakStmt
        } else if kind == CXCursor_ContinueStmt {
            CursorKind::ContinueStmt
        } else if kind == CXCursor_ReturnStmt {
            CursorKind::ReturnStmt
        } else if kind == CXCursor_LabelStmt {
            CursorKind::LabelStmt
        } else if kind == CXCursor_GotoStmt {
            CursorKind::GotoStmt
        } else if kind == CXCursor_BinaryOperator {
            CursorKind::BinaryOperator
        } else if kind == CXCursor_CompoundAssignOperator {
            CursorKind::CompoundAssignOperator
        } else if kind == CXCursor_ConditionalOperator {
            CursorKind::ConditionalOperator
        } else if kind == CXCursor_UnaryOperator {
            CursorKind::UnaryOperator
        } else if kind == CXCursor_UnaryExpr {
            CursorKind::UnaryExpr
        } else if kind == CXCursor_CStyleCastExpr {
            CursorKind::CStyleCastExpr
        } else if kind == CXCursor_ArraySubscriptExpr {
            CursorKind::ArraySubscriptExpr
        } else if kind == CXCursor_MemberRefExpr {
            CursorKind::MemberRefExpr
        } else if kind == CXCursor_DeclRefExpr {
            CursorKind::DeclRefExpr
        } else if kind == CXCursor_TypeRef {
            CursorKind::TypeRef
        } else if kind == CXCursor_IntegerLiteral {
            CursorKind::IntegerLiteral
        } else if kind == CXCursor_FloatingLiteral {
            CursorKind::FloatingLiteral
        } else if kind == CXCursor_StringLiteral {
            CursorKind::StringLiteral
        } else if kind == CXCursor_CharacterLiteral {
            CursorKind::CharacterLiteral
        } else if kind == CXCursor_ParenExpr {
            CursorKind::ParenExpr
        } else if kind == CXCursor_InitListExpr {
            CursorKind::InitListExpr
        } else if kind == CXCursor_EnumDecl {
            // NOTE: CXCursor_EnumDecl = 5 shares its numeric value with the
            // former IMPLICIT_CAST_EXPR_KIND hack. EnumDecl must be checked first so that enum declarations are not silently swallowed.
            CursorKind::EnumDecl
        } else if kind == CXCursor_EnumConstantDecl {
            CursorKind::EnumConstantDecl
        } else if kind == CXCursor_UnexposedExpr {
            CursorKind::UnexposedExpr
        } else if kind == CXCursor_CallExpr {
            CursorKind::CallExpr
        } else if kind == CXCursor_TypedefDecl {
            CursorKind::TypedefDecl
        } else if kind == 230 {
            // CXCursor_NullStmt = 230
            CursorKind::NullStmt
        } else if kind == 215 {
            // CXCursor_AsmStmt / CXCursor_GccAsmStmt = 215
            CursorKind::GCCAsmStmt
        } else {
            CursorKind::Unknown(kind)
        }
    }
}

impl CursorKind {
    pub fn is_member_ref_field_marker(self) -> bool {
        matches!(
            self,
            CursorKind::MemberRefExpr | CursorKind::Unknown(MEMBER_REF_FIELD_MARKER)
        )
    }

    pub fn is_unexposed_expr_marker(self) -> bool {
        matches!(self, CursorKind::Unknown(UNEXPOSED_EXPR_MARKER))
    }

    pub fn is_expr_passthrough(self) -> bool {
        matches!(
            self,
            CursorKind::DeclRefExpr
                | CursorKind::TypeRef
                | CursorKind::IntegerLiteral
                | CursorKind::FloatingLiteral
                | CursorKind::StringLiteral
                | CursorKind::CharacterLiteral
                | CursorKind::ParenExpr
                | CursorKind::InitListExpr
                | CursorKind::ImplicitCastExpr
                | CursorKind::UnexposedExpr
                | CursorKind::MemberRefExpr
                | CursorKind::UnaryExpr
        )
    }
}
