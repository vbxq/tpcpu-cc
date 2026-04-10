use c32_ir::{Inst, Program};
use c32_libc_tpcpu::Target;
use std::collections::BTreeSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuntimeMode {
    None,
    Minimal,
}

#[derive(Debug, Clone)]
pub struct RuntimeBundle {
    pub mode: RuntimeMode,
    pub target: Target,
    pub symbols: Vec<&'static str>,
    pub asm: String,
    pub needs_heap_init: bool,
}

pub fn bundle_for_program(program: &Program, mode: RuntimeMode, target: Target) -> RuntimeBundle {
    match mode {
        RuntimeMode::None => RuntimeBundle {
            mode,
            target,
            symbols: Vec::new(),
            asm: String::new(),
            needs_heap_init: false,
        },
        RuntimeMode::Minimal => {
            let symbols = collect_runtime_symbols(program);
            let mut asm = String::new();
            for symbol in &symbols {
                if !asm.is_empty() {
                    asm.push('\n');
                }
                asm.push_str(snippet_for_symbol(symbol, target));
                if !asm.ends_with('\n') {
                    asm.push('\n');
                }
            }
            let needs_heap_init = symbols.contains(&"__c32__heap_init");
            RuntimeBundle {
                mode,
                target,
                symbols,
                asm,
                needs_heap_init,
            }
        }
    }
}

pub fn unresolved_extern_function_calls(program: &Program, mode: RuntimeMode) -> Vec<String> {
    let provided = match mode {
        RuntimeMode::None => BTreeSet::new(),
        RuntimeMode::Minimal => collect_runtime_symbols(program)
            .into_iter()
            .map(str::to_string)
            .collect(),
    };

    collect_called_externs(program)
        .into_iter()
        .filter(|name| !provided.contains(name))
        .collect()
}

fn collect_runtime_symbols(program: &Program) -> Vec<&'static str> {
    let mut needed = BTreeSet::new();
    for name in collect_called_externs(program) {
        add_symbol_with_deps(&mut needed, &name);
    }

    // if malloc is defined in the program (from libc/malloc.c rather than the ASM stub),
    // we still need the __c32__heap_init ASM stub to initialize the heap before main()
    if program.find_function("malloc").is_some() {
        if let Some(init) = c32_libc_tpcpu::provided_symbols()
            .iter()
            .find(|s| **s == "__c32__heap_init")
        {
            needed.insert(init);
        }
    }

    c32_libc_tpcpu::provided_symbols()
        .iter()
        .copied()
        .filter(|symbol| needed.contains(*symbol))
        .collect()
}

fn collect_called_externs(program: &Program) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    for function in &program.functions {
        for block in &function.blocks {
            for inst in &block.insts {
                match inst {
                    Inst::Call { func_name, .. } | Inst::CallVoid { func_name, .. } => {
                        if program.find_function(func_name).is_none() {
                            names.insert(func_name.clone());
                        }
                    }
                    _ => {}
                }
            }
        }
    }
    names
}

fn add_symbol_with_deps(needed: &mut BTreeSet<&'static str>, name: &str) {
    if c32_libc_tpcpu::snippet_for_symbol(name, Target::Standalone).is_some() {
        if let Some(canonical) = c32_libc_tpcpu::provided_symbols()
            .iter()
            .find(|s| **s == name)
        {
            needed.insert(canonical);
        }
    }
}

fn snippet_for_symbol(symbol: &str, target: Target) -> &'static str {
    c32_libc_tpcpu::snippet_for_symbol(symbol, target)
        .unwrap_or_else(|| panic!("unsupported runtime symbol: {}", symbol))
}

#[cfg(test)]
mod tests {
    use super::*;
    use c32_ir::{
        Block, Const, FuncId, Function, Inst, Local, LocalId, Program, Terminator, Type, Value,
    };

    fn local(id: u32, ty: Type, name: &str) -> Local {
        Local {
            id: LocalId(id),
            ty,
            name: Some(name.to_string()),
        }
    }

