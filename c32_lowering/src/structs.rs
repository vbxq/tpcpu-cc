//! struct, union, and enum declaration lowering

use crate::context::LoweringContext;
use crate::errors::{LoweringError, LoweringResult};
use crate::kinds;
use c32_ir_base::Type;
use std::collections::HashSet;

/// lower an enum declaration: collect all constant names and their values.
/// Handles both implicit auto-increment (`RED, GREEN, BLUE` -> 0, 1, 2) and explicit values (`A = 1, B = 4, C` -> 1, 4, 5)
/// all enum constants are stored as i64 values in the LoweringContext.
pub(crate) fn lower_enum_decl(
    cursor: &c32_frontend_clang::clang::ClangCursor,
    ctx: &mut LoweringContext,
) -> LoweringResult<()> {
    let mut children = cursor.children();
    let all_children = children.collect_direct();

    for child in all_children.iter() {
        if !matches!(
            kinds::CursorKind::from(child.kind()),
            kinds::CursorKind::EnumConstantDecl
        ) {
            continue;
        }

        let name = child.spelling();
        if name.is_empty() {
            continue;
        }

        // clang provides the computed value for every enum constant via clang_getEnumConstantDeclValue
        // this handles both implicit auto-increment and explicit initializer expressions.
        let value = child.enum_constant_value().unwrap_or(0);
        ctx.register_enum_constant(name, value);
    }

    Ok(())
}

