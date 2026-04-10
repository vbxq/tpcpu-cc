

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;
use std::time::{SystemTime, UNIX_EPOCH};

struct Toolchain {
    emulator: PathBuf,
}

static TOOLCHAIN: OnceLock<Toolchain> = OnceLock::new();

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_path_buf()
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

fn build_tool(output: &Path, source: &Path, extra: &[&str]) {
    let mut cmd = Command::new("cc");
    cmd.arg(source).arg("-o").arg(output);
    for flag in extra {
        cmd.arg(flag);
    }
    let res = cmd.output().expect("spawn cc");
    assert!(
        res.status.success(),
        "cc failed for {}\nstderr:\n{}",
        source.display(),
        String::from_utf8_lossy(&res.stderr)
    );
}

fn as_trom_path() -> PathBuf {
    workspace_root().join("vendor/TPCPU/distro/roms/as.trom")
}

fn toolchain() -> &'static Toolchain {
    TOOLCHAIN.get_or_init(|| {
        let root = workspace_root();
        let dir = temp_dir("tpcpu_phobos_tools");
        let emulator = dir.join("tpcpu");
        build_tool(
            &emulator,
            &root.join("vendor/TPCPU/distro/opt/faster_pc_emulator_linux.c"),
            &["-O2", "-lm", "-lpthread"],
        );
        Toolchain { emulator }
    })
}

fn libc_deps_for_source(source: &Path) -> Vec<PathBuf> {
    let content = fs::read_to_string(source).unwrap_or_default();
    let libc = workspace_root().join("libc");
    let mut need_malloc = false;
    let mut need_stdlib = false;
    let mut need_printf = false;
    let mut need_stdio = false;
    let mut need_string = false;
    let mut need_softfloat = false;
    let mut need_math_float = false;
    let mut need_math = false;
    let mut need_atof = false;
    let mut need_ctype = false;
    let mut need_time = false;

    
    if content.contains("malloc") || content.contains("free(") { need_malloc = true; }
    if content.contains("realloc") || content.contains("calloc") || content.contains("atoi")
        || content.contains("strtol") || content.contains("rand(") || content.contains("itoa")
        || content.contains("utoa") || content.contains("abs(")
    {
        need_stdlib = true;
    }
    if content.contains("printf") || content.contains("sprintf") || content.contains("fprintf")
        || content.contains("snprintf") { need_printf = true; }
    if content.contains("fopen") || content.contains("fclose") || content.contains("fgets")
    { need_stdio = true; }
    if content.contains("memmove") || content.contains("strdup") || content.contains("strcpy")
        || content.contains("strcat") || content.contains("strstr") || content.contains("strchr")
        || content.contains("strncmp") || content.contains("strnlen") || content.contains("strncpy")
    {
        need_string = true;
    }
    if content.contains("(float)") || content.contains("float ") || content.contains("__sf_")
    { need_softfloat = true; }
    if content.contains("fabsf") || content.contains("floorf") || content.contains("sqrtf")
        || content.contains("ceilf") || content.contains("roundf") || content.contains("fmodf")
    { need_softfloat = true; need_math_float = true; }
    if content.contains("tpcpu_sin") || content.contains("tpcpu_cos") || content.contains("tpcpu_sqrt")
    { need_math = true; }
    if content.contains("atof") || content.contains("ftoa") { need_atof = true; }
    if content.contains("isdigit") || content.contains("isalpha") || content.contains("tolower")
        || content.contains("toupper") || content.contains("isalnum") { need_ctype = true; }
    if content.contains("time(") || content.contains("clock(") || content.contains("difftime(")
        || content.contains("mktime(") || content.contains("localtime(")
        || content.contains("gmtime(") || content.contains("strftime(")
    { need_time = true; }

    
    if need_stdlib  { need_malloc = true; }    
    if need_string  { need_malloc = true; }    
    if need_printf  { need_softfloat = true; } 

    
    let mut files: Vec<PathBuf> = Vec::new();
    let mut push = |f: PathBuf| { if !files.contains(&f) { files.push(f); } };
    if need_malloc     { push(libc.join("malloc.c")); }
    if need_stdlib     { push(libc.join("stdlib.c")); }
    if need_softfloat  { push(libc.join("softfloat.c")); }
    if need_math_float { push(libc.join("math_float.c")); }
    if need_printf     { push(libc.join("printf.c")); }
    if need_stdio      { push(libc.join("stdio.c")); }
    if need_string     { push(libc.join("string.c")); }
    if need_math       { push(libc.join("math.c")); }
    if need_atof       { push(libc.join("atof.c")); }
    if need_ctype      { push(libc.join("ctype.c")); }
    if need_time       { push(libc.join("time.c")); }
    files
}

