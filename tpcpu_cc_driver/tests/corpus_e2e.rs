use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;
use std::time::{SystemTime, UNIX_EPOCH};

struct Toolchain {
    emulator: PathBuf,
}

struct CorpusCase {
    name: &'static str,
    expected_stdout: &'static str,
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
        "cc failed for {}\nstdout:\n{}\nstderr:\n{}",
        source.display(),
        String::from_utf8_lossy(&res.stdout),
        String::from_utf8_lossy(&res.stderr)
    );
}

fn as_trom_path() -> PathBuf {
    workspace_root().join("vendor/TPCPU/distro/roms/as.trom")
}

fn toolchain() -> &'static Toolchain {
    TOOLCHAIN.get_or_init(|| {
        let root = workspace_root();
        let dir = temp_dir("tpcpu_corpus_tools");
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

    
    if content.contains("malloc") || content.contains("free(") {
        need_malloc = true;
    }
    if content.contains("realloc") || content.contains("calloc") || content.contains("atoi")
        || content.contains("strtol") || content.contains("strtoul") || content.contains("rand(")
        || content.contains("itoa") || content.contains("utoa") || content.contains("abs(")
    {
        need_stdlib = true;
    }
    if content.contains("printf") || content.contains("sprintf") || content.contains("fprintf")
        || content.contains("snprintf")
    {
        need_printf = true;
    }
    if content.contains("fopen") || content.contains("fclose") || content.contains("fgets") {
        need_stdio = true;
    }
    if content.contains("memmove") || content.contains("strdup") || content.contains("strcpy")
        || content.contains("strcat") || content.contains("strstr") || content.contains("strchr")
        || content.contains("strncmp") || content.contains("strnlen") || content.contains("strncpy")
    {
        need_string = true;
    }
    if content.contains("(float)") || content.contains("float ") || content.contains("float\t")
        || content.contains("__sf_")
    {
        need_softfloat = true;
    }
    if content.contains("fabsf") || content.contains("floorf") || content.contains("sqrtf")
        || content.contains("ceilf") || content.contains("roundf") || content.contains("fmodf")
    {
        need_softfloat = true;
        need_math_float = true;
    }
    if content.contains("tpcpu_sin") || content.contains("tpcpu_cos") || content.contains("tpcpu_tan")
        || content.contains("tpcpu_sqrt") || content.contains("tpcpu_abs_f")
    {
        need_math = true;
    }
    if content.contains("atof") || content.contains("ftoa") {
        need_atof = true;
    }
    if content.contains("isdigit") || content.contains("isalpha") || content.contains("isupper")
        || content.contains("islower") || content.contains("isspace") || content.contains("tolower")
        || content.contains("toupper") || content.contains("isalnum")
    {
        need_ctype = true;
    }
    if content.contains("time(") || content.contains("clock(") || content.contains("difftime(")
        || content.contains("mktime(") || content.contains("localtime(")
        || content.contains("gmtime(") || content.contains("strftime(")
    {
        need_time = true;
    }

    
    if need_stdlib  { need_malloc = true; }   
    if need_string  { need_malloc = true; }   
    if need_printf  { need_softfloat = true; } 

    
    let mut files: Vec<PathBuf> = Vec::new();
    let mut push = |f: PathBuf| { if !files.contains(&f) { files.push(f); } };
    if need_malloc    { push(libc.join("malloc.c")); }
    if need_stdlib    { push(libc.join("stdlib.c")); }
    if need_softfloat { push(libc.join("softfloat.c")); }
    if need_math_float { push(libc.join("math_float.c")); }
    if need_printf    { push(libc.join("printf.c")); }
    if need_stdio     { push(libc.join("stdio.c")); }
    if need_string    { push(libc.join("string.c")); }
    if need_math      { push(libc.join("math.c")); }
    if need_atof      { push(libc.join("atof.c")); }
    if need_ctype     { push(libc.join("ctype.c")); }
    if need_time      { push(libc.join("time.c")); }
    files
}

fn compile_to_asm(source: &Path, output: &Path, runtime: &str) {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_tpcpu-cc"));
    cmd.args(["--emit", "asm", "--runtime", runtime]);
    for lib in libc_deps_for_source(source) {
        cmd.arg(lib.to_str().unwrap());
    }
    cmd.arg(source.to_str().unwrap());
    cmd.args(["--output", output.to_str().unwrap()]);
    let compile = cmd.output().expect("run tpcpu-cc");
    assert!(
        compile.status.success(),
        "compiler failed for {}\nstdout:\n{}\nstderr:\n{}",
        source.display(),
        String::from_utf8_lossy(&compile.stdout),
        String::from_utf8_lossy(&compile.stderr)
    );
}

fn compile_to_asm_with_target(source: &Path, output: &Path, runtime: &str, target: &str) {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_tpcpu-cc"));
    cmd.args(["--emit", "asm", "--runtime", runtime, "--target", target]);
    for lib in libc_deps_for_source(source) {
        cmd.arg(lib.to_str().unwrap());
    }
    cmd.arg(source.to_str().unwrap());
    cmd.args(["--output", output.to_str().unwrap()]);
    let compile = cmd.output().expect("run tpcpu-cc");
    assert!(
        compile.status.success(),
        "compiler failed for {}\nstdout:\n{}\nstderr:\n{}",
        source.display(),
        String::from_utf8_lossy(&compile.stdout),
        String::from_utf8_lossy(&compile.stderr)
    );
}

fn assemble_only(asm_path: &Path) {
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

fn assemble_and_run(asm_path: &Path) -> String {
    let tools = toolchain();
    let dir = asm_path.parent().unwrap();

    assemble_only(asm_path);

    let run = Command::new(&tools.emulator)
        .arg("auto_out.bin")
        .current_dir(dir)
        .output()
        .expect("run emulator");
    assert!(
        run.status.success(),
        "emulator failed for {}\nstdout:\n{}\nstderr:\n{}",
        asm_path.display(),
        String::from_utf8_lossy(&run.stdout),
        String::from_utf8_lossy(&run.stderr)
    );

    String::from_utf8_lossy(&run.stdout).to_string()
}

fn corpus_sources() -> &'static [&'static str] {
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
        "call_int_to_float_arg",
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
        "struct_multidim_array_stride",
        "strlit_direct_arg",
        "strlit_local_ptr",
        "strlit_indirect_use",
        "strlit_multi",
        "charlit_test",
        "standalone_argc_argv",
        "stackrel_restore_union",
        "fncall_subscript",
        "k5_stress_malloc",
        "k5_stress_free_reuse",
        "k5_stress_hashtable",
        "k5_diag_minimal",
        "k5_diag_deref_chain",
        "k5_diag_lookup_mini",
        "while_and_cond",
        "ptr_compound_assign",
        "member_inc_dec",
        "ptr_compound_assign_retval",
        "ptr_compound_assign_char_sub",
        "member_inc_dec_deref_variants",
        
        "global_array_zero",
        "global_array_init",
        "global_array_partial_init",
        "global_struct_array",
        
        "global_single_struct",
        "global_struct_init",
        "static_global",
        "global_struct_array_init",
        "static_struct_global",
        
        "global_multi_read",
        "global_compound_stress",
        "global_write_stress",
        
        "logical_rvalue",
        "global_constexpr_init",
        
        "double_deref",
        "vardecl_array_expr",
        
        "struct_param_byval",
        "struct_return_byval",
        "struct_copy_local",
        "struct_byval_independence",
        "struct_byval_ptrfield",
        "struct_byval_chain",
        "struct_init_list",
        
        "struct_indirect_call",
        "struct_indirect_sret",
        "struct_ternary",
        "struct_nested",
        "struct_array_field",
        "struct_designated_init",
        "struct_designated_init_outoforder",
        "struct_indirect_both",
        "fnptr_struct_field_call",
        "global_fnptr_init",
        "struct_nested_3level",
        "struct_designated_init_skip",
        "struct_fnptr_field_byval",
        "struct_return_in_expr",
        
        "ptr_arith_scale_int",
        "ptr_arith_scale_char",
        "ptr_arith_scale_struct",
        "ptr_arith_cast_chain",
        
        "init_list_infer_size",
        "init_list_zero_pad",
        "init_list_nested_struct",
        "init_list_struct_array_field",
        "init_list_char_pad",
        
        "static_local_persist",
        
        "sizeof_static_local",
        
        "multifile_header_test",
        
        "stddef_test",
        
        "addr_of_arr_elem",
        
        "addr_of_ptr_var",
        
        "union_basic",
        "union_designated_init",
        "union_in_struct",
        "union_ptr_access",
        "union_copy",
        "union_array",
        "union_global_init",
        
        "union_anon_basic",
        "union_anon_struct",
        
        "global_struct_strlit",
        "global_struct_fnptr",
        
        "goto_forward",
        "goto_backward_loop",
        "goto_in_if",
        "goto_nested_blocks",
        
        "setjmp_basic",
        "setjmp_deep_call",
        "setjmp_zero_becomes_one",
        
        "realloc_canonical",
        "memmove_test",
        
        "atof_ftoa_test",
        
        "utoa_test",
        
        "fixedpoint_math_test",
        
        "float_basic",
    ]
}

