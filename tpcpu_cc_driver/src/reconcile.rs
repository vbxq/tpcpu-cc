use std::collections::HashMap;
use std::fmt;

use c32_ir::Program;

#[derive(Debug, Clone)]
pub struct ReconcileError {
    pub message: String,
}

impl fmt::Display for ReconcileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.message)
    }
}

pub fn reconcile(programs: &[(String, &Program)]) -> Result<(), Vec<ReconcileError>> {
    let mut errors = Vec::new();

    let mut struct_map: HashMap<&str, (&str, &c32_ir::StructDef)> = HashMap::new();
    let mut func_map: HashMap<&str, &str> = HashMap::new();
    let mut global_map: HashMap<&str, &str> = HashMap::new();

    for (file, program) in programs {
        for sd in &program.structs {
            match struct_map.get(sd.name.as_str()) {
                Some((first_file, first_def)) => {
                    if !structs_equal(first_def, sd) {
                        errors.push(ReconcileError {
                            message: format!(
                                "conflicting struct '{}': defined differently in '{}' and '{}'",
                                sd.name, first_file, file
                            ),
                        });
                    }
                }
                None => {
                    struct_map.insert(&sd.name, (file.as_str(), sd));
                }
            }
        }

        for func in &program.functions {
            match func_map.get(func.name.as_str()) {
                Some(first_file) => {
                    errors.push(ReconcileError {
                        message: format!(
                            "duplicate function definition '{}': defined in '{}' and '{}'",
                            func.name, first_file, file
                        ),
                    });
                }
                None => {
                    func_map.insert(&func.name, file.as_str());
                }
            }
        }

        for g in &program.globals {
            if g.name.starts_with("__c32__str_") || g.name.starts_with("__static_") {
                continue;
            }
            match global_map.get(g.name.as_str()) {
                Some(first_file) => {
                    errors.push(ReconcileError {
                        message: format!(
                            "duplicate global definition '{}': defined in '{}' and '{}'",
                            g.name, first_file, file
                        ),
                    });
                }
                None => {
                    global_map.insert(&g.name, file.as_str());
                }
            }
        }
    }

    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}

fn structs_equal(a: &c32_ir::StructDef, b: &c32_ir::StructDef) -> bool {
    if a.size != b.size
        || a.align != b.align
        || a.is_union != b.is_union
        || a.fields.len() != b.fields.len()
    {
        return false;
    }
    for (fa, fb) in a.fields.iter().zip(b.fields.iter()) {
        let names_match = fa.name == fb.name
            || (fa.name.contains("__anon_") && fb.name.contains("__anon_"));
        let types_match = fa.ty == fb.ty || types_structurally_equal(&fa.ty, &fb.ty);
        if !names_match || !types_match || fa.offset != fb.offset {
            return false;
        }
    }
    true
}

