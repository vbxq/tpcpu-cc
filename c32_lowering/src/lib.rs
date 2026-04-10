//! C32 Lowering, Clang AST to C32 IR
//! This crate implements the lowering from Clang AST to C32 IR.
//!
//! ## Supported subset
//!
//! - Integer types: `int` as primary type for locals, globals, params, return
//! - Pointers: `&x`, `*p`, pointer parameters, pointer locals
//! - Arrays: fixed-size 1D (`int a[N]`), indexing, decay to pointer
//! - Structs: named, integer fields, field access (`s.field`)
//! - Globals: `int g;`, `int g = 3;`, `extern int g;`
//! - Control flow: `if`/`else`, `while`, `for`, `break`, `continue`
//! - Logical: `&&`, `||` (short-circuit), `!`
//! - Operators: arithmetic, comparison, bitwise, shifts, unary
//! - `sizeof` on supported types
//! - Function calls: direct, extern, max 8 args
//! - Casts: implicit (inserted by Clang)
pub mod const_eval;
pub mod context;
pub mod errors;
pub mod expr;
pub mod function;
mod function_body;
pub mod globals;
pub mod kinds;
pub mod size;
pub mod stmt;
mod structs;
pub mod types;
pub mod types_fn;

use c32_ir_base::Type;
use structs::{lower_enum_decl, lower_struct_decl};
pub use context::{FunctionContext, LoweringContext, TUContext};
pub use errors::{LoweringError, LoweringResult};
pub use function::lower_function_from_cursor;
pub use stmt::lower_stmt;