fn compile_only_limit_programs() -> &'static [&'static str] {
    &["global_nested_struct_init"]
}

fn e2e_examples() -> &'static [CorpusCase] {
    &[
        CorpusCase {
            name: "hello_putchar",
            expected_stdout: "H\n",
        },
        CorpusCase {
            name: "arithmetic",
            expected_stdout: "7\n",
        },
        CorpusCase {
            name: "control_flow",
            expected_stdout: "C\n",
        },
        CorpusCase {
            name: "globals",
            expected_stdout: "G\n",
        },
        CorpusCase {
            name: "arrays",
            expected_stdout: "R\n",
        },
        CorpusCase {
            name: "sizeof",
            expected_stdout: "Z\n",
        },
        CorpusCase {
            name: "logical_or",
            expected_stdout: "O\n",
        },
        CorpusCase {
            name: "compound_ops",
            expected_stdout: "A\n",
        },
        CorpusCase {
            name: "do_while_ternary",
            expected_stdout: "D\n",
        },
        CorpusCase {
            name: "ptr_arith_arrow",
            expected_stdout: "B\n",
        },
        CorpusCase {
            name: "complex_program",
            expected_stdout: "W\n",
        },
        CorpusCase {
            name: "fnptr_simple",
            expected_stdout: "A\n",
        },
        CorpusCase {
            name: "fnptr_apply",
            expected_stdout: "B\n",
        },
        CorpusCase {
            name: "fnptr_multi_call",
            expected_stdout: "C\n",
        },
        CorpusCase {
            name: "fnptr_zero_two_args",
            expected_stdout: "A\n",
        },
        CorpusCase {
            name: "call_int_to_float_arg",
            expected_stdout: "A\n",
        },
        CorpusCase {
            name: "call_local_scratch",
            expected_stdout: "ZA\n",
        },
        CorpusCase {
            name: "switch_simple",
            expected_stdout: "S\n",
        },
        CorpusCase {
            name: "switch_default",
            expected_stdout: "D\n",
        },
        CorpusCase {
            name: "enum_switch",
            expected_stdout: "E\n",
        },
        CorpusCase {
            name: "switch_fallthrough",
            expected_stdout: "N\n",
        },
        CorpusCase {
            name: "abort_test",
            expected_stdout: "A",
        },
        CorpusCase {
            name: "getchar_echo",
            expected_stdout: "E\n",
        },
        CorpusCase {
            name: "memcpy_test",
            expected_stdout: "M\n",
        },
        CorpusCase {
            name: "memset_test",
            expected_stdout: "Z\n",
        },
        CorpusCase {
            name: "memset_nonzero",
            expected_stdout: "N\n",
        },
        CorpusCase {
            name: "memcpy_retval",
            expected_stdout: "R\n",
        },
        CorpusCase {
            name: "memset_retval",
            expected_stdout: "R\n",
        },
        CorpusCase {
            name: "strlen_test",
            expected_stdout: "L\n",
        },
        CorpusCase {
            name: "strcmp_test",
            expected_stdout: "C\n",
        },
        CorpusCase {
            name: "memcmp_test",
            expected_stdout: "E\n",
        },
        CorpusCase {
            name: "malloc_basic",
            expected_stdout: "A\n",
        },
        CorpusCase {
            name: "malloc_multi",
            expected_stdout: "M\n",
        },
        CorpusCase {
            name: "malloc_free_reuse",
            expected_stdout: "R\n",
        },
        CorpusCase {
            name: "malloc_write_read",
            expected_stdout: "W\n",
        },
        CorpusCase {
            name: "return_call_voidptr_bug",
            expected_stdout: "A\n",
        },
        CorpusCase {
            name: "struct_multidim_array_stride",
            expected_stdout: "A\n",
        },
        CorpusCase {
            name: "record_layout_regression",
            expected_stdout: "A\n",
        },
        CorpusCase {
            name: "for_comma_clauses",
            expected_stdout: "C\n",
        },
        CorpusCase {
            name: "strlit_direct_arg",
            expected_stdout: "D\n",
        },
        CorpusCase {
            name: "strlit_local_ptr",
            expected_stdout: "P\n",
        },
        CorpusCase {
            name: "strlit_indirect_use",
            expected_stdout: "I\n",
        },
        CorpusCase {
            name: "strlit_multi",
            expected_stdout: "M\n",
        },
        CorpusCase {
            name: "charlit_test",
            expected_stdout: "K\n",
        },
        CorpusCase {
            name: "stackrel_restore_union",
            expected_stdout: "A\n",
        },
        CorpusCase {
            name: "fncall_subscript",
            expected_stdout: "R\n",
        },
        CorpusCase {
            name: "k5_stress_malloc",
            expected_stdout: "S\n",
        },
        CorpusCase {
            name: "k5_stress_free_reuse",
            expected_stdout: "R\n",
        },
        CorpusCase {
            name: "k5_stress_hashtable",
            expected_stdout: "KKKKKKKKKK\n",
        },
        CorpusCase {
            name: "k5_diag_minimal",
            expected_stdout: "123456\n",
        },
        CorpusCase {
            name: "k5_diag_deref_chain",
            expected_stdout: "12h\n",
        },
        CorpusCase {
            name: "k5_diag_lookup_mini",
            expected_stdout: "12-45\n",
        },
        CorpusCase {
            name: "while_and_cond",
            expected_stdout: "W\n",
        },
        CorpusCase {
            name: "ptr_compound_assign",
            expected_stdout: "M\n",
        },
        CorpusCase {
            name: "member_inc_dec",
            expected_stdout: "M\n",
        },
        CorpusCase {
            name: "ptr_compound_assign_retval",
            expected_stdout: "K\n",
        },
        CorpusCase {
            name: "ptr_compound_assign_char_sub",
            expected_stdout: "O\n",
        },
        CorpusCase {
            name: "member_inc_dec_deref_variants",
            expected_stdout: "L\n",
        },
        
        CorpusCase {
            name: "global_array_zero",
            expected_stdout: "K\n",
        },
        CorpusCase {
            name: "global_array_init",
            expected_stdout: "P\n",
        },
        CorpusCase {
            name: "global_array_partial_init",
            expected_stdout: "<\n",
        },
        CorpusCase {
            name: "global_struct_array",
            expected_stdout: "9\n",
        },
        
        CorpusCase {
            name: "global_single_struct",
            expected_stdout: "7\n",
        },
        CorpusCase {
            name: "global_struct_init",
            expected_stdout: "K\n",
        },
        CorpusCase {
            name: "static_global",
            expected_stdout: "S\n",
        },
        CorpusCase {
            name: "global_struct_array_init",
            expected_stdout: "T\n",
        },
        CorpusCase {
            name: "static_struct_global",
            expected_stdout: "V\n",
        },
        
        CorpusCase {
            name: "global_multi_read",
            expected_stdout: "G\n",
        },
        CorpusCase {
            name: "global_compound_stress",
            expected_stdout: "S\n",
        },
        CorpusCase {
            name: "global_write_stress",
            expected_stdout: "W\n",
        },
        
        CorpusCase {
            name: "logical_rvalue",
            expected_stdout: "L\n",
        },
        CorpusCase {
            name: "global_constexpr_init",
            expected_stdout: "C\n",
        },
        
        CorpusCase {
            name: "double_deref",
            expected_stdout: "D\n",
        },
        CorpusCase {
            name: "vardecl_array_expr",
            expected_stdout: "V\n",
        },
        
        CorpusCase {
            name: "struct_param_byval",
            expected_stdout: "2\n", 
        },
        CorpusCase {
            name: "struct_return_byval",
            expected_stdout: "A\n", 
        },
        CorpusCase {
            name: "struct_copy_local",
            expected_stdout: "A\n", 
        },
        CorpusCase {
            name: "struct_byval_independence",
            expected_stdout: "A\n", 
        },
        CorpusCase {
            name: "struct_byval_ptrfield",
            expected_stdout: "A\n", 
        },
        CorpusCase {
            name: "struct_byval_chain",
            expected_stdout: "A\n", 
        },
        CorpusCase {
            name: "struct_init_list",
            expected_stdout: "A\n", 
        },
        
        CorpusCase {
            name: "struct_indirect_call",
            expected_stdout: "A\n", 
        },
        CorpusCase {
            name: "struct_indirect_sret",
            expected_stdout: "A\n", 
        },
        CorpusCase {
            name: "struct_ternary",
            expected_stdout: "A\n", 
        },
        CorpusCase {
            name: "struct_nested",
            expected_stdout: "A\n", 
        },
        CorpusCase {
            name: "struct_array_field",
            expected_stdout: "A\n", 
        },
        CorpusCase {
            name: "struct_designated_init",
            expected_stdout: "A\n", 
        },
        CorpusCase {
            name: "struct_designated_init_outoforder",
            expected_stdout: "A\n", 
        },
        CorpusCase {
            name: "struct_indirect_both",
            expected_stdout: "A\n", 
        },
        CorpusCase {
            name: "fnptr_struct_field_call",
            expected_stdout: "A\n", 
        },
        CorpusCase {
            name: "global_fnptr_init",
            expected_stdout: "A\n", 
        },
        CorpusCase {
            name: "struct_nested_3level",
            expected_stdout: "A\n", 
        },
        CorpusCase {
            name: "struct_designated_init_skip",
            expected_stdout: "A\n", 
        },
        CorpusCase {
            name: "struct_fnptr_field_byval",
            expected_stdout: "A\n", 
        },
        CorpusCase {
            name: "struct_return_in_expr",
            expected_stdout: "A\n", 
        },
        
        CorpusCase {
            name: "ptr_arith_scale_int",
            expected_stdout: "I\n",
        },
        CorpusCase {
            name: "ptr_arith_scale_char",
            expected_stdout: "C\n",
        },
        CorpusCase {
            name: "ptr_arith_scale_struct",
            expected_stdout: "S\n",
        },
        CorpusCase {
            name: "ptr_arith_cast_chain",
            expected_stdout: "X\n",
        },
        
        CorpusCase {
            name: "init_list_infer_size",
            expected_stdout: "N\n",
        },
        CorpusCase {
            name: "init_list_zero_pad",
            expected_stdout: "Z\n",
        },
        CorpusCase {
            name: "init_list_nested_struct",
            expected_stdout: "L\n",
        },
        CorpusCase {
            name: "init_list_struct_array_field",
            expected_stdout: "V\n",
        },
        CorpusCase {
            name: "init_list_char_pad",
            expected_stdout: "P\n",
        },
        
        CorpusCase {
            name: "static_local_persist",
            expected_stdout: "T\n",
        },
        CorpusCase {
            name: "sizeof_static_local",
            expected_stdout: "W\n",
        },
        
        CorpusCase {
            name: "multifile_header_test",
            expected_stdout: "H\n",
        },
        
        CorpusCase {
            name: "stddef_test",
            expected_stdout: "D\n",
        },
        
        CorpusCase {
            name: "addr_of_arr_elem",
            expected_stdout: "A\n",
        },
        
        CorpusCase {
            name: "addr_of_ptr_var",
            expected_stdout: "A\n",
        },
        
        CorpusCase {
            name: "union_basic",
            expected_stdout: "A\n",
        },
        CorpusCase {
            name: "union_designated_init",
            expected_stdout: "A\n",
        },
        CorpusCase {
            name: "union_in_struct",
            expected_stdout: "A\n",
        },
        CorpusCase {
            name: "union_ptr_access",
            expected_stdout: "A\n",
        },
        CorpusCase {
            name: "union_copy",
            expected_stdout: "A\n",
        },
        CorpusCase {
            name: "union_array",
            expected_stdout: "A\n",
        },
        CorpusCase {
            name: "union_global_init",
            expected_stdout: "A\n",
        },
        
        CorpusCase {
            name: "union_anon_basic",
            expected_stdout: "A\n",
        },
        CorpusCase {
            name: "union_anon_struct",
            expected_stdout: "A\n",
        },
        
        CorpusCase {
            name: "global_struct_strlit",
            expected_stdout: "A\n",
        },
        CorpusCase {
            name: "global_struct_fnptr",
            expected_stdout: "HB\n",
        },
        CorpusCase {
            name: "goto_forward",
            expected_stdout: "0\n",
        },
        CorpusCase {
            name: "goto_backward_loop",
            expected_stdout: "5\n",
        },
        CorpusCase {
            name: "goto_in_if",
            expected_stdout: "yes\n",
        },
        CorpusCase {
            name: "goto_nested_blocks",
            expected_stdout: "found\n",
        },
        CorpusCase {
            name: "setjmp_basic",
            expected_stdout: "ok: 5\ncaught: 1\n",
        },
        CorpusCase {
            name: "setjmp_deep_call",
            expected_stdout: "deep: 42\n",
        },
        CorpusCase {
            name: "setjmp_zero_becomes_one",
            expected_stdout: "1\n",
        },
        
        CorpusCase {
            name: "realloc_canonical",
            expected_stdout: "OK\n",
        },
        CorpusCase {
            name: "memmove_test",
            expected_stdout: "OK\n",
        },
        
        CorpusCase {
            name: "atof_ftoa_test",
            expected_stdout: "OK\n",
        },
        
        CorpusCase {
            name: "utoa_test",
            expected_stdout: "OK\n",
        },
        
        CorpusCase {
            name: "fixedpoint_math_test",
            expected_stdout: "OK\n",
        },
        CorpusCase {
            name: "float_basic",
            expected_stdout: "4\n42\n1\n0\n1\n-1\n3\n2\nOK\n",
        },
    ]
}