/// Lower a struct or union definition from a Clang cursor.
/// `known_structs` contains previously-lowered struct definitions, used to resolve the size of nested struct fields
/// (Type::Struct returns 0 from Type::size(), so we must look up the actual size from the definition)
/// When `is_union` is true, all fields get offset 0 and size = max(field_sizes).
pub(crate) fn lower_struct_decl(
    name: &str,
    cursor: &c32_frontend_clang::clang::ClangCursor,
    known_structs: &[c32_ir::r#struct::StructDef],
    is_union: bool,
    typedef_map: &std::collections::HashMap<String, Type>,
    // returns (def, anon_defs, anon_type_map) where anon_type_map maps
    // Clang anonymous type spellings to our synthetic names.
) -> LoweringResult<(
    c32_ir::r#struct::StructDef,
    Vec<c32_ir::r#struct::StructDef>,
    Vec<(String, String)>,
)> {
    let mut children = cursor.children();
    let all_children = children.collect_direct();

    let mut fields = Vec::new();
    let mut current_offset = 0u32;
    let mut max_field_size = 0u32;
    let mut struct_align = 1u32;
    let mut anon_counter = 0u32;
    // anonymous record definitions generated while lowering this struct
    let mut anon_defs: Vec<c32_ir::r#struct::StructDef> = Vec::new();
    // Map from Clang anonymous type spelling fragment to our synthetic name
    let mut anon_type_map: Vec<(String, String)> = Vec::new();
    // named fields with inline record definitions (e.g. `union { ... } u;`) appear in libclang both as a FieldDecl and as a direct child record.
    // only synthesize implicit fields for direct child records when there is no corresponding named field
    let mut named_inline_record_types: HashSet<String> = HashSet::new();
    for child in all_children.iter() {
        if !matches!(kinds::CursorKind::from(child.kind()), kinds::CursorKind::FieldDecl) {
            continue;
        }
        if child.spelling().is_empty() {
            continue;
        }
        for fc in child.children().collect_direct() {
            let fck = kinds::CursorKind::from(fc.kind());
            if matches!(fck, kinds::CursorKind::StructDecl | kinds::CursorKind::UnionDecl) {
                if let Some(ts) = fc.type_spelling() {
                    named_inline_record_types.insert(ts);
                }
                if let Some(ts) = child.type_spelling() {
                    named_inline_record_types.insert(ts);
                }
            }
        }
    }

    // signle pass: handle both FieldDecl and anonymous record children
    // libclang does not expose implicit FieldDecls for anonymous records, so when we see a UnionDecl/StructDecl child
    // with anonymous name, we synthesize the field directly
    for child in all_children.iter() {
        let ckind = kinds::CursorKind::from(child.kind());
        // anonymous record definition embedded in the parent
        if matches!(
            ckind,
            kinds::CursorKind::UnionDecl | kinds::CursorKind::StructDecl
        ) {
            let child_name = child.spelling();
            let child_type_spelling = child.type_spelling();
            if child_name.is_empty()
                || child_name.contains("(anonymous")
                || child_name.contains("(unnamed")
            {
                if child_type_spelling
                    .as_ref()
                    .map_or(false, |ts| named_inline_record_types.contains(ts))
                {
                    continue;
                }
                let child_is_union = matches!(ckind, kinds::CursorKind::UnionDecl);
                let synthetic_name = format!("{}__anon_{}", name, anon_counter);
                anon_counter += 1;

                // build combined known list
                let mut combined = known_structs.to_vec();
                combined.extend(anon_defs.iter().cloned());

                let (anon_def, nested_anon, nested_type_map) =
                    lower_struct_decl(&synthetic_name, child, &combined, child_is_union, typedef_map)?;
                let anon_size = anon_def.size;
                anon_defs.extend(nested_anon);
                anon_defs.push(anon_def);
                anon_type_map.extend(nested_type_map);

                // register type mapping from Clang's spelling
                if let Some(ts) = child_type_spelling {
                    anon_type_map.push((ts, synthetic_name.clone()));
                }

                // synthesize the implicit field for the anonymous record
                let ty = Type::Struct(synthetic_name.clone());
                let field_align = anon_defs
                    .iter()
                    .find(|d| d.name == synthetic_name)
                    .map(|d| d.align)
                    .unwrap_or(1);
                struct_align = struct_align.max(field_align);
                let offset = if is_union {
                    0
                } else {
                    current_offset = align_up(current_offset, field_align);
                    current_offset
                };
                let field = c32_ir::r#struct::StructField {
                    name: synthetic_name,
                    ty,
                    offset,
                };
                fields.push(field);
                if is_union {
                    if anon_size > max_field_size {
                        max_field_size = anon_size;
                    }
                } else {
                    current_offset += anon_size;
                }
                continue;
            }
        }

        if !matches!(ckind, kinds::CursorKind::FieldDecl) {
            continue;
        }

        {
            // regular field declaration
            let field_name = child.spelling();
            let type_spelling = child.type_spelling().ok_or_else(|| {
                LoweringError::UnsupportedType(format!(
                    "{} '{}' field '{}' has no type spelling from Clang",
                    if is_union { "union" } else { "struct" },
                    name,
                    child.spelling()
                ))
            })?;

            // check if this FieldDecl has an inline anonymous struct/union definition as a child
            // if so, lower it first and use the synthetic name
            let field_children = child.children().collect_direct();
            let mut inline_anon_name: Option<String> = None;
            for fc in &field_children {
                let fck = kinds::CursorKind::from(fc.kind());
                if matches!(
                    fck,
                    kinds::CursorKind::StructDecl | kinds::CursorKind::UnionDecl
                ) {
                    let fc_name = fc.spelling();
                    let is_anon = fc_name.is_empty()
                        || fc_name.contains("(anonymous")
                        || fc_name.contains("(unnamed");
                    // handle both anonymous and named inline struct/union definitions.
                    // named inline structs (e.g. "struct NodeKey { ... } u;" inside a union) need to be lowered before they can be used as field types.
                    {
                        let fc_is_union = matches!(fck, kinds::CursorKind::UnionDecl);
                        let use_name = if is_anon {
                            format!("{}__anon_{}", name, anon_counter)
                        } else {
                            fc_name.clone()
                        };
                        if is_anon {
                            anon_counter += 1;
                        }

                        let mut combined = known_structs.to_vec();
                        combined.extend(anon_defs.iter().cloned());

                        // only lower if not already known
                        let already_known = combined.iter().any(|d| d.name == use_name);
                        if !already_known {
                            let (ad, nested_anon, nested_tm) =
                                lower_struct_decl(&use_name, fc, &combined, fc_is_union, typedef_map)?;
                            anon_defs.extend(nested_anon);
                            anon_defs.push(ad);
                            anon_type_map.extend(nested_tm);
                        }

                        if let Some(ts) = fc.type_spelling() {
                            anon_type_map.push((ts, use_name.clone()));
                        }
                        if is_anon {
                            inline_anon_name = Some(use_name);
                        }
                        break;
                    }
                }
            }

            let ty = if let Some(ref synth) = inline_anon_name {
                Type::Struct(synth.clone())
            } else {
                let ty = crate::types::clang_type_to_c32_ctx(&type_spelling, typedef_map).map_err(|e| {
                    LoweringError::UnsupportedType(format!(
                        "{} '{}' field '{}' has unsupported type: {}",
                        if is_union { "union" } else { "struct" },
                        name,
                        field_name,
                        e
                    ))
                })?;

                // remap anonymous struct names through the type map
                match ty {
                    Type::Struct(ref sname) => {
                        let mut remapped = None;
                        for (clang_frag, synth) in &anon_type_map {
                            if sname.contains(clang_frag.as_str())
                                || clang_frag.contains(sname.as_str())
                            {
                                remapped = Some(Type::Struct(synth.clone()));
                                break;
                            }
                        }
                        remapped.unwrap_or(ty)
                    }
                    _ => ty,
                }
            };

            // support integer types, pointers, function pointers, arrays, and nested structs in fields
            match &ty {
                Type::I32
                | Type::U32
                | Type::I16
                | Type::U16
                | Type::I8
                | Type::U8
                | Type::F32
                | Type::Ptr(_)
                | Type::FnPtr { .. }
                | Type::Array(_, _)
                | Type::Struct(_) => {}
                _ => {
                    return Err(LoweringError::UnsupportedType(format!(
                        "{} '{}' field '{}' type {:?} not supported",
                        if is_union { "union" } else { "struct" },
                        name,
                        field_name,
                        ty
                    )));
                }
            }

            // resolve field size (include anonymous defs in known set)
            let mut all_known = known_structs.to_vec();
            all_known.extend(anon_defs.iter().cloned());
            let field_size = resolve_field_size(&ty, &all_known).map_err(|e| {
                LoweringError::UnsupportedType(format!(
                    "{} '{}' field '{}': {}",
                    if is_union { "union" } else { "struct" },
                    name,
                    field_name,
                    e
                ))
            })?;
            let field_align = resolve_field_align(&ty, &all_known).map_err(|e| {
                LoweringError::UnsupportedType(format!(
                    "{} '{}' field '{}': {}",
                    if is_union { "union" } else { "struct" },
                    name,
                    field_name,
                    e
                ))
            })?;
            struct_align = struct_align.max(field_align);
            let field_offset = if is_union {
                0
            } else {
                current_offset = align_up(current_offset, field_align);
                current_offset
            };

            let field = c32_ir::r#struct::StructField {
                name: field_name,
                ty,
                offset: field_offset,
            };
            fields.push(field);

            if is_union {
                if field_size > max_field_size {
                    max_field_size = field_size;
                }
            } else {
                current_offset += field_size;
            }
        }
    }

    let def = c32_ir::r#struct::StructDef {
        name: name.to_string(),
        fields,
        size: if is_union {
            align_up(max_field_size, struct_align)
        } else {
            align_up(current_offset, struct_align)
        },
        align: struct_align,
        is_union,
    };
    Ok((def, anon_defs, anon_type_map))
}