/// main entry point: lower a parsed translation unit to C32 IR
pub fn lower_translation_unit(
    parsed: &c32_frontend_clang::ParsedTranslationUnit,
) -> LoweringResult<c32_ir::Program> {
    let mut ctx = LoweringContext::new();
    let mut program = c32_ir::Program::new();

    let root_cursor = parsed.root_cursor();
    let mut children = root_cursor.children();
    let all_children = children.collect_direct();

    // first pass: collect struct definitions and enum constants.
    // struct definitions are processed in order so that nested structs can reference previously-defined structs for size resolution.
    let mut collected_structs: Vec<c32_ir::r#struct::StructDef> = Vec::new();
    for child in all_children.iter() {
        let kind = kinds::CursorKind::from(child.kind());
        if matches!(
            kind,
            kinds::CursorKind::StructDecl | kinds::CursorKind::UnionDecl
        ) {
            let is_union = matches!(kind, kinds::CursorKind::UnionDecl);
            let name = child.spelling();
            if name.is_empty() {
                continue;
            }
            // skip forward declarations (e.g., `typedef struct foo foo;`), only process definitions that have fields.
            if !child.is_definition() {
                continue;
            }
            let (def, anon_defs, type_map) =
                lower_struct_decl(&name, child, &collected_structs, is_union, &ctx.typedef_map)?;
            // register anonymous nested definitions first (they must be known before the parent struct that references them)
            for ad in anon_defs {
                collected_structs.push(ad.clone());
                ctx.register_struct(ad.clone());
                program.add_struct(ad);
            }
            // register anonymous type mappings
            for (clang_spelling, synth_name) in type_map {
                ctx.anon_type_map.insert(clang_spelling, synth_name);
            }
            collected_structs.push(def.clone());
            ctx.register_struct(def.clone());
            program.add_struct(def);
        } else if matches!(kind, kinds::CursorKind::EnumDecl) {
            // Enum definition, collect constant values
            lower_enum_decl(child, &mut ctx)?;
        } else if matches!(kind, kinds::CursorKind::TypedefDecl) {
            // Typedef declaration, check if it's a typedef for an anonymous record or enum whose canonical type spelling
            // is the bare typedef name (no struct/union/enum prefix)
            let td_name = child.spelling();
            if td_name.is_empty() {
                continue;
            }
            // check children for an inline struct/union/enum definition
            let mut td_children = child.children();
            let td_child_list = td_children.collect_direct();
            let mut found_inline_record = false;
            for tc in td_child_list.iter() {
                let tck = kinds::CursorKind::from(tc.kind());
                if matches!(
                    tck,
                    kinds::CursorKind::StructDecl | kinds::CursorKind::UnionDecl
                ) {
                    // this typedef has an inline record definition.
                    // the record was already lowered above (Clang emits the RecordDecl as a separate top-level child)
                    // register the typedef name -> Type::Struct mapping
                    ctx.typedef_map
                        .insert(td_name.clone(), Type::Struct(td_name.clone()));
                    found_inline_record = true;
                } else if matches!(tck, kinds::CursorKind::EnumDecl) {
                    // Typedef for an anonymous enum.
                    ctx.typedef_map.insert(td_name.clone(), Type::I32);
                    found_inline_record = true;
                }
            }
            // fallback: resolve the typedef's underlying type from the canonical type spelling.
            // this handles function pointer typedefs (for eg `typedef void *(*lua_Alloc)(...)`) and other non-record typedefs
            if !found_inline_record {
                if let Some(canonical) = child.type_spelling() {
                    // avoid self-referential mapping (canonical == td_name)
                    if canonical != td_name {
                        if let Ok(resolved) = types::clang_type_to_c32_ctx(&canonical, &ctx.typedef_map) {
                            ctx.typedef_map.insert(td_name.clone(), resolved);
                        }
                    }
                }
            }
        }
    }

    // second pass: register function declarations (externs) and signatures.
    // this must happen before global lowering so that global initializers can reference function addresses (eg global fnptr init).
    let mut func_decl_cursors = Vec::new();
    for child in all_children.iter() {
        if matches!(
            kinds::CursorKind::from(child.kind()),
            kinds::CursorKind::FunctionDecl
        ) {
            let name = child.spelling();
            if name.is_empty() {
                continue;
            }

            // prefer Clang's definition flag over ad-hoc body scanning.
            // some real definitions expose a body through the cursor API without the simple direct-child pattern this code used to rely on.
            if child.is_definition() {
                func_decl_cursors.push((name, child.clone()));
            } else {
                // just a declaration (extern), register it in context
                let type_spelling = child.type_spelling().ok_or_else(|| {
                    LoweringError::UnsupportedType(format!(
                        "extern function '{}' has no type spelling from Clang",
                        name
                    ))
                })?;
                let ret_ty = crate::types::get_return_type_ctx(&type_spelling, &ctx.typedef_map).map_err(|e| {
                    LoweringError::UnsupportedType(format!(
                        "extern function '{}' return type: {}",
                        name, e
                    ))
                })?;
                // promote narrow return types to I32 (C integer promotion)
                let ret_ty = match ret_ty {
                    Type::I8 | Type::I16 | Type::U8 | Type::U16 => Type::I32,
                    other => other,
                };
                let is_variadic = child.is_function_variadic();
                let params = child.function_params();
                let param_types: Vec<Type> = params
                    .iter()
                    .map(|(ty_spelling, _)| {
                        let ty = crate::types::clang_type_to_c32_ctx(ty_spelling, &ctx.typedef_map).map_err(|e| {
                            LoweringError::UnsupportedType(format!(
                                "extern function '{}' parameter type '{}': {}",
                                name, ty_spelling, e
                            ))
                        })?;
                        // C integer promotion: narrow types promoted to int on ABI boundary
                        Ok(match ty {
                            Type::I8 | Type::I16 | Type::U8 | Type::U16 => Type::I32,
                            Type::Array(inner, _) => Type::Ptr(inner),
                            other => other,
                        })
                    })
                    .collect::<LoweringResult<Vec<_>>>()?;

                if is_variadic {
                    ctx.register_variadic(&name);
                }
                ctx.register_extern(name, ret_ty, param_types);
            }
        }
    }

    // build the shared TU context once, all function bodies borrow from this.
    // we need to pre-register all function signatures first so that cross-function
    // calls can resolve return types during lowering., first pass over definitions to register their signatures
    for (name, cursor) in &func_decl_cursors {
        let type_spelling = cursor.type_spelling().ok_or_else(|| {
            LoweringError::UnsupportedType(format!(
                "function '{}' has no type spelling from Clang",
                name
            ))
        })?;
        let ret_ty = types::get_return_type_ctx(&type_spelling, &ctx.typedef_map).map_err(|e| {
            LoweringError::UnsupportedType(format!("function '{}' return type: {}", name, e))
        })?;
        // promote narrow return types to I32 (C integer promotion)
        let ret_ty = match ret_ty {
            Type::I8 | Type::I16 | Type::U8 | Type::U16 => Type::I32,
            other => other,
        };
        let params = cursor.function_params();
        let param_types: Vec<Type> = params
            .iter()
            .map(|(ty_spelling, _)| {
                let ty = types::clang_type_to_c32_ctx(ty_spelling, &ctx.typedef_map)?;
                Ok(match ty {
                    Type::I8 | Type::I16 | Type::U8 | Type::U16 => Type::I32,
                    Type::Array(inner, _) => Type::Ptr(inner),
                    other => other,
                })
            })
            .collect::<LoweringResult<Vec<_>>>()?;
        if cursor.is_function_variadic() {
            ctx.register_variadic(name);
        }
        ctx.register_func_return_type(name, ret_ty);
        ctx.register_func_param_types(name, param_types);
    }

    // third pass: collect globals and extern globals.
    // this happens AFTER function signature registration so global initializers can reference function addresses for function pointer fields.
    for child in all_children.iter() {
        if matches!(
            kinds::CursorKind::from(child.kind()),
            kinds::CursorKind::VarDecl
        ) {
            if let Some(global) = globals::lower_top_level_global(child, &mut ctx)? {
                program.add_global(global);
            }
        }
    }

    // flush string literals generated during global initializer lowering.
    for (label, bytes) in std::mem::take(&mut ctx.pending_global_strings) {
        let gid = c32_ir_base::GlobalId(program.globals.len() as u32);
        let len = bytes.len() as u64;
        program.add_global(c32_ir::Global {
            id: gid,
            name: label,
            ty: Type::Array(Box::new(Type::U8), len),
            init: c32_ir::GlobalInit::Const(c32_ir::Const::Bytes(bytes)),
            is_const: true,
        });
    }

    // build TU context with all known types, globals, and signatures.
    let tu = ctx.build_tu_context();

    // fourth pass: lower function bodies using the shared TU context.
    for (name, cursor) in &func_decl_cursors {
        let (func, string_globals, static_globals) =
            lower_function_from_cursor(name, cursor, &mut ctx, &tu)?;
        program.add_function(func);

        // flush string literals encountered during function lowering as globals
        for (label, bytes) in string_globals {
            let gid = c32_ir_base::GlobalId(program.globals.len() as u32);
            let len = bytes.len() as u64;
            program.add_global(c32_ir::Global {
                id: gid,
                name: label,
                ty: Type::Array(Box::new(Type::U8), len),
                init: c32_ir::GlobalInit::Const(c32_ir::Const::Bytes(bytes)),
                is_const: true,
            });
        }

        // flush static local globals promoted during function lowering.
        for mut sg in static_globals {
            sg.id = c32_ir_base::GlobalId(program.globals.len() as u32);
            program.add_global(sg);
        }
    }

    Ok(program)
}