    #[test]
    fn selects_runtime_symbols_with_dependencies() {
        let mut program = Program::new();
        program.add_function(Function {
            id: FuncId(0),
            name: "main".to_string(),
            ret_ty: Type::I32,
            params: vec![],
            locals: vec![local(0, Type::I32, "retv")],
            is_variadic: false,
            blocks: vec![Block {
                id: c32_ir::BlockId(0),
                insts: vec![Inst::Call {
                    result: LocalId(0),
                    ret_ty: Type::I32,
                    func_name: "putchar".to_string(),
                    args: vec![Value::Const(Const::Int(65))],
                }],
                terminator: Terminator::Ret {
                    ty: Type::I32,
                    value: Value::Const(Const::Int(0)),
                },
            }],
        });

        let bundle = bundle_for_program(&program, RuntimeMode::Minimal, Target::Standalone);
        assert_eq!(bundle.symbols, vec!["putchar"]);
        assert!(bundle.asm.contains("putchar:"));
    }

    fn make_program_calling(names: &[&str]) -> Program {
        let mut insts: Vec<Inst> = Vec::new();
        let mut locals = vec![local(0, Type::I32, "retv")];

        for (i, name) in names.iter().enumerate() {
            if *name == "abort" {
                insts.push(Inst::CallVoid {
                    func_name: name.to_string(),
                    args: vec![],
                });
            } else if *name == "getchar" {
                let lid = LocalId((i + 1) as u32);
                locals.push(local((i + 1) as u32, Type::I32, &format!("r{}", i)));
                insts.push(Inst::Call {
                    result: lid,
                    ret_ty: Type::I32,
                    func_name: name.to_string(),
                    args: vec![],
                });
            } else {
                let lid = LocalId((i + 1) as u32);
                locals.push(local(
                    (i + 1) as u32,
                    Type::Ptr(Box::new(Type::Void)),
                    &format!("r{}", i),
                ));
                insts.push(Inst::Call {
                    result: lid,
                    ret_ty: Type::Ptr(Box::new(Type::Void)),
                    func_name: name.to_string(),
                    args: vec![
                        Value::Const(Const::Int(0)),
                        Value::Const(Const::Int(0)),
                        Value::Const(Const::Int(0)),
                    ],
                });
            }
        }

        let mut program = Program::new();
        program.add_function(Function {
            id: FuncId(0),
            name: "main".to_string(),
            ret_ty: Type::I32,
            params: vec![],
            locals,
            is_variadic: false,
            blocks: vec![Block {
                id: c32_ir::BlockId(0),
                insts,
                terminator: Terminator::Ret {
                    ty: Type::I32,
                    value: Value::Const(Const::Int(0)),
                },
            }],
        });
        program
    }

    #[test]
    fn bundles_abort() {
        let program = make_program_calling(&["abort"]);
        let bundle = bundle_for_program(&program, RuntimeMode::Minimal, Target::Standalone);
        assert_eq!(bundle.symbols, vec!["abort"]);
        assert!(bundle.asm.contains("abort:"));
        assert!(bundle.asm.contains("hlt"));
    }

    #[test]
    fn bundles_getchar() {
        let program = make_program_calling(&["getchar"]);
        let bundle = bundle_for_program(&program, RuntimeMode::Minimal, Target::Standalone);
        assert_eq!(bundle.symbols, vec!["getchar"]);
        assert!(bundle.asm.contains("getchar:"));
        assert!(bundle.asm.contains("dev_int"));
    }

    #[test]
    fn bundles_memcpy() {
        let program = make_program_calling(&["memcpy"]);
        let bundle = bundle_for_program(&program, RuntimeMode::Minimal, Target::Standalone);
        assert_eq!(bundle.symbols, vec!["memcpy"]);
        assert!(bundle.asm.contains("blkcpy"));
    }

    #[test]
    fn bundles_memset() {
        let program = make_program_calling(&["memset"]);
        let bundle = bundle_for_program(&program, RuntimeMode::Minimal, Target::Standalone);
        assert_eq!(bundle.symbols, vec!["memset"]);
        assert!(bundle.asm.contains("memset:"));
        assert!(bundle.asm.contains("zfill"));
    }

    #[test]
    fn bundles_only_needed_symbols() {
        let program = make_program_calling(&["putchar", "abort"]);
        let bundle = bundle_for_program(&program, RuntimeMode::Minimal, Target::Standalone);
        assert_eq!(bundle.symbols, vec!["putchar", "abort"]);
        assert!(!bundle.asm.contains("getchar:"));
        assert!(!bundle.asm.contains("memset:"));
    }