#[test]
fn corpus_examples_compile_to_asm() {
    let root = workspace_root();
    let corpus_dir = root.join("examples/corpus");

    for name in corpus_sources() {
        let dir = temp_dir(&format!("tpcpu_corpus_{}", name));
        let asm = dir.join(format!("{}.t", name));
        let source = corpus_dir.join(format!("{}.c", name));

        assert!(
            source.exists(),
            "missing corpus source {}",
            source.display()
        );
        compile_to_asm(&source, &asm, "minimal");
        assert!(asm.exists(), "missing ASM output for {}", name);
    }
}

#[test]
fn reference_examples_compile_assemble_and_run() {
    let root = workspace_root();
    let corpus_dir = root.join("examples/corpus");

    for case in e2e_examples() {
        let dir = temp_dir(&format!("tpcpu_corpus_{}", case.name));
        let asm = dir.join(format!("{}.t", case.name));
        let source = corpus_dir.join(format!("{}.c", case.name));

        assert!(
            source.exists(),
            "missing corpus source {}",
            source.display()
        );
        compile_to_asm(&source, &asm, "minimal");
        let stdout = assemble_and_run(&asm);
        assert_eq!(
            stdout, case.expected_stdout,
            "stdout mismatch for {}",
            case.name
        );
    }
}

