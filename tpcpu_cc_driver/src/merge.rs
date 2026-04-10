
use std::collections::HashSet;

use c32_ir::{FuncId, GlobalId, Program};

pub fn merge_programs(programs: Vec<Program>) -> Program {
    let mut merged = Program::new();
    let mut seen_structs = HashSet::new();
    let mut func_offset: u32 = 0;
    let mut global_offset: u32 = 0;
    let mut seen_globals = HashSet::new();
    let mut renames: std::collections::HashMap<String, String> = std::collections::HashMap::new();
    let mut next_str_id: u32 = 0;

    for program in programs {
        renames.clear();
        let globals_start_idx = merged.globals.len();

        for sdef in program.structs {
            if seen_structs.insert(sdef.name.clone()) {
                merged.add_struct(sdef);
            }
        }
        for mut g in program.globals {
            g.id = GlobalId(global_offset);
            if seen_globals.contains(&g.name) {
                if g.name.starts_with("__c32__str_") {
                    let new_name = format!("__c32__str_{}", next_str_id);
                    next_str_id += 1;
                    renames.insert(g.name.clone(), new_name.clone());
                    g.name = new_name;
                } else {
                    continue;
                }
            } else {
                if g.name.starts_with("__c32__str_") {
                    if let Some(id_str) = g.name.strip_prefix("__c32__str_") {
                        if let Ok(id) = id_str.parse::<u32>() {
                            if id >= next_str_id {
                                next_str_id = id + 1;
                            }
                        }
                    }
                }
            }
            seen_globals.insert(g.name.clone());
            global_offset += 1;
            merged.globals.push(g);
        }
        if !renames.is_empty() {
            for g in merged.globals[globals_start_idx..].iter_mut() {
                patch_global_init(&mut g.init, &renames);
            }
        }
        for mut func in program.functions {
            func.id = FuncId(func_offset);
            func_offset += 1;
            if !renames.is_empty() {
                patch_global_refs(&mut func, &renames);
            }
            merged.functions.push(func);
        }
    }
    merged
}

fn patch_global_init(
    init: &mut c32_ir::GlobalInit,
    renames: &std::collections::HashMap<String, String>,
) {
    use c32_ir::value::Const;
    use c32_ir::GlobalInit;

    fn patch_const(c: &mut Const, renames: &std::collections::HashMap<String, String>) {
        if let Const::GlobalRef(name) = c {
            if let Some(new_name) = renames.get(name.as_str()) {
                *name = new_name.clone();
            }
        }
    }

    match init {
        GlobalInit::Zero => {}
        GlobalInit::Const(c) => patch_const(c, renames),
        GlobalInit::Array(elems) => {
            for c in elems.iter_mut() {
                patch_const(c, renames);
            }
        }
        GlobalInit::Struct(fields) => {
            for c in fields.iter_mut() {
                patch_const(c, renames);
            }
        }
        GlobalInit::StructArray(elems) => {
            for fields in elems.iter_mut() {
                for c in fields.iter_mut() {
                    patch_const(c, renames);
                }
            }
        }
    }
}

