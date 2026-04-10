/// struct type definitions with computed layout.

/// A field within a struct.
#[derive(Debug, Clone)]
pub struct StructField {
    pub name: String,
    pub ty: c32_ir_base::Type,
    pub offset: u32,
}

/// A struct type definition.
/// # important!
/// - `fields` are in declaration order with computed byte offsets.
/// - `size` is the total size including trailing padding.
/// - `align` is the maximum alignment of all fields.
/// - for unions: all fields have offset 0, size = max field size.
#[derive(Debug, Clone)]
pub struct StructDef {
    pub name: String,
    pub fields: Vec<StructField>,
    pub size: u32,
    pub align: u32,
    /// True if this is a union (all fields at offset 0).
    pub is_union: bool,
}