fn compile_multi_to_asm(sources: &[&Path], output: &Path, runtime: &str) {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_tpcpu-cc"));
    cmd.args(["--emit", "asm", "--runtime", runtime]);
    for source in sources {
        cmd.arg(source.to_str().unwrap());
    }
    cmd.args(["--output", output.to_str().unwrap()]);
    let compile = cmd.output().expect("run tpcpu-cc multi");
    assert!(
        compile.status.success(),
        "compiler failed for multi-file\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&compile.stdout),
        String::from_utf8_lossy(&compile.stderr)
    );
}

fn compile_multi_expect_fail(sources: &[&Path], runtime: &str) -> String {
    let dir = temp_dir("tpcpu_multi_fail");
    let output = dir.join("out.t");
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_tpcpu-cc"));
    cmd.args(["--emit", "asm", "--runtime", runtime]);
    for source in sources {
        cmd.arg(source.to_str().unwrap());
    }
    cmd.args(["--output", output.to_str().unwrap()]);
    let compile = cmd.output().expect("run tpcpu-cc multi");
    assert!(
        !compile.status.success(),
        "compiler should have failed for multi-file conflict but succeeded"
    );
    String::from_utf8_lossy(&compile.stderr).to_string()
}

#[test]
fn multifile_sort_compiles_assembles_and_runs() {
    let root = workspace_root();
    let corpus = root.join("examples/corpus");
    let lib = corpus.join("multifile_sort_lib.c");
    let main_file = corpus.join("multifile_sort_main.c");

    let dir = temp_dir("tpcpu_multifile_sort");
    let asm = dir.join("multifile_sort.t");
    compile_multi_to_asm(&[&lib, &main_file], &asm, "minimal");
    let stdout = assemble_and_run(&asm);
    assert_eq!(stdout, "0123456789\n", "multi-file sort output mismatch");
}

