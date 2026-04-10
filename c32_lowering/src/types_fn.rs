//! function-related type parsing: return types, function params, array types, function pointers

use crate::errors::{LoweringError, LoweringResult};
use c32_ir_base::Type;
use std::collections::HashMap;

use crate::types::clang_type_to_c32_ctx;

// Keep non-ctx versions for external callers (tests, etc.)
#[allow(unused_imports)]
use crate::types::clang_type_to_c32;

/// parse an array type spelling like "int [4]" or "int[4]"
#[allow(dead_code)]
pub(crate) fn parse_array_type(spelling: &str) -> LoweringResult<Type> {
    static EMPTY: std::sync::LazyLock<HashMap<String, Type>> =
        std::sync::LazyLock::new(HashMap::new);
    parse_array_type_ctx(spelling, &EMPTY)
}

/// parse an array type spelling with typedef resolution.
pub(crate) fn parse_array_type_ctx(spelling: &str, typedef_map: &HashMap<String, Type>) -> LoweringResult<Type> {
    let first_bracket = spelling.find('[').ok_or_else(|| {
        LoweringError::UnsupportedType(format!("malformed array type: {}", spelling))
    })?;
    let element_spelling = spelling[..first_bracket].trim();
    if element_spelling.is_empty() {
        return Err(LoweringError::UnsupportedType(format!(
            "array type missing element type: {}",
            spelling
        )));
    }

    let mut dims = Vec::new();
    let mut rest = spelling[first_bracket..].trim();
    while !rest.is_empty() {
        if !rest.starts_with('[') {
            return Err(LoweringError::UnsupportedType(format!(
                "malformed array suffix: {}",
                spelling
            )));
        }
        let bracket_end = rest.find(']').ok_or_else(|| {
            LoweringError::UnsupportedType(format!("malformed array type: {}", spelling))
        })?;
        let size_str = rest[1..bracket_end].trim();
        if size_str.is_empty() {
            dims.push(None);
        } else {
            let size: u64 = size_str.parse().map_err(|_| {
                LoweringError::UnsupportedType(format!(
                    "variable length array (VLA) not supported: {}",
                    spelling
                ))
            })?;
            dims.push(Some(size));
        }
        rest = rest[bracket_end + 1..].trim();
    }

    let mut ty = clang_type_to_c32_ctx(element_spelling, typedef_map)?;
    for dim in dims.into_iter().rev() {
        ty = match dim {
            Some(size) => Type::Array(Box::new(ty), size),
            None => Type::Ptr(Box::new(ty)),
        };
    }

    Ok(ty)
}

/// get the return type from a function type spelling
pub fn get_return_type(type_spelling: &str) -> LoweringResult<Type> {
    static EMPTY: std::sync::LazyLock<HashMap<String, Type>> =
        std::sync::LazyLock::new(HashMap::new);
    get_return_type_ctx(type_spelling, &EMPTY)
}

/// get the return type from a function type spelling, with typedef resolution.
pub fn get_return_type_ctx(
    type_spelling: &str,
    typedef_map: &HashMap<String, Type>,
) -> LoweringResult<Type> {
    // Detect function returning function pointer:
    // Clang canonical form: "ret_type (*(func_params))(fnptr_params)"
    // example: "void (*(const char *))(struct tfctx *)"
    // return type is: "ret_type (*)(fnptr_params)"
    if let Some(star_paren) = type_spelling.find("(*") {
        // check if this is "ret (*)(params)" (plain fnptr, not a function returning fnptr) vs "ret (*(func_params))(fnptr_params)" (function returning fnptr)
        let after_star = &type_spelling[star_paren + 2..];
        if after_star.starts_with('(') {
            // this is "ret (*(func_params))(fnptr_params)", function returning fnptr
            // find matching ')' for the inner parens
            let mut depth = 0;
            let mut inner_end = None;
            for (i, c) in after_star.char_indices() {
                match c {
                    '(' => depth += 1,
                    ')' => {
                        depth -= 1;
                        if depth == 0 {
                            inner_end = Some(i);
                            break;
                        }
                    }
                    _ => {}
                }
            }
            if let Some(ie) = inner_end {
                // after the inner close paren, should be ")(fnptr_params)"
                let remainder = &after_star[ie + 1..];
                if remainder.starts_with(')') {
                    // reconstruct the fnptr return type: "ret (*)(fnptr_params)"
                    let ret_prefix = type_spelling[..star_paren].trim();
                    let fnptr_params = &remainder[1..]; // "(fnptr_params)"
                    let fnptr_spelling = format!("{} (*){}", ret_prefix, fnptr_params);
                    return clang_type_to_c32_ctx(&fnptr_spelling, typedef_map);
                }
            }
        }
    }

    if let Some(paren_pos) = type_spelling.find('(') {
        let ret_str = type_spelling[..paren_pos].trim();
        if ret_str.is_empty() {
            return Ok(Type::Void);
        }
        clang_type_to_c32_ctx(ret_str, typedef_map)
    } else {
        clang_type_to_c32_ctx(type_spelling, typedef_map)
    }
}