fn compile_to_asm(source: &Path, output: &Path, target: &str) {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_tpcpu-cc"));
    cmd.args(["--emit", "asm", "--runtime", "minimal", "--target", target]);
    for lib in libc_deps_for_source(source) {
        cmd.arg(lib.to_str().unwrap());
    }
    cmd.arg(source.to_str().unwrap());
    cmd.args(["--output", output.to_str().unwrap()]);
    let compile = cmd.output().expect("run tpcpu-cc");
    assert!(
        compile.status.success(),
        "compiler failed for {} (target={})\nstdout:\n{}\nstderr:\n{}",
        source.display(),
        target,
        String::from_utf8_lossy(&compile.stdout),
        String::from_utf8_lossy(&compile.stderr)
    );
}

fn assemble(asm_path: &Path) {
    let tools = toolchain();
    let dir = asm_path.parent().unwrap();
    let auto_out_t = dir.join("auto_out.t");
    if asm_path != auto_out_t {
        fs::copy(asm_path, &auto_out_t).expect("copy asm to auto_out.t");
    }
    let result = Command::new(&tools.emulator)
        .arg(as_trom_path())
        .current_dir(dir)
        .output()
        .expect("run assembler");
    assert!(
        result.status.success(),
        "assembler failed for {}\nassembler output:\n{}",
        asm_path.display(),
        String::from_utf8_lossy(&result.stdout),
    );
    let rom = dir.join("auto_out.bin");
    assert!(
        rom.exists(),
        "assembler did not produce auto_out.bin for {}",
        asm_path.display()
    );
}

fn io_programs() -> &'static [&'static str] {
    &[
        "hello_putchar",
        "arithmetic",
        "control_flow",
        "globals",
        "arrays",
        "sizeof",
        "logical_or",
        "compound_ops",
        "do_while_ternary",
        "ptr_arith_arrow",
        "complex_program",
        "fnptr_simple",
        "fnptr_apply",
        "fnptr_multi_call",
        "fnptr_zero_two_args",
        "call_int_to_float_arg",
        "call_local_scratch",
        "switch_simple",
        "switch_default",
        "enum_switch",
        "switch_fallthrough",
        "getchar_echo",
        "strlen_test",
        "strcmp_test",
        "memcmp_test",
        "return_call_voidptr_bug",
        "struct_multidim_array_stride",
        "record_layout_regression",
        "for_comma_clauses",
        "makeseed_repro",
        "strlit_direct_arg",
        "strlit_local_ptr",
        "strlit_indirect_use",
        "strlit_multi",
        "charlit_test",
        "stackrel_restore_union",
    ]
}

fn all_corpus() -> &'static [&'static str] {
    &[
        "hello_putchar",
        "arithmetic",
        "control_flow",
        "globals",
        "pointers",
        "arrays",
        "structs",
        "sizeof",
        "array_decay",
        "logical_or",
        "compound_ops",
        "do_while_ternary",
        "ptr_arith_arrow",
        "complex_program",
        "fnptr_simple",
        "fnptr_apply",
        "fnptr_multi_call",
        "fnptr_zero_two_args",
        "call_local_scratch",
        "switch_simple",
        "switch_default",
        "enum_switch",
        "switch_fallthrough",
        "abort_test",
        "getchar_echo",
        "memcpy_test",
        "memset_test",
        "memset_nonzero",
        "memcpy_retval",
        "memset_retval",
        "strlen_test",
        "strcmp_test",
        "memcmp_test",
        "malloc_basic",
        "malloc_multi",
        "malloc_free_reuse",
        "malloc_write_read",
        "return_call_voidptr_bug",
        "struct_multidim_array_stride",
        "record_layout_regression",
        "for_comma_clauses",
        "makeseed_repro",
        "strlit_direct_arg",
        "strlit_local_ptr",
        "strlit_indirect_use",
        "strlit_multi",
        "charlit_test",
        "stackrel_restore_union",
    ]
}

#[test]
fn all_corpus_compile_with_target_phobos() {
    let root = workspace_root();
    let corpus_dir = root.join("examples/corpus");
    for name in all_corpus() {
        let dir = temp_dir(&format!("tpcpu_phobos_compile_{}", name));
        let asm = dir.join(format!("{}.t", name));
        let source = corpus_dir.join(format!("{}.c", name));
        assert!(
            source.exists(),
            "missing corpus source {}",
            source.display()
        );
        compile_to_asm(&source, &asm, "phobos");
        assert!(asm.exists(), "missing Phobos ASM output for {}", name);
    }
}