#[test]
fn multifile_struct_conflict_detected() {
    let root = workspace_root();
    let corpus = root.join("examples/corpus");
    let a = corpus.join("multifile_struct_conflict_a.c");
    let b = corpus.join("multifile_struct_conflict_b.c");
    let stderr = compile_multi_expect_fail(&[&a, &b], "none");
    assert!(
        stderr.contains("Point"),
        "should mention 'Point', got: {}",
        stderr
    );
}

#[test]
fn multifile_duplicate_function_detected() {
    let root = workspace_root();
    let corpus = root.join("examples/corpus");
    let a = corpus.join("multifile_dup_func_a.c");
    let b = corpus.join("multifile_dup_func_b.c");
    let stderr = compile_multi_expect_fail(&[&a, &b], "none");
    assert!(
        stderr.contains("foo"),
        "should mention 'foo', got: {}",
        stderr
    );
}

#[test]
fn multifile_duplicate_main_detected() {
    let root = workspace_root();
    let corpus = root.join("examples/corpus");
    let a = corpus.join("multifile_dup_main_a.c");
    let b = corpus.join("multifile_dup_main_b.c");
    let stderr = compile_multi_expect_fail(&[&a, &b], "none");
    assert!(
        stderr.contains("main"),
        "should mention 'main', got: {}",
        stderr
    );
}