fn patch_global_refs(
    func: &mut c32_ir::Function,
    renames: &std::collections::HashMap<String, String>,
) {
    use c32_ir::value::{Const, Value};
    use c32_ir::Inst;

    fn patch_value(val: &mut Value, renames: &std::collections::HashMap<String, String>) {
        if let Value::Const(Const::GlobalRef(name)) = val {
            if let Some(new_name) = renames.get(name.as_str()) {
                *name = new_name.clone();
            }
        }
    }

    for block in &mut func.blocks {
        for inst in &mut block.insts {
            match inst {
                Inst::Const { value, .. } => patch_value(value, renames),
                Inst::Store { value, ptr, .. } => {
                    patch_value(value, renames);
                    patch_value(ptr, renames);
                }
                Inst::Load { ptr, .. } => patch_value(ptr, renames),
                Inst::BinOp { lhs, rhs, .. } => {
                    patch_value(lhs, renames);
                    patch_value(rhs, renames);
                }
                Inst::Call { args, .. } => {
                    for arg in args.iter_mut() {
                        patch_value(arg, renames);
                    }
                }
                Inst::CallVoid { args, .. } => {
                    for arg in args.iter_mut() {
                        patch_value(arg, renames);
                    }
                }
                Inst::CallIndirect { args, fn_ptr, .. } => {
                    patch_value(fn_ptr, renames);
                    for arg in args.iter_mut() {
                        patch_value(arg, renames);
                    }
                }
                Inst::Gep { base, index, .. } => {
                    patch_value(base, renames);
                    patch_value(index, renames);
                }
                Inst::FieldAddr { base, .. } => patch_value(base, renames),
                Inst::MemCopy { dst, src, .. } => {
                    patch_value(dst, renames);
                    patch_value(src, renames);
                }
                Inst::Cast { src, .. } => patch_value(src, renames),
                Inst::BitOp { lhs, rhs, .. } => {
                    patch_value(lhs, renames);
                    patch_value(rhs, renames);
                }
                Inst::Shift { value, amount, .. } => {
                    patch_value(value, renames);
                    patch_value(amount, renames);
                }
                Inst::Cmp { lhs, rhs, .. } => {
                    patch_value(lhs, renames);
                    patch_value(rhs, renames);
                }
                Inst::Neg { value, .. }
                | Inst::BitNot { value, .. }
                | Inst::LogNot { value, .. } => {
                    patch_value(value, renames);
                }
                Inst::Copy { src, .. } => patch_value(src, renames),
                Inst::GlobalAddr { name, .. } => {
                    if let Some(new_name) = renames.get(name.as_str()) {
                        *name = new_name.clone();
                    }
                }
                Inst::AddrOf { .. } | Inst::Alloca { .. } | Inst::InlineAsm { .. } | Inst::Nop => {}
                // Float binary ops
                Inst::F32Add { lhs, rhs, .. }
                | Inst::F32Sub { lhs, rhs, .. }
                | Inst::F32Mul { lhs, rhs, .. }
                | Inst::F32Div { lhs, rhs, .. }
                | Inst::F32Fmod { lhs, rhs, .. }
                | Inst::F32Eq { lhs, rhs, .. }
                | Inst::F32Ne { lhs, rhs, .. }
                | Inst::F32Lt { lhs, rhs, .. }
                | Inst::F32Le { lhs, rhs, .. }
                | Inst::F32Gt { lhs, rhs, .. }
                | Inst::F32Ge { lhs, rhs, .. } => {
                    patch_value(lhs, renames);
                    patch_value(rhs, renames);
                }
                Inst::F32Neg { src, .. }
                | Inst::F32Abs { src, .. }
                | Inst::I32ToF32 { src, .. }
                | Inst::F32ToI32 { src, .. }
                | Inst::F32Sqrt { src, .. }
                | Inst::F32Floor { src, .. }
                | Inst::F32Ceil { src, .. }
                | Inst::F32Round { src, .. } => {
                    patch_value(src, renames);
                }
            }
        }
        match &mut block.terminator {
            c32_ir::Terminator::Ret { value, .. } => patch_value(value, renames),
            c32_ir::Terminator::Branch { cond, .. } => patch_value(cond, renames),
            c32_ir::Terminator::Switch { discr, .. } => patch_value(discr, renames),
            c32_ir::Terminator::Jump { .. } | c32_ir::Terminator::RetVoid => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use c32_ir::r#struct::{StructDef, StructField};
    use c32_ir::{Function, Global, GlobalInit, Program, Type};

    fn program_with_function(name: &str, id: u32) -> Program {
        let mut p = Program::new();
        p.functions
            .push(Function::new(FuncId(id), name.to_string(), Type::Void));
        p
    }

    fn program_with_global(name: &str, id: u32) -> Program {
        let mut p = Program::new();
        p.globals.push(Global {
            id: GlobalId(id),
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
            .map(|(n, ty, offset)| StructField {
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
    fn merge_two_programs_combines_functions() {
        let p1 = program_with_function("foo", 0);
        let p2 = program_with_function("bar", 0);
        let merged = merge_programs(vec![p1, p2]);

        assert_eq!(merged.functions.len(), 2);
        assert_eq!(merged.functions[0].name, "foo");
        assert_eq!(merged.functions[0].id, FuncId(0));
        assert_eq!(merged.functions[1].name, "bar");
        assert_eq!(merged.functions[1].id, FuncId(1));
    }

    #[test]
    fn merge_two_programs_combines_globals() {
        let p1 = program_with_global("x", 0);
        let p2 = program_with_global("y", 0);
        let merged = merge_programs(vec![p1, p2]);

        assert_eq!(merged.globals.len(), 2);
        assert_eq!(merged.globals[0].name, "x");
        assert_eq!(merged.globals[0].id, GlobalId(0));
        assert_eq!(merged.globals[1].name, "y");
        assert_eq!(merged.globals[1].id, GlobalId(1));
    }

    #[test]
    fn merge_deduplicates_identical_structs() {
        let s1 = make_struct("Point", vec![("x", Type::I32, 0), ("y", Type::I32, 4)], 8);
        let s2 = make_struct("Point", vec![("x", Type::I32, 0), ("y", Type::I32, 4)], 8);
        let mut p1 = Program::new();
        p1.structs.push(s1);
        let mut p2 = Program::new();
        p2.structs.push(s2);

        let merged = merge_programs(vec![p1, p2]);
        assert_eq!(merged.structs.len(), 1);
        assert_eq!(merged.structs[0].name, "Point");
    }

    #[test]
    fn merge_combines_different_structs() {
        let s1 = make_struct("Point", vec![("x", Type::I32, 0), ("y", Type::I32, 4)], 8);
        let s2 = make_struct("Rect", vec![("w", Type::I32, 0), ("h", Type::I32, 4)], 8);
        let mut p1 = Program::new();
        p1.structs.push(s1);
        let mut p2 = Program::new();
        p2.structs.push(s2);

        let merged = merge_programs(vec![p1, p2]);
        assert_eq!(merged.structs.len(), 2);
        assert_eq!(merged.structs[0].name, "Point");
        assert_eq!(merged.structs[1].name, "Rect");
    }

    #[test]
    fn merge_empty_programs() {
        let merged = merge_programs(vec![Program::new(), Program::new()]);
        assert!(merged.functions.is_empty());
        assert!(merged.globals.is_empty());
        assert!(merged.structs.is_empty());
    }

    #[test]
    fn merge_single_program_unchanged() {
        let mut p = Program::new();
        p.functions
            .push(Function::new(FuncId(0), "main".to_string(), Type::Void));
        p.globals.push(Global {
            id: GlobalId(0),
            name: "counter".to_string(),
            ty: Type::I32,
            init: GlobalInit::Zero,
            is_const: false,
        });
        let s = make_struct("Node", vec![("val", Type::I32, 0)], 4);
        p.structs.push(s);

        let merged = merge_programs(vec![p]);

        assert_eq!(merged.functions.len(), 1);
        assert_eq!(merged.functions[0].name, "main");
        assert_eq!(merged.functions[0].id, FuncId(0));
        assert_eq!(merged.globals.len(), 1);
        assert_eq!(merged.globals[0].name, "counter");
        assert_eq!(merged.globals[0].id, GlobalId(0));
        assert_eq!(merged.structs.len(), 1);
        assert_eq!(merged.structs[0].name, "Node");
    }
}