fn types_structurally_equal(a: &c32_ir::Type, b: &c32_ir::Type) -> bool {
    use c32_ir::Type;
    match (a, b) {
        (Type::Struct(na), Type::Struct(nb)) => {
            na == nb || (na.contains("__anon_") && nb.contains("__anon_"))
        }
        (Type::Ptr(a), Type::Ptr(b)) => types_structurally_equal(a, b),
        (Type::Array(a, an), Type::Array(b, bn)) => an == bn && types_structurally_equal(a, b),
        _ => a == b,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use c32_ir::{
        r#struct::{StructDef, StructField},
        Function, Global, GlobalInit, Program,
    };
    use c32_ir::{FuncId, GlobalId, Type};

    fn empty_program() -> Program {
        Program::new()
    }

    fn program_with_structs(structs: Vec<StructDef>) -> Program {
        let mut p = Program::new();
        p.structs = structs;
        p
    }

    fn program_with_function(name: &str) -> Program {
        let mut p = Program::new();
        p.functions
            .push(Function::new(FuncId(0), name.to_string(), Type::Void));
        p
    }

    fn program_with_global(name: &str) -> Program {
        let mut p = Program::new();
        p.globals.push(Global {
            id: GlobalId(0),
            name: name.to_string(),
            ty: Type::I32,
            init: GlobalInit::Zero,
            is_const: false,
        });
        p
    }

    fn make_struct(name: &str, fields: Vec<(&str, Type, u32)>, size: u32) -> StructDef {
        let fs = fields
            .into_iter()
            .map(|(n, ty, offset): (&str, Type, u32)| StructField {
                name: n.to_string(),
                ty,
                offset,
            })
            .collect();
        StructDef {
            name: name.to_string(),
            fields: fs,
            size,
            align: 4,
            is_union: false,
        }
    }

    #[test]
    fn identical_structs_across_files_ok() {
        let s1 = make_struct("Point", vec![("x", Type::I32, 0), ("y", Type::I32, 4)], 8);
        let s2 = make_struct("Point", vec![("x", Type::I32, 0), ("y", Type::I32, 4)], 8);
        let p1 = program_with_structs(vec![s1]);
        let p2 = program_with_structs(vec![s2]);
        let programs = vec![("a.c".to_string(), &p1), ("b.c".to_string(), &p2)];
        assert!(reconcile(&programs).is_ok());
    }

    #[test]
    fn conflicting_struct_layout_errors() {
        let s1 = make_struct("Point", vec![("x", Type::I32, 0), ("y", Type::I32, 4)], 8);
        let s2 = make_struct("Point", vec![("a", Type::I32, 0), ("b", Type::I32, 4)], 8);
        let p1 = program_with_structs(vec![s1]);
        let p2 = program_with_structs(vec![s2]);
        let programs = vec![("a.c".to_string(), &p1), ("b.c".to_string(), &p2)];
        let errs = reconcile(&programs).unwrap_err();
        assert_eq!(errs.len(), 1);
        let msg = &errs[0].message;
        assert!(msg.contains("Point"), "should mention struct name: {msg}");
        assert!(msg.contains("a.c"), "should mention first file: {msg}");
        assert!(msg.contains("b.c"), "should mention second file: {msg}");
    }

    #[test]
    fn conflicting_struct_size_errors() {
        let s1 = make_struct("Vec", vec![("x", Type::I32, 0), ("y", Type::I32, 4)], 8);
        let s2 = make_struct(
            "Vec",
            vec![
                ("x", Type::I32, 0),
                ("y", Type::I32, 4),
                ("z", Type::I32, 8),
            ],
            12,
        );
        let p1 = program_with_structs(vec![s1]);
        let p2 = program_with_structs(vec![s2]);
        let programs = vec![("v1.c".to_string(), &p1), ("v2.c".to_string(), &p2)];
        let errs = reconcile(&programs).unwrap_err();
        assert_eq!(errs.len(), 1);
        assert!(errs[0].message.contains("Vec"));
    }

    #[test]
    fn duplicate_function_definition_errors() {
        let p1 = program_with_function("helper");
        let p2 = program_with_function("helper");
        let programs = vec![("f1.c".to_string(), &p1), ("f2.c".to_string(), &p2)];
        let errs = reconcile(&programs).unwrap_err();
        assert_eq!(errs.len(), 1);
        let msg = &errs[0].message;
        assert!(
            msg.contains("helper"),
            "should mention function name: {msg}"
        );
        assert!(msg.contains("f1.c"), "should mention first file: {msg}");
        assert!(msg.contains("f2.c"), "should mention second file: {msg}");
    }

    #[test]
    fn functions_with_different_names_ok() {
        let p1 = program_with_function("foo");
        let p2 = program_with_function("bar");
        let programs = vec![("a.c".to_string(), &p1), ("b.c".to_string(), &p2)];
        assert!(reconcile(&programs).is_ok());
    }

    #[test]
    fn duplicate_global_definition_errors() {
        let p1 = program_with_global("counter");
        let p2 = program_with_global("counter");
        let programs = vec![("g1.c".to_string(), &p1), ("g2.c".to_string(), &p2)];
        let errs = reconcile(&programs).unwrap_err();
        assert_eq!(errs.len(), 1);
        let msg = &errs[0].message;
        assert!(msg.contains("counter"), "should mention global name: {msg}");
        assert!(msg.contains("g1.c"), "should mention first file: {msg}");
        assert!(msg.contains("g2.c"), "should mention second file: {msg}");
    }

    #[test]
    fn duplicate_main_errors() {
        let p1 = program_with_function("main");
        let p2 = program_with_function("main");
        let programs = vec![("a.c".to_string(), &p1), ("b.c".to_string(), &p2)];
        let errs = reconcile(&programs).unwrap_err();
        assert_eq!(errs.len(), 1);
        assert!(errs[0].message.contains("main"));
    }

    #[test]
    fn empty_programs_ok() {
        let p1 = empty_program();
        let p2 = empty_program();
        let programs = vec![("a.c".to_string(), &p1), ("b.c".to_string(), &p2)];
        assert!(reconcile(&programs).is_ok());
    }

    #[test]
    fn single_program_always_ok() {
        let mut p = program_with_function("main");
        p.globals.push(Global {
            id: GlobalId(0),
            name: "x".to_string(),
            ty: Type::I32,
            init: GlobalInit::Zero,
            is_const: false,
        });
        let programs = vec![("only.c".to_string(), &p)];
        assert!(reconcile(&programs).is_ok());
    }
}