#[test]
fn phobos_io_programs_use_syscall_not_dev_int() {
    let root = workspace_root();
    let corpus_dir = root.join("examples/corpus");
    for name in io_programs() {
        let dir = temp_dir(&format!("tpcpu_phobos_io_{}", name));
        let asm_path = dir.join(format!("{}.t", name));
        let source = corpus_dir.join(format!("{}.c", name));
        compile_to_asm(&source, &asm_path, "phobos");
        let asm = fs::read_to_string(&asm_path).unwrap();
        
        
        
        let code_section = asm.split("__c32__heap_start:").next().unwrap_or(&asm);
        
        let after_entry = code_section
            .split("__c32__entry:")
            .last()
            .unwrap_or(code_section);
        assert!(
            !after_entry.contains("dev_int"),
            "Phobos ASM for {} should not use dev_int instruction in code: found dev_int in:\n{}",
            name,
            after_entry
        );
    }
}

#[test]
fn phobos_putchar_emits_syscall_0x101() {
    let root = workspace_root();
    let source = root.join("examples/corpus/hello_putchar.c");
    let dir = temp_dir("tpcpu_phobos_putchar_check");
    let asm_path = dir.join("test.t");
    compile_to_asm(&source, &asm_path, "phobos");
    let asm = fs::read_to_string(&asm_path).unwrap();
    assert!(
        asm.contains("0x101 syscall"),
        "phobos putchar should emit '0x101 syscall'"
    );
}

#[test]
fn phobos_getchar_emits_syscall_0x102() {
    let root = workspace_root();
    let source = root.join("examples/corpus/getchar_echo.c");
    let dir = temp_dir("tpcpu_phobos_getchar_check");
    let asm_path = dir.join("test.t");
    compile_to_asm(&source, &asm_path, "phobos");
    let asm = fs::read_to_string(&asm_path).unwrap();
    assert!(
        asm.contains("0x102 syscall"),
        "phobos getchar should emit '0x102 syscall'"
    );
}

#[test]
fn phobos_abort_uses_hlt() {
    let root = workspace_root();
    let source = root.join("examples/corpus/abort_test.c");
    let dir = temp_dir("tpcpu_phobos_abort_check");
    let asm_path = dir.join("test.t");
    compile_to_asm(&source, &asm_path, "phobos");
    let asm = fs::read_to_string(&asm_path).unwrap();
    assert!(
        asm.contains("abort:"),
        "phobos abort should have abort: label"
    );
    
    let abort_section = asm.split("abort:").nth(1).unwrap_or("");
    let abort_body = abort_section
        .split('\n')
        .take(3)
        .collect::<Vec<_>>()
        .join("\n");
    assert!(abort_body.contains("hlt"), "phobos abort should use hlt");
}

#[test]
fn phobos_asm_assembles_successfully() {
    let root = workspace_root();
    let corpus_dir = root.join("examples/corpus");
    
    for name in &["hello_putchar", "abort_test", "malloc_basic", "strlen_test"] {
        let dir = temp_dir(&format!("tpcpu_phobos_asm_{}", name));
        let asm = dir.join(format!("{}.t", name));
        let source = corpus_dir.join(format!("{}.c", name));
        compile_to_asm(&source, &asm, "phobos");
        assemble(&asm);
    }
}

#[test]
fn standalone_default_is_preserved() {
    
    let root = workspace_root();
    let source = root.join("examples/corpus/hello_putchar.c");
    let dir = temp_dir("tpcpu_standalone_default");
    let asm_path = dir.join("test.t");
    
    let compile = Command::new(env!("CARGO_BIN_EXE_tpcpu-cc"))
        .args([
            "--emit",
            "asm",
            "--runtime",
            "minimal",
            source.to_str().unwrap(),
            "--output",
            asm_path.to_str().unwrap(),
        ])
        .output()
        .expect("run tpcpu-cc");
    assert!(compile.status.success());
    let asm = fs::read_to_string(&asm_path).unwrap();
    let after_entry = asm.split("__c32__entry:").last().unwrap_or(&asm);
    assert!(
        after_entry.contains("dev_int"),
        "default target should be standalone (dev_int)"
    );
    assert!(
        !after_entry.contains("syscall"),
        "default target should not use syscall"
    );
}
