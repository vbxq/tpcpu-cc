//! type conversion from Clang to C32

use crate::errors::{LoweringError, LoweringResult};
use c32_ir_base::Type;
use std::collections::HashMap;

// Re-export items from types_fn so external callers using crate::types::X still work.
pub use crate::types_fn::{get_function_params, get_return_type};
pub use crate::types_fn::{get_function_params_ctx, get_return_type_ctx};
pub(crate) use crate::types_fn::parse_array_of_function_pointer_type_ctx;
pub(crate) use crate::types_fn::parse_function_pointer_type_ctx;

/// convert a Clang type spelling to C32 type.
/// uses an empty typedef map; prefer `clang_type_to_c32_ctx` when typedefs are available
pub fn clang_type_to_c32(type_spelling: &str) -> LoweringResult<Type> {
    static EMPTY: std::sync::LazyLock<HashMap<String, Type>> =
        std::sync::LazyLock::new(HashMap::new);
    clang_type_to_c32_ctx(type_spelling, &EMPTY)
}

/// convert a Clang type spelling to C32 type, with typedef resolution.
pub fn clang_type_to_c32_ctx(
    type_spelling: &str,
    typedef_map: &HashMap<String, Type>,
) -> LoweringResult<Type> {
    let spelling = type_spelling.trim();

    // strip type qualifiers (const, volatile, restrict)
    // TPCPU has no hardware-enforced const, so we just drop them
    let spelling = strip_qualifiers(spelling);

    // handle function pointer types: "ret (*)(param1, param2, ...)"
    // clang canonical spelling is e.g. "int (*)(int)" or "void (*)(int, int)"
    if let Some(fnptr_array) = parse_array_of_function_pointer_type_ctx(&spelling, typedef_map)? {
        return Ok(fnptr_array);
    }

    if let Some(fnptr) = parse_function_pointer_type_ctx(&spelling, typedef_map)? {
        return Ok(fnptr);
    }

    // handle pointer types, support simple pointers only (e.g., "int *", "int *")
    if spelling.ends_with('*') {
        let pointee_type = spelling[..spelling.len() - 1].trim();
        let pointee = clang_type_to_c32_ctx(pointee_type, typedef_map)?;
        return Ok(Type::Ptr(Box::new(pointee)));
    }

    // array types; support fixed-size arrays only
    if spelling.ends_with(']') {
        return crate::types_fn::parse_array_type_ctx(&spelling, typedef_map);
    }

    // handle basic types
    match spelling.as_str() {
        "void" => Ok(Type::Void),
        "char" | "signed char" => Ok(Type::I8),
        "unsigned char" => Ok(Type::U8),
        "short" | "short int" | "signed short" | "signed short int" => Ok(Type::I16),
        "unsigned short" | "unsigned short int" => Ok(Type::U16),
        "int" | "long" | "signed int" | "signed long" | "long int" | "signed long int" => {
            Ok(Type::I32)
        }
        "unsigned" | "unsigned int" | "unsigned long" | "unsigned long int" => Ok(Type::U32),

        "float" => Ok(Type::F32),
        "double" | "long double" => Err(LoweringError::UnsupportedType(format!(
            "use of type '{}' is not supported; use 'float'",
            spelling
        ))),
        "long long" | "unsigned long long" => Err(LoweringError::UnsupportedType(format!(
            "use of type '{}' is not supported; all integer types are 32-bit",
            spelling
        ))),

        _ => {
            // could be a struct type: "struct Name"
            if spelling.starts_with("struct ") {
                let struct_name = spelling["struct ".len()..].trim();
                if struct_name.is_empty() {
                    return Err(LoweringError::UnsupportedType(format!(
                        "struct type missing name: {}",
                        spelling
                    )));
                }
                return Ok(Type::Struct(struct_name.to_string()));
            }
            // union type: "union Name", uses Type::Struct with same lookup
            if spelling.starts_with("union ") {
                let union_name = spelling["union ".len()..].trim();
                if union_name.is_empty() || union_name.starts_with("(anonymous") {
                    return Err(LoweringError::UnsupportedType(format!(
                        "anonymous union type should be handled by caller: {}",
                        spelling
                    )));
                }
                return Ok(Type::Struct(union_name.to_string()));
            }
            // anonymous struct type
            if spelling.starts_with("struct ") {
                let struct_name = spelling["struct ".len()..].trim();
                if struct_name.starts_with("(anonymous") {
                    return Err(LoweringError::UnsupportedType(format!(
                        "anonymous struct type should be handled by caller: {}",
                        spelling
                    )));
                }
            }
            // enum types: "enum Name" -> represented as I32
            if spelling.starts_with("enum ") {
                return Ok(Type::I32);
            }
            // check typedef map for bare typedef names (example typedef'd nonymous unions/structs/enums where clang's canonical type spelling is the typedef name without struct/union/enum prefix)
            if let Some(ty) = typedef_map.get(spelling.as_str()) {
                return Ok(ty.clone());
            }
            Err(LoweringError::UnsupportedType(format!(
                "type not supported: {}",
                spelling
            )))
        }
    }
}

/// strip C type qualifiers that have no effect on TPCPU code generation.
fn strip_qualifiers(s: &str) -> String {
    let mut result = s.to_string();
    let mut changed = true;
    while changed {
        changed = false;
        // strip leading qualifiers: "const int" -> "int"
        for qual in &["const ", "volatile ", "restrict ", "_Atomic "] {
            if result.starts_with(qual) {
                result = result[qual.len()..].to_string();
                changed = true;
            }
        }
        // strip trailing qualifiers: "char *const" -> "char *", "int const" -> "int"
        for qual in &["const", "volatile", "restrict", "_Atomic"] {
            if result.ends_with(qual) {
                let before = &result[..result.len() - qual.len()];
                let trimmed = before.trim_end();
                // only strip if preceded by '*' or space (avoid stripping from words)
                if trimmed.ends_with('*') || trimmed.ends_with(' ') || trimmed.is_empty() {
                    result = trimmed.to_string();
                    changed = true;
                }
            }
        }
    }
    result
}

/// parse a C integer token (handles hex 0x prefix, octal 0 prefix, and suffixes u/U/l/L).
/// shared utility used by stmt.rs and globals.rs to parse integer literals from tokenized source when cursor.spelling() is insufficient
pub fn parse_int_token(token: &str) -> Option<i64> {
    let s: String = token
        .chars()
        .filter(|c| !matches!(c, 'u' | 'U' | 'l' | 'L'))
        .collect();
    if s.starts_with("0x") || s.starts_with("0X") {
        i64::from_str_radix(&s[2..], 16).ok()
    } else if s.starts_with('0') && s.len() > 1 && s.chars().all(|c| c.is_ascii_digit()) {
        i64::from_str_radix(&s[1..], 8).ok()
    } else {
        s.parse().ok()
    }
}