fn align_up(offset: u32, align: u32) -> u32 {
    debug_assert!(align > 0);
    let rem = offset % align;
    if rem == 0 {
        offset
    } else {
        offset + (align - rem)
    }
}

/// Resolve the size of a field type, looking up struct definitions for nested struct types and arrays of structs (where Type::size() returns 0).
fn resolve_field_size(
    ty: &Type,
    known_structs: &[c32_ir::r#struct::StructDef],
) -> Result<u32, String> {
    match ty {
        Type::Struct(sname) => known_structs
            .iter()
            .find(|d| d.name == *sname)
            .map(|d| d.size)
            .ok_or_else(|| format!("nested struct '{}' must be defined before use", sname)),
        Type::Array(inner, count) => {
            let elem_size = resolve_field_size(inner, known_structs)?;
            Ok(elem_size * (*count as u32))
        }
        _ => Ok(ty.size()),
    }
}

fn resolve_field_align(
    ty: &Type,
    known_structs: &[c32_ir::r#struct::StructDef],
) -> Result<u32, String> {
    match ty {
        Type::Struct(sname) => known_structs
            .iter()
            .find(|d| d.name == *sname)
            .map(|d| d.align)
            .ok_or_else(|| format!("nested struct '{}' must be defined before use", sname)),
        Type::Array(inner, _) => resolve_field_align(inner, known_structs),
        _ => Ok(ty.align()),
    }
}
