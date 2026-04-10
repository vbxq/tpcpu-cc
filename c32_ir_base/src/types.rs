// i know this is duplicated from c32_ir, i'll fix
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Type {
    Void,
    I8,
    U8,
    I16,
    U16,
    I32,
    U32,
    F32,
    Ptr(Box<Type>),
    Array(Box<Type>, u64),
    Struct(String),
    FnPtr { params: Vec<Type>, ret: Box<Type> },
}

impl Type {
    pub fn size(&self) -> u32 {
        match self {
            Type::Void => 0,
            Type::I8 | Type::U8 => 1,
            Type::I16 | Type::U16 => 2,
            Type::I32 | Type::U32 | Type::F32 => 4,
            Type::Ptr(_) => 4,
            Type::FnPtr { .. } => 4,
            Type::Array(inner, n) => inner.size() * (*n as u32),
            Type::Struct(_) => 0,
        }
    }
    
    pub fn align(&self) -> u32 {
        match self {
            Type::Void => 1,
            Type::I8 | Type::U8 => 1,
            Type::I16 | Type::U16 => 2,
            Type::I32 | Type::U32 | Type::F32 => 4,
            Type::Ptr(_) => 4,
            Type::FnPtr { .. } => 4,
            Type::Array(inner, _) => inner.align(),
            Type::Struct(_) => 0,
        }
    }

    pub fn is_integer(&self) -> bool {
        matches!(
            self,
            Type::I8 | Type::U8 | Type::I16 | Type::U16 | Type::I32 | Type::U32
        )
    }
    
    pub fn is_float(&self) -> bool {
        matches!(self, Type::F32)
    }

    pub fn is_signed(&self) -> bool {
        matches!(self, Type::I8 | Type::I16 | Type::I32)
    }

    pub fn is_unsigned(&self) -> bool {
        matches!(
            self,
            Type::U8 | Type::U16 | Type::U32 | Type::Ptr(_) | Type::FnPtr { .. }
        )
    }
    
    pub fn is_pointer(&self) -> bool {
        matches!(self, Type::Ptr(_) | Type::FnPtr { .. })
    }

    pub fn c_name(&self) -> String {
        match self {
            Type::Void => "void".to_string(),
            Type::I8 => "char".to_string(),
            Type::U8 => "unsigned char".to_string(),
            Type::I16 => "short".to_string(),
            Type::U16 => "unsigned short".to_string(),
            Type::I32 => "int".to_string(),
            Type::U32 => "unsigned int".to_string(),
            Type::F32 => "float".to_string(),
            Type::Ptr(inner) => format!("{}*", inner.c_name()),
            Type::Array(inner, n) => format!("{}[{}]", inner.c_name(), n),
            Type::Struct(name) => format!("struct {}", name),
            Type::FnPtr { .. } => "function pointer".to_string(),
        }
    }
}

pub fn use_unsigned_op(lhs: &Type, rhs: &Type) -> bool {
    lhs.is_unsigned() || rhs.is_unsigned()
}

pub fn use_unsigned_unary(ty: &Type) -> bool {
    ty.is_unsigned()
}

pub fn common_type(a: &Type, b: &Type) -> Type {
    if a == b {
        return a.clone();
    }
    if a.is_pointer() {
        return a.clone();
    }
    if b.is_pointer() {
        return b.clone();
    }
    if a.is_float() || b.is_float() {
        return Type::F32;
    }
    let sa = a.size();
    let sb = b.size();
    let (pa, psa) = if sa < 4 { (Type::I32, 4) } else { (a.clone(), sa) };
    let (pb, psb) = if sb < 4 { (Type::I32, 4) } else { (b.clone(), sb) };
    if psa > psb {
        pa
    } else if psb > psa {
        pb
    } else {
        if pa.is_unsigned() || pb.is_unsigned() {
            match psa {
                4 => Type::U32,
                _ => pa,
            }
        } else {
            pa
        }
    }
}