/// extract parameter types from function type spelling
pub fn get_function_params(type_spelling: &str) -> LoweringResult<Vec<Type>> {
    static EMPTY: std::sync::LazyLock<HashMap<String, Type>> =
        std::sync::LazyLock::new(HashMap::new);
    get_function_params_ctx(type_spelling, &EMPTY)
}

/// extract parameter types from function type spelling, with typedef resolution.
pub fn get_function_params_ctx(
    type_spelling: &str,
    typedef_map: &HashMap<String, Type>,
) -> LoweringResult<Vec<Type>> {
    if let Some(paren_pos) = type_spelling.find('(') {
        let args_end = type_spelling.rfind(')').ok_or_else(|| {
            LoweringError::UnsupportedType(format!(
                "malformed function type (missing closing paren): {}",
                type_spelling
            ))
        })?;
        let args_str = &type_spelling[paren_pos + 1..args_end];

        if args_str.trim().is_empty() || args_str.trim() == "void" {
            return Ok(vec![]);
        }

        let mut result = Vec::new();
        for s in args_str.split(',') {
            let ty = clang_type_to_c32_ctx(s.trim(), typedef_map).map_err(|e| {
                LoweringError::UnsupportedType(format!(
                    "unsupported parameter type '{}' in function type '{}': {}",
                    s.trim(),
                    type_spelling,
                    e
                ))
            })?;
            result.push(ty);
        }
        Ok(result)
    } else {
        Ok(vec![])
    }
}

/// try to parse a function pointer type spelling.
/// Clang canonical spellings for function pointers look like:
///   "int (*)(int)"
///   "void (*)(int, int)"
///   "int (*)()"
/// Returns Ok(Some(FnPtr { .. })) if it matches, Ok(None) if it doesn't look like a function pointer, or Err if the spelling is malformed.
#[allow(dead_code)]
pub(crate) fn parse_function_pointer_type(spelling: &str) -> LoweringResult<Option<Type>> {
    static EMPTY: std::sync::LazyLock<HashMap<String, Type>> =
        std::sync::LazyLock::new(HashMap::new);
    parse_function_pointer_type_ctx(spelling, &EMPTY)
}

/// Parse function pointer type with typedef resolution.
pub(crate) fn parse_function_pointer_type_ctx(
    spelling: &str,
    typedef_map: &HashMap<String, Type>,
) -> LoweringResult<Option<Type>> {
    // look for the "(*)" or "(*volatile)" or "(*const)" pattern
    let star_paren = match spelling.find("(*") {
        Some(pos) => pos,
        None => return Ok(None),
    };

    // find the closing ')' of the "(*...)" group
    let after_star = &spelling[star_paren + 2..];
    let close_paren = match after_star.find(')') {
        Some(pos) => pos,
        None => return Ok(None),
    };
    // check that the content between (* and ) is empty or just qualifiers
    let inner = after_star[..close_paren].trim();
    if !inner.is_empty()
        && !matches!(
            inner,
            "volatile" | "const" | "restrict" | "_Atomic"
        )
    {
        // not a function pointer (could be e.g. a named function pointer param)
        return Ok(None);
    }

    // return type is everything before "(*...)"
    let ret_str = spelling[..star_paren].trim();
    let ret_ty = if ret_str.is_empty() {
        Type::Void
    } else {
        clang_type_to_c32_ctx(ret_str, typedef_map)?
    };

    // parameter are in the parentheses after "(*...)", skip past the "(*...)" group
    let after_star = &spelling[star_paren + 2 + close_paren + 1..];
    let params_start = after_star.find('(').ok_or_else(|| {
        LoweringError::UnsupportedType(format!(
            "malformed function pointer type (missing param list): {}",
            spelling
        ))
    })?;
    let params_end = after_star.rfind(')').ok_or_else(|| {
        LoweringError::UnsupportedType(format!(
            "malformed function pointer type (missing closing paren): {}",
            spelling
        ))
    })?;

    let params_str = &after_star[params_start + 1..params_end];
    let params = if params_str.trim().is_empty() || params_str.trim() == "void" {
        vec![]
    } else {
        let mut result = Vec::new();
        for s in params_str.split(',') {
            let ty = clang_type_to_c32_ctx(s.trim(), typedef_map).map_err(|e| {
                LoweringError::UnsupportedType(format!(
                    "unsupported parameter type '{}' in function pointer '{}': {}",
                    s.trim(),
                    spelling,
                    e
                ))
            })?;
            result.push(ty);
        }
        result
    };

    Ok(Some(Type::FnPtr {
        params,
        ret: Box::new(ret_ty),
    }))
}