#[test]
fn libc_stdio_test() {
    let root = workspace_root();
    let malloc_c = root.join("libc/malloc.c");
    let stdio_c = root.join("libc/stdio.c");
    let test_c = root.join("examples/corpus/stdio_test.c");
    assert!(malloc_c.exists(), "missing libc/malloc.c");
    assert!(stdio_c.exists(), "missing libc/stdio.c");
    assert!(test_c.exists(), "missing stdio_test.c");

    let dir = temp_dir("tpcpu_libc_stdio");
    let asm = dir.join("stdio_test.t");
    compile_multi_to_asm(&[&malloc_c, &stdio_c, &test_c], &asm, "minimal");
    let stdout = assemble_and_run(&asm);
    assert_eq!(
        stdout, "Hi\n!OKYZI\n",
        "stdio_test: expected puts+fputc+fputs+fwrite+checks"
    );
}

#[test]
fn libc_stdlib_test() {
    let root = workspace_root();
    let malloc_c = root.join("libc/malloc.c");
    let stdlib_c = root.join("libc/stdlib.c");
    let test_c = root.join("examples/corpus/stdlib_test.c");
    assert!(malloc_c.exists(), "missing libc/malloc.c");
    assert!(stdlib_c.exists(), "missing libc/stdlib.c");
    assert!(test_c.exists(), "missing stdlib_test.c");

    let dir = temp_dir("tpcpu_libc_stdlib");
    let asm = dir.join("stdlib_test.t");
    compile_multi_to_asm(&[&malloc_c, &stdlib_c, &test_c], &asm, "minimal");
    let stdout = assemble_and_run(&asm);
    assert_eq!(stdout, "L\n", "stdlib_test output mismatch");
}