    #[test]
    fn bundles_all_eight_symbols() {
        let program = make_program_calling(&[
            "putchar", "abort", "getchar", "memcpy", "memset", "strlen", "strcmp", "memcmp",
        ]);
        let bundle = bundle_for_program(&program, RuntimeMode::Minimal, Target::Standalone);
        assert_eq!(
            bundle.symbols,
            vec!["putchar", "abort", "getchar", "memcpy", "memset", "strlen", "strcmp", "memcmp"]
        );
        assert!(!bundle.needs_heap_init);
    }

    #[test]
    fn extern_malloc_not_bundled() {
        let program = make_program_calling(&["malloc"]);
        let bundle = bundle_for_program(&program, RuntimeMode::Minimal, Target::Standalone);
        assert!(bundle.symbols.is_empty());
        assert!(!bundle.needs_heap_init);
    }

    #[test]
    fn bundles_strlen() {
        let program = make_program_calling(&["strlen"]);
        let bundle = bundle_for_program(&program, RuntimeMode::Minimal, Target::Standalone);
        assert_eq!(bundle.symbols, vec!["strlen"]);
        assert!(bundle.asm.contains("strlen:"));
        assert!(bundle.asm.contains("mread8"));
    }

    #[test]
    fn bundles_strcmp() {
        let program = make_program_calling(&["strcmp"]);
        let bundle = bundle_for_program(&program, RuntimeMode::Minimal, Target::Standalone);
        assert_eq!(bundle.symbols, vec!["strcmp"]);
        assert!(bundle.asm.contains("strcmp:"));
        assert!(bundle.asm.contains("isub"));
    }

    #[test]
    fn bundles_memcmp() {
        let program = make_program_calling(&["memcmp"]);
        let bundle = bundle_for_program(&program, RuntimeMode::Minimal, Target::Standalone);
        assert_eq!(bundle.symbols, vec!["memcmp"]);
        assert!(bundle.asm.contains("memcmp:"));
        assert!(bundle.asm.contains("isub"));
    }
    
    #[test]
    fn phobos_putchar_uses_syscall() {
        let program = make_program_calling(&["putchar"]);
        let bundle = bundle_for_program(&program, RuntimeMode::Minimal, Target::Phobos);
        assert_eq!(bundle.symbols, vec!["putchar"]);
        assert_eq!(bundle.target, Target::Phobos);
        assert!(
            bundle.asm.contains("syscall"),
            "phobos putchar must use syscall"
        );
        assert!(
            !bundle.asm.contains("dev_int"),
            "phobos putchar must not use dev_int"
        );
    }

    #[test]
    fn phobos_getchar_uses_syscall() {
        let program = make_program_calling(&["getchar"]);
        let bundle = bundle_for_program(&program, RuntimeMode::Minimal, Target::Phobos);
        assert_eq!(bundle.symbols, vec!["getchar"]);
        assert!(
            bundle.asm.contains("syscall"),
            "phobos getchar must use syscall"
        );
        assert!(
            !bundle.asm.contains("dev_int"),
            "phobos getchar must not use dev_int"
        );
    }

    #[test]
    fn phobos_common_symbols_identical() {
        for name in &["abort", "memcpy", "memset", "strlen", "strcmp", "memcmp"] {
            let program = make_program_calling(&[name]);
            let standalone = bundle_for_program(&program, RuntimeMode::Minimal, Target::Standalone);
            let phobos = bundle_for_program(&program, RuntimeMode::Minimal, Target::Phobos);
            assert_eq!(
                standalone.asm, phobos.asm,
                "common symbol {} should produce identical ASM",
                name
            );
        }
    }

    #[test]
    fn phobos_bundle_records_target() {
        let program = make_program_calling(&["putchar"]);
        let bundle = bundle_for_program(&program, RuntimeMode::Minimal, Target::Phobos);
        assert_eq!(bundle.target, Target::Phobos);

        let bundle = bundle_for_program(&program, RuntimeMode::Minimal, Target::Standalone);
        assert_eq!(bundle.target, Target::Standalone);
    }

    #[test]
    fn none_mode_ignores_target() {
        let program = make_program_calling(&["putchar"]);
        let bundle = bundle_for_program(&program, RuntimeMode::None, Target::Phobos);
        assert!(bundle.symbols.is_empty());
        assert!(bundle.asm.is_empty());
    }
}
