use c32_backend_tpcpu::{emit_program, BackendOptions};
use c32_ir::{
    BinOp, Block, Const, FuncId, Function, Global, GlobalId, GlobalInit, Inst, Local, LocalId,
    Program, Terminator, Type, Value,
};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_path_buf()
}

fn local(id: u32, ty: Type, name: &str) -> Local {
    Local {
        id: LocalId(id),
        ty,
        name: Some(name.to_string()),
    }
}

fn temp_dir(prefix: &str) -> PathBuf {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("{}_{}", prefix, nonce));
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn emits_standalone_asm_for_simple_main() {
    let mut program = Program::new();
    let function = Function {
        id: FuncId(0),
        name: "main".to_string(),
        ret_ty: Type::I32,
        params: vec![],
        locals: vec![local(0, Type::I32, "retv")],
        is_variadic: false,
        blocks: vec![Block {
            id: c32_ir::BlockId(0),
            insts: vec![Inst::Const {
                result: LocalId(0),
                ty: Type::I32,
                value: Value::Const(Const::Int(0)),
            }],
            terminator: Terminator::Ret {
                ty: Type::I32,
                value: Value::Local(LocalId(0)),
            },
        }],
    };
    program.add_function(function);

    let asm = emit_program(
        &program,
        &BackendOptions {
            entry_function: Some("main".to_string()),
            ..BackendOptions::default()
        },
    )
    .unwrap();

    assert!(asm.contains("mem_pow2 24"));
    assert!(asm.contains("__c32__entry:"));
    assert!(asm.contains("__c32__f.main:"));
    assert!(asm.contains("hlt"));
}

#[test]
fn emits_cfg_branch_and_loop_labels() {
    let mut program = Program::new();
    let function = Function {
        id: FuncId(0),
        name: "main".to_string(),
        ret_ty: Type::I32,
        params: vec![],
        locals: vec![local(0, Type::I32, "x"), local(1, Type::I32, "cond")],
        is_variadic: false,
        blocks: vec![
            Block {
                id: c32_ir::BlockId(0),
                insts: vec![
                    Inst::Const {
                        result: LocalId(0),
                        ty: Type::I32,
                        value: Value::Const(Const::Int(1)),
                    },
                    Inst::Const {
                        result: LocalId(1),
                        ty: Type::I32,
                        value: Value::Const(Const::Int(1)),
                    },
                ],
                terminator: Terminator::Branch {
                    cond: Value::Local(LocalId(1)),
                    then_block: c32_ir::BlockId(1),
                    else_block: c32_ir::BlockId(2),
                },
            },
            Block {
                id: c32_ir::BlockId(1),
                insts: vec![Inst::BinOp {
                    result: LocalId(0),
                    op: BinOp::Add,
                    ty: Type::I32,
                    lhs: Value::Local(LocalId(0)),
                    rhs: Value::Const(Const::Int(1)),
                }],
                terminator: Terminator::Jump {
                    target: c32_ir::BlockId(2),
                },
            },
            Block {
                id: c32_ir::BlockId(2),
                insts: vec![],
                terminator: Terminator::Ret {
                    ty: Type::I32,
                    value: Value::Local(LocalId(0)),
                },
            },
        ],
    };
    program.add_function(function);

    let asm = emit_program(&program, &BackendOptions::default()).unwrap();
    assert!(asm.contains("jnz"));
    assert!(asm.contains("jmp"));
    assert!(asm.contains("__c32__b.main.1:"));
    assert!(asm.contains("__c32__b.main.2:"));
}