#[test]
fn libc_string_ext_test() {
    let root = workspace_root();
    let malloc_c = root.join("libc/malloc.c");
    let string_c = root.join("libc/string.c");
    let test_c = root.join("examples/corpus/string_ext_test.c");
    assert!(malloc_c.exists(), "missing libc/malloc.c");
    assert!(string_c.exists(), "missing libc/string.c");
    assert!(test_c.exists(), "missing string_ext_test.c");

    let dir = temp_dir("tpcpu_libc_string");
    let asm = dir.join("string_ext_test.t");
    
    compile_multi_to_asm(&[&malloc_c, &string_c, &test_c], &asm, "minimal");
    let stdout = assemble_and_run(&asm);
    assert_eq!(stdout, "S\n", "string_ext_test output mismatch");
}

#[test]
fn libc_ctype_test() {
    let root = workspace_root();
    let ctype_c = root.join("libc/ctype.c");
    let test_c = root.join("examples/corpus/ctype_test.c");
    assert!(ctype_c.exists(), "missing libc/ctype.c");
    assert!(test_c.exists(), "missing ctype_test.c");

    let dir = temp_dir("tpcpu_libc_ctype");
    let asm = dir.join("ctype_test.t");
    compile_multi_to_asm(&[&ctype_c, &test_c], &asm, "minimal");
    let stdout = assemble_and_run(&asm);
    assert_eq!(stdout, "Y\n", "ctype_test output mismatch");
}