/// parse array-of-function-pointer types such as:
///   "int (*const[5])(struct lua_State *)"
///   "void (*[3])(int, int)"
/// these appear in Clang canonical spellings for declarations like `static const lua_CFunction searchers[] = {...};`
pub(crate) fn parse_array_of_function_pointer_type_ctx(
    spelling: &str,
    typedef_map: &HashMap<String, Type>,
) -> LoweringResult<Option<Type>> {
    let star_paren = match spelling.find("(*") {
        Some(pos) => pos,
        None => return Ok(None),
    };

    let after_star = &spelling[star_paren + 2..];
    let close_paren = match after_star.find(')') {
        Some(pos) => pos,
        None => return Ok(None),
    };

    let inner = strip_inner_qualifiers(after_star[..close_paren].trim());
    if inner.is_empty() || !inner.starts_with('[') {
        return Ok(None);
    }

    let ret_str = spelling[..star_paren].trim();
    let ret_ty = if ret_str.is_empty() {
        Type::Void
    } else {
        clang_type_to_c32_ctx(ret_str, typedef_map)?
    };

    let after_group = &after_star[close_paren + 1..];
    let params_start = after_group.find('(').ok_or_else(|| {
        LoweringError::UnsupportedType(format!(
            "malformed array-of-function-pointer type (missing param list): {}",
            spelling
        ))
    })?;
    let params_end = after_group.rfind(')').ok_or_else(|| {
        LoweringError::UnsupportedType(format!(
            "malformed array-of-function-pointer type (missing closing paren): {}",
            spelling
        ))
    })?;
    let params_str = &after_group[params_start + 1..params_end];
    let params = if params_str.trim().is_empty() || params_str.trim() == "void" {
        vec![]
    } else {
        let mut result = Vec::new();
        for s in params_str.split(',') {
            let ty = clang_type_to_c32_ctx(s.trim(), typedef_map).map_err(|e| {
                LoweringError::UnsupportedType(format!(
                    "unsupported parameter type '{}' in array-of-function-pointer '{}': {}",
                    s.trim(),
                    spelling,
                    e
                ))
            })?;
            result.push(ty);
        }
        result
    };

    let mut ty = Type::FnPtr {
        params,
        ret: Box::new(ret_ty),
    };

    for dim in parse_array_dims(&inner, spelling)?.into_iter().rev() {
        ty = match dim {
            Some(size) => Type::Array(Box::new(ty), size),
            None => Type::Ptr(Box::new(ty)),
        };
    }

    Ok(Some(ty))
}

fn parse_array_dims(inner: &str, whole_spelling: &str) -> LoweringResult<Vec<Option<u64>>> {
    let mut dims = Vec::new();
    let mut rest = inner.trim();
    while !rest.is_empty() {
        if !rest.starts_with('[') {
            return Err(LoweringError::UnsupportedType(format!(
                "malformed array declarator in type: {}",
                whole_spelling
            )));
        }
        let bracket_end = rest.find(']').ok_or_else(|| {
            LoweringError::UnsupportedType(format!(
                "malformed array declarator in type: {}",
                whole_spelling
            ))
        })?;
        let size_str = rest[1..bracket_end].trim();
        if size_str.is_empty() {
            dims.push(None);
        } else {
            let size = size_str.parse::<u64>().map_err(|_| {
                LoweringError::UnsupportedType(format!(
                    "variable length array (VLA) not supported: {}",
                    whole_spelling
                ))
            })?;
            dims.push(Some(size));
        }
        rest = rest[bracket_end + 1..].trim();
    }
    Ok(dims)
}

fn strip_inner_qualifiers(s: &str) -> String {
    let mut result = s.trim().to_string();
    let mut changed = true;
    while changed {
        changed = false;
        for qual in &["const", "volatile", "restrict", "_Atomic"] {
            if let Some(rest) = result.strip_prefix(qual) {
                result = rest.trim_start().to_string();
                changed = true;
            }
        }
    }
    result
}