#[test]
fn emits_switch_as_cmp_branch_chain() {
    let mut program = Program::new();
    let function = Function {
        id: FuncId(0),
        name: "main".to_string(),
        ret_ty: Type::I32,
        params: vec![],
        locals: vec![local(0, Type::I32, "x")],
        is_variadic: false,
        blocks: vec![
            Block {
                id: c32_ir::BlockId(0),
                insts: vec![],
                terminator: Terminator::Switch {
                    discr: Value::Local(LocalId(0)),
                    cases: vec![
                        (Const::Int(1), c32_ir::BlockId(1)),
                        (Const::Int(2), c32_ir::BlockId(2)),
                    ],
                    default: c32_ir::BlockId(3),
                },
            },
            Block {
                id: c32_ir::BlockId(1),
                insts: vec![],
                terminator: Terminator::RetVoid,
            },
            Block {
                id: c32_ir::BlockId(2),
                insts: vec![],
                terminator: Terminator::RetVoid,
            },
            Block {
                id: c32_ir::BlockId(3),
                insts: vec![],
                terminator: Terminator::RetVoid,
            },
        ],
    };
    program.add_function(function);

    let asm = emit_program(&program, &BackendOptions::default()).unwrap();
    assert!(asm.contains("ieq"), "missing ieq comparison");
    assert!(asm.contains("jnz"), "missing conditional jump");
    assert!(asm.contains("jmp"), "missing unconditional jump to default");
    assert!(asm.contains("__c32__b.main.1:"), "missing case 1 block");
    assert!(asm.contains("__c32__b.main.2:"), "missing case 2 block");
    assert!(asm.contains("__c32__b.main.3:"), "missing default block");
    assert!(
        asm.contains("1\n    ieq"),
        "missing compare with constant 1"
    );
    assert!(
        asm.contains("2\n    ieq"),
        "missing compare with constant 2"
    );
}

#[test]
fn emits_call_indirect() {
    let mut program = Program::new();
    let function = Function {
        id: FuncId(0),
        name: "main".to_string(),
        ret_ty: Type::I32,
        params: vec![],
        locals: vec![
            local(
                0,
                Type::FnPtr {
                    params: vec![],
                    ret: Box::new(Type::I32),
                },
                "fp",
            ),
            local(1, Type::I32, "retv"),
        ],
        is_variadic: false,
        blocks: vec![Block {
            id: c32_ir::BlockId(0),
            insts: vec![Inst::CallIndirect {
                result: LocalId(1),
                ret_ty: Type::I32,
                fn_ptr: Value::Local(LocalId(0)),
                args: vec![],
            }],
            terminator: Terminator::Ret {
                ty: Type::I32,
                value: Value::Const(Const::Int(0)),
            },
        }],
    };
    program.add_function(function);

    let asm = emit_program(&program, &BackendOptions::default()).unwrap();
    assert!(
        asm.contains("call"),
        "indirect call should emit 'call' instruction: {}",
        asm
    );
    assert!(
        asm.contains("mread32"),
        "should load function pointer value: {}",
        asm
    );
}

#[test]
fn emits_globals_and_string_bytes() {
    let mut program = Program::new();
    program.add_global(Global {
        id: GlobalId(0),
        name: "msg".to_string(),
        ty: Type::Array(Box::new(Type::U8), 3),
        init: GlobalInit::Const(Const::Bytes(vec![65, 66, 0])),
        is_const: true,
    });

    let asm = emit_program(&program, &BackendOptions::default()).unwrap();
    assert!(asm.contains("__c32__g.msg:"));
    assert!(asm.contains("bytes 65 66 0;"));
}

fn as_trom_path() -> PathBuf {
    workspace_root().join("vendor/TPCPU/distro/roms/as.trom")
}

#[test]
fn frontend_to_asm_to_assembler_to_emulator_putchar() {
    let dir = temp_dir("tpcpu_backend_e2e");
    let src = dir.join("main.c");
    let asm = dir.join("auto_out.t");
    let emu = dir.join("tpcpu");

    fs::write(
        &src,
        "extern int putchar(int);\nint main() { putchar(65); return 0; }\n",
    )
    .unwrap();

    let compile = Command::new("cargo")
        .args([
            "run",
            "--quiet",
            "--bin",
            "tpcpu-cc",
            "--",
            "--emit",
            "asm",
            "--runtime",
            "none",
            src.to_str().unwrap(),
            "--output",
            asm.to_str().unwrap(),
        ])
        .current_dir(workspace_root())
        .output()
        .expect("run tpcpu-cc");
    assert!(
        compile.status.success(),
        "compiler failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&compile.stdout),
        String::from_utf8_lossy(&compile.stderr)
    );

    append_support_asm(&asm);
    build_tool(
        &emu,
        &workspace_root()
            .join("vendor/TPCPU/distro/opt/faster_pc_emulator_linux.c")
            .to_string_lossy()
            .into_owned(),
        &["-O2", "-lm", "-lpthread"],
    );

    let assemble = Command::new(&emu)
        .arg(as_trom_path())
        .current_dir(&dir)
        .output()
        .expect("run assembler");
    assert!(
        assemble.status.success(),
        "assembler failed\nassembler output:\n{}",
        String::from_utf8_lossy(&assemble.stdout),
    );

    let rom = dir.join("auto_out.bin");
    assert!(rom.exists(), "assembler did not produce auto_out.bin");

    let run = Command::new(&emu)
        .arg("auto_out.bin")
        .current_dir(&dir)
        .output()
        .expect("run emulator");
    assert!(
        run.status.success(),
        "emulator failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&run.stdout),
        String::from_utf8_lossy(&run.stderr)
    );

    let stdout = String::from_utf8_lossy(&run.stdout);
    assert!(
        stdout.contains('A'),
        "emulator stdout did not contain expected character\nstdout:\n{}\nstderr:\n{}",
        stdout,
        String::from_utf8_lossy(&run.stderr)
    );
}

fn append_support_asm(path: &Path) {
    let mut current = fs::read_to_string(path).unwrap();
    current.push_str("\nputchar:\n    (-12) bprel mread32\n    1 swap 0 0 dev_int pop\n    ret\n");
    fs::write(path, current).unwrap();
}

#[test]
fn emits_multiple_string_literal_globals_with_unique_labels() {
    let mut program = Program::new();
    program.add_global(Global {
        id: GlobalId(0),
        name: "__c32__str_0".to_string(),
        ty: Type::Array(Box::new(Type::U8), 4),
        init: GlobalInit::Const(Const::Bytes(vec![97, 98, 99, 0])), 
        is_const: true,
    });
    program.add_global(Global {
        id: GlobalId(1),
        name: "__c32__str_1".to_string(),
        ty: Type::Array(Box::new(Type::U8), 4),
        init: GlobalInit::Const(Const::Bytes(vec![120, 121, 122, 0])), 
        is_const: true,
    });
    let function = Function {
        id: FuncId(0),
        name: "test".to_string(),
        ret_ty: Type::I32,
        params: vec![],
        locals: vec![
            local(0, Type::Ptr(Box::new(Type::I8)), "s1"),
            local(1, Type::Ptr(Box::new(Type::I8)), "s2"),
        ],
        is_variadic: false,
        blocks: vec![Block {
            id: c32_ir::BlockId(0),
            insts: vec![
                Inst::Store {
                    ty: Type::Ptr(Box::new(Type::I8)),
                    value: Value::Const(Const::GlobalRef("__c32__str_0".to_string())),
                    ptr: Value::Local(LocalId(0)),
                },
                Inst::Store {
                    ty: Type::Ptr(Box::new(Type::I8)),
                    value: Value::Const(Const::GlobalRef("__c32__str_1".to_string())),
                    ptr: Value::Local(LocalId(1)),
                },
            ],
            terminator: Terminator::Ret {
                ty: Type::I32,
                value: Value::Const(Const::Int(0)),
            },
        }],
    };
    program.add_function(function);

    let asm = emit_program(&program, &BackendOptions::default()).unwrap();

    assert!(
        asm.contains("__c32__g.__c32__str_0:"),
        "missing label for str_0"
    );
    assert!(
        asm.contains("__c32__g.__c32__str_1:"),
        "missing label for str_1"
    );
    assert!(asm.contains("bytes 97 98 99 0;"), "missing bytes for 'abc'");
    assert!(
        asm.contains("bytes 120 121 122 0;"),
        "missing bytes for 'xyz'"
    );
    assert!(
        asm.contains("__c32__g.__c32__str_0"),
        "function should reference str_0"
    );
    assert!(
        asm.contains("__c32__g.__c32__str_1"),
        "function should reference str_1"
    );
}

fn build_tool(output: &Path, source: &str, extra: &[&str]) {
    let mut cmd = Command::new("cc");
    cmd.arg(source).arg("-o").arg(output);
    for flag in extra {
        cmd.arg(flag);
    }
    let res = cmd.output().expect("spawn cc");
    assert!(
        res.status.success(),
        "cc failed for {}\nstdout:\n{}\nstderr:\n{}",
        source,
        String::from_utf8_lossy(&res.stdout),
        String::from_utf8_lossy(&res.stderr)
    );
}
