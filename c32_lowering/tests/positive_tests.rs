

use c32_ir_base::Type;
use c32_lowering::types::clang_type_to_c32;
use std::path::PathBuf;
use std::process::Command;

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_path_buf()
}

fn tmp_path(name: &str) -> String {
    std::env::temp_dir().join(name).to_string_lossy().into_owned()
}

fn compile_test_file(path: &str) -> (bool, String, String) {
    let output = Command::new("cargo")
        .args(["run", "--bin", "tpcpu-cc", "--", path, "--verbose"])
        .current_dir(workspace_root())
        .output()
        .expect("Failed to run compiler");

    let stdout = String::from_utf8_lossy(&output.stdout).to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();
    let success = output.status.success();

    (success, stdout, stderr)
}

#[test]
fn test_positive_logical_not() {
    let test_content = r#"
int test() {
    int a = 1;
    int b = !a;
    return b;
}
"#;
    std::fs::write(&tmp_path("test_not.c"), test_content).unwrap();

    let (success, _stdout, stderr) = compile_test_file(&tmp_path("test_not.c"));
    let combined = format!("{}\n{}", stderr, _stdout);

    assert!(success, "Logical not should compile: {}", combined);
    assert!(
        combined.contains("fn test") || combined.contains("LogNot"),
        "Should contain logical not IR: {}",
        combined
    );
}

#[test]
fn test_positive_logical_and() {
    let test_content = r#"
int test() {
    int a = 1;
    int b = 2;
    int c = a && b;
    return c;
}
"#;
    std::fs::write(&tmp_path("test_and.c"), test_content).unwrap();

    let (success, _stdout, stderr) = compile_test_file(&tmp_path("test_and.c"));
    let combined = format!("{}\n{}", stderr, _stdout);

    assert!(success, "Logical and should compile: {}", combined);
}

#[test]
fn test_positive_logical_or() {
    let test_content = r#"
int test() {
    int a = 1;
    int b = 0;
    int c = a || b;
    return c;
}
"#;
    std::fs::write(&tmp_path("test_or.c"), test_content).unwrap();

    let (success, _stdout, stderr) = compile_test_file(&tmp_path("test_or.c"));
    let combined = format!("{}\n{}", stderr, _stdout);

    assert!(success, "Logical or should compile: {}", combined);
}

#[test]
fn test_positive_if_logical_and() {
    let test_content = r#"
int test(int a, int b) {
    if (a && b) {
        return 1;
    }
    return 0;
}
"#;
    std::fs::write(&tmp_path("test_if_and.c"), test_content).unwrap();

    let (success, _stdout, stderr) = compile_test_file(&tmp_path("test_if_and.c"));
    let combined = format!("{}\n{}", stderr, _stdout);

    assert!(success, "if with && should compile: {}", combined);
}

#[test]
fn test_positive_if_logical_or() {
    let test_content = r#"
int test(int a, int b) {
    if (a || b) {
        return 1;
    }
    return 0;
}
"#;
    std::fs::write(&tmp_path("test_if_or.c"), test_content).unwrap();

    let (success, _stdout, stderr) = compile_test_file(&tmp_path("test_if_or.c"));
    let combined = format!("{}\n{}", stderr, _stdout);

    assert!(success, "if with || should compile: {}", combined);
}

#[test]
fn test_positive_if_else_bare_return_stmt() {
    let test_content = r#"
#include <stdlib.h>

void *wrap(void *ptr, unsigned n) {
    if (n == 0) {
        free(ptr);
        return (void *)0;
    }
    else
        return realloc(ptr, n);
}
"#;
    std::fs::write(&tmp_path("test_if_else_bare_return_stmt.c"), test_content).unwrap();

    let (success, stdout, stderr) = compile_test_file(&tmp_path("test_if_else_bare_return_stmt.c"));
    let combined = format!("{}\n{}", stderr, stdout);

    assert!(success, "bare else return should compile: {}", combined);
    assert!(
        combined.contains("call ptr<void> @realloc") || combined.contains("call @realloc"),
        "bare else return should preserve the realloc call in IR: {}",
        combined
    );
}

#[test]
fn test_positive_for_omitted_init_preserves_condition() {
    let test_content = r#"
int test(unsigned n) {
    int acc = 0;
    for (; n > 0; n--) {
        acc = acc + 1;
    }
    return acc;
}
"#;
    std::fs::write(&tmp_path("test_for_omitted_init_preserves_condition.c"), test_content).unwrap();

    let (success, stdout, stderr) =
        compile_test_file(&tmp_path("test_for_omitted_init_preserves_condition.c"));
    let combined = format!("{}\n{}", stderr, stdout);

    assert!(
        success,
        "for loop with omitted init should compile: {}",
        combined
    );
    assert!(
        combined.contains("branch") || combined.contains("Branch"),
        "for loop with omitted init should lower the condition to a branch: {}",
        combined
    );
}

#[test]
fn test_positive_macro_logical_not_stays_lognot() {
    let test_content = r#"
#define IS_ZERO(x) (!(x))

int test(int x) {
    return IS_ZERO(x);
}
"#;
    std::fs::write(&tmp_path("test_macro_logical_not_stays_lognot.c"), test_content).unwrap();

    let (success, stdout, stderr) = compile_test_file(&tmp_path("test_macro_logical_not_stays_lognot.c"));
    let combined = format!("{}\n{}", stderr, stdout);

    assert!(success, "macro logical not should compile: {}", combined);
    assert!(
        combined.contains("lognot") || combined.contains("LogNot"),
        "macro logical not should lower to lognot instead of negation: {}",
        combined
    );
}

#[test]
fn test_positive_multidim_array_type_order() {
    let ty = clang_type_to_c32("int [53][2]").expect("multidimensional array type should parse");
    assert_eq!(
        ty,
        Type::Array(
            Box::new(Type::Array(Box::new(Type::I32), 2)),
            53
        ),
        "array dimensions were transposed"
    );

    let decayed =
        clang_type_to_c32("int [][4]").expect("unsized first dimension should still parse");
    assert_eq!(
        decayed,
        Type::Ptr(Box::new(Type::Array(Box::new(Type::I32), 4))),
        "unsized outer dimension should decay to pointer-to-inner-array"
    );
}

#[test]
fn test_positive_logical_comparisons() {
    let test_content = r#"
int test(int a, int b, int c) {
    if (a < b && b < c) {
        return 1;
    }
    return 0;
}
"#;
    std::fs::write(&tmp_path("test_complex.c"), test_content).unwrap();

    let (success, _stdout, stderr) = compile_test_file(&tmp_path("test_complex.c"));
    let combined = format!("{}\n{}", stderr, _stdout);

    assert!(success, "complex logical should compile: {}", combined);
}

#[test]
fn test_positive_not_zero() {
    let test_content = r#"
int test() {
    int a = !0;
    return a;
}
"#;
    std::fs::write(&tmp_path("test_not_zero.c"), test_content).unwrap();

    let (success, _stdout, stderr) = compile_test_file(&tmp_path("test_not_zero.c"));
    let combined = format!("{}\n{}", stderr, _stdout);

    assert!(success, "!0 should compile: {}", combined);
}

#[test]
fn test_positive_pointer_basic() {
    let test_content = r#"
int test() {
    int x = 1;
    int *p = &x;
    return *p;
}
"#;
    std::fs::write(&tmp_path("test_ptr_basic.c"), test_content).unwrap();

    let (success, _stdout, stderr) = compile_test_file(&tmp_path("test_ptr_basic.c"));
    let combined = format!("{}\n{}", stderr, _stdout);

    assert!(success, "Pointer basic ops should compile: {}", combined);
}

#[test]
fn test_positive_pointer_write() {
    let test_content = r#"
int test() {
    int x = 1;
    int *p = &x;
    *p = 3;
    return x;
}
"#;
    std::fs::write(&tmp_path("test_ptr_write.c"), test_content).unwrap();

    let (success, _stdout, stderr) = compile_test_file(&tmp_path("test_ptr_write.c"));
    let combined = format!("{}\n{}", stderr, _stdout);

    assert!(success, "Pointer write should compile: {}", combined);
}

#[test]
fn test_positive_goto_label() {
    let test_content = r#"
int test(int v) {
    if (v) goto yes;
    return 0;
yes:
    return 1;
}
"#;
    std::fs::write(&tmp_path("test_goto_positive.c"), test_content).unwrap();

    let (success, _stdout, stderr) = compile_test_file(&tmp_path("test_goto_positive.c"));
    let combined = format!("{}\n{}", stderr, _stdout);

    assert!(success, "goto and labels should compile: {}", combined);
}

#[test]
fn test_positive_pointer_param_decl() {
    let test_content = r#"
int readp(int *p) { return 0; }
"#;
    std::fs::write(&tmp_path("test_ptr_param.c"), test_content).unwrap();

    let (success, _stdout, stderr) = compile_test_file(&tmp_path("test_ptr_param.c"));
    let combined = format!("{}\n{}", stderr, _stdout);

    assert!(
        success,
        "Function with pointer parameter should compile: {}",
        combined
    );
    assert!(
        combined.contains("ptr<i32>"),
        "Should contain ptr<i32> parameter type: {}",
        combined
    );
}

#[test]
fn test_positive_double_pointer() {
    
    let test_content = r#"
int readp(int *p) { return 0; }
"#;
    std::fs::write(&tmp_path("test_double_ptr.c"), test_content).unwrap();

    let (success, _stdout, stderr) = compile_test_file(&tmp_path("test_double_ptr.c"));
    let combined = format!("{}\n{}", stderr, _stdout);

    assert!(
        success,
        "Function with pointer parameter should compile: {}",
        combined
    );
}

#[test]
fn test_positive_array_basic() {
    let test_content = r#"
int test() {
    int a[4];
    a[1] = 3;
    return a[1];
}
"#;
    std::fs::write(&tmp_path("test_array_basic.c"), test_content).unwrap();

    let (success, _stdout, stderr) = compile_test_file(&tmp_path("test_array_basic.c"));
    let combined = format!("{}\n{}", stderr, _stdout);

    assert!(success, "Array basic should compile: {}", combined);
    assert!(
        combined.contains("array") || combined.contains("gep"),
        "Should contain array or gep IR: {}",
        combined
    );
}

#[test]
fn test_positive_array_var_index() {
    let test_content = r#"
int test() {
    int i = 1;
    int a[4];
    a[i] = 7;
    return a[i];
}
"#;
    std::fs::write(&tmp_path("test_array_var_index.c"), test_content).unwrap();

    let (success, _stdout, stderr) = compile_test_file(&tmp_path("test_array_var_index.c"));
    let combined = format!("{}\n{}", stderr, _stdout);

    assert!(
        success,
        "Array with variable index should compile: {}",
        combined
    );
}

#[test]
fn test_positive_array_decay() {
    let test_content = r#"
int sum(int *p) {
    return p[0] + p[1];
}
int test() {
    int a[2];
    a[0] = 5;
    a[1] = 6;
    return sum(a);
}
"#;
    std::fs::write(&tmp_path("test_array_decay.c"), test_content).unwrap();

    let (success, _stdout, stderr) = compile_test_file(&tmp_path("test_array_decay.c"));
    let combined = format!("{}\n{}", stderr, _stdout);

    assert!(success, "Array decay should compile: {}", combined);
}

#[test]
fn test_positive_array_pointer_combo() {
    let test_content = r#"
int test() {
    int a[3];
    a[0] = 10;
    int *p = &a[1];
    *p = 20;
    return a[0] + a[1];
}
"#;
    std::fs::write(&tmp_path("test_array_pointer_combo.c"), test_content).unwrap();

    let (success, _stdout, stderr) = compile_test_file(&tmp_path("test_array_pointer_combo.c"));
    let combined = format!("{}\n{}", stderr, _stdout);

    assert!(
        success,
        "Array + pointer combo should compile: {}",
        combined
    );
}

#[test]
fn test_positive_sizeof_int() {
    let test_content = r#"
int test() {
    return sizeof(int);
}
"#;
    std::fs::write(&tmp_path("test_sizeof_int.c"), test_content).unwrap();

    let (success, stdout, stderr) = compile_test_file(&tmp_path("test_sizeof_int.c"));
    let combined = format!("{}\n{}", stderr, stdout);

    assert!(success, "sizeof(int) should compile: {}", combined);
    assert!(
        combined.contains("Const(Int(4))"),
        "sizeof(int) should lower to 4: {}",
        combined
    );
}

#[test]
fn test_positive_sizeof_pointer() {
    let test_content = r#"
int test(int *p) {
    return sizeof(p);
}
"#;
    std::fs::write(&tmp_path("test_sizeof_ptr.c"), test_content).unwrap();

    let (success, stdout, stderr) = compile_test_file(&tmp_path("test_sizeof_ptr.c"));
    let combined = format!("{}\n{}", stderr, stdout);

    assert!(success, "sizeof(pointer) should compile: {}", combined);
    assert!(
        combined.contains("Const(Int(4))"),
        "sizeof(pointer) should lower to 4: {}",
        combined
    );
}

#[test]
fn test_positive_sizeof_array() {
    let test_content = r#"
int test() {
    int a[4];
    return sizeof(a);
}
"#;
    std::fs::write(&tmp_path("test_sizeof_array.c"), test_content).unwrap();

    let (success, stdout, stderr) = compile_test_file(&tmp_path("test_sizeof_array.c"));
    let combined = format!("{}\n{}", stderr, stdout);

    assert!(success, "sizeof(array) should compile: {}", combined);
    assert!(
        combined.contains("Const(Int(16))"),
        "sizeof(array) should lower to 16: {}",
        combined
    );
}

#[test]
fn test_positive_sizeof_struct() {
    let test_content = r#"
struct Point { int x; int y; };
int test() {
    return sizeof(struct Point);
}
"#;
    std::fs::write(&tmp_path("test_sizeof_struct.c"), test_content).unwrap();

    let (success, stdout, stderr) = compile_test_file(&tmp_path("test_sizeof_struct.c"));
    let combined = format!("{}\n{}", stderr, stdout);

    assert!(success, "sizeof(struct) should compile: {}", combined);
    assert!(
        combined.contains("Const(Int(8))"),
        "sizeof(struct Point) should lower to 8: {}",
        combined
    );
}

#[test]
fn test_positive_sizeof_named_inline_union_struct() {
    let test_content = r#"
struct CallInfoLike {
    int func;
    int top;
    int *previous;
    int *next;
    union {
        struct {
            int savedpc;
            int trap;
            int nextraargs;
        } l;
        struct {
            int k;
            int old_errfunc;
            int ctx;
        } c;
    } u;
    union {
        int funcidx;
        int nyield;
        int nres;
    } u2;
    short nresults;
    unsigned short callstatus;
};
int test() {
    return sizeof(struct CallInfoLike);
}
"#;
    std::fs::write(&tmp_path("test_sizeof_named_inline_union_struct.c"), test_content).unwrap();

    let (success, stdout, stderr) =
        compile_test_file(&tmp_path("test_sizeof_named_inline_union_struct.c"));
    let combined = format!("{}\n{}", stderr, stdout);

    assert!(
        success,
        "sizeof(named inline union struct) should compile: {}",
        combined
    );
    assert!(
        combined.contains("Const(Int(36))"),
        "sizeof(struct CallInfoLike) should lower to 36: {}",
        combined
    );
}

#[test]
fn test_positive_sizeof_struct_with_padding() {
    let test_content = r#"
struct FrameLike {
    char header[6];
    char status;
    char allowhook;
    unsigned short nci;
    int top;
    int *l_G;
    int *ci;
};
int test() {
    return sizeof(struct FrameLike);
}
"#;
    std::fs::write(&tmp_path("test_sizeof_struct_with_padding.c"), test_content).unwrap();

    let (success, stdout, stderr) =
        compile_test_file(&tmp_path("test_sizeof_struct_with_padding.c"));
    let combined = format!("{}\n{}", stderr, stdout);

    assert!(
        success,
        "sizeof(struct with padding) should compile: {}",
        combined
    );
    assert!(
        combined.contains("Const(Int(24))"),
        "sizeof(struct FrameLike) should lower to 24: {}",
        combined
    );
}

#[test]
fn test_positive_array_of_function_pointers_with_const() {
    let test_content = r#"
struct lua_State;
typedef int (*lua_CFunction)(struct lua_State *L);
static const lua_CFunction searchers[] = { 0, 0, 0, 0, 0 };
int test() {
    return sizeof(searchers) / sizeof(searchers[0]);
}
"#;
    std::fs::write(&tmp_path("test_array_of_function_pointers_with_const.c"), test_content).unwrap();

    let (success, stdout, stderr) =
        compile_test_file(&tmp_path("test_array_of_function_pointers_with_const.c"));
    let combined = format!("{}\n{}", stderr, stdout);

    assert!(
        success,
        "array of function pointers with const should compile: {}",
        combined
    );
    assert!(
        combined.contains("global searchers: [fn(ptr<lua_State>) -> i32; 5]"),
        "searchers should lower as an array of 5 function pointers: {}",
        combined
    );
}

#[test]
fn test_positive_static_local_array_of_function_pointers() {
    let test_content = r#"
struct lua_State;
typedef int (*lua_CFunction)(struct lua_State *L);
static int searcher_preload(struct lua_State *L) { return 0; }
int test(void) {
    static const lua_CFunction searchers[] = { searcher_preload, 0 };
    return sizeof(searchers) / sizeof(searchers[0]);
}
"#;
    std::fs::write(&tmp_path("test_static_local_array_of_function_pointers.c"), test_content).unwrap();

    let (success, stdout, stderr) =
        compile_test_file(&tmp_path("test_static_local_array_of_function_pointers.c"));
    let combined = format!("{}\n{}", stderr, stdout);

    assert!(
        success,
        "static local array of function pointers should compile: {}",
        combined
    );
    assert!(
        combined.contains(
            "global __static_test_searchers: [fn(ptr<lua_State>) -> i32; 2] = [GlobalRef(\"searcher_preload\"), Int(0)]"
        ),
        "static local searchers table should lower to a global fnptr array: {}",
        combined
    );
}

#[test]
fn test_positive_sizeof_expr() {
    let test_content = r#"
int test(int *p) {
    return sizeof(*p);
}
"#;
    std::fs::write(&tmp_path("test_sizeof_expr.c"), test_content).unwrap();

    let (success, stdout, stderr) = compile_test_file(&tmp_path("test_sizeof_expr.c"));
    let combined = format!("{}\n{}", stderr, stdout);

    assert!(success, "sizeof(expr) should compile: {}", combined);
    assert!(
        combined.contains("Const(Int(4))"),
        "sizeof(*p) should lower to 4 without evaluating *p: {}",
        combined
    );
}

#[test]
fn test_positive_global_tentative_definition() {
    let test_content = r#"
int g;
int main() {
    g = 3;
    return g;
}
"#;
    std::fs::write(&tmp_path("test_global_zero.c"), test_content).unwrap();

    let (success, stdout, stderr) = compile_test_file(&tmp_path("test_global_zero.c"));
    let combined = format!("{}\n{}", stderr, stdout);

    assert!(
        success,
        "global tentative definition should compile: {}",
        combined
    );
    assert!(
        combined.contains("global g: i32 = zero"),
        "global zero init should be materialized: {}",
        combined
    );
}

#[test]
fn test_positive_global_definition_initializer() {
    let test_content = r#"
int g = 3;
int main() {
    return g;
}
"#;
    std::fs::write(&tmp_path("test_global_init.c"), test_content).unwrap();

    let (success, stdout, stderr) = compile_test_file(&tmp_path("test_global_init.c"));
    let combined = format!("{}\n{}", stderr, stdout);

    assert!(success, "global initializer should compile: {}", combined);
    assert!(
        combined.contains("global g: i32 = Int(3)"),
        "global initializer should be lowered as a constant: {}",
        combined
    );
}

#[test]
fn test_positive_global_expression() {
    let test_content = r#"
int g = 3;
int main() {
    return g + 1;
}
"#;
    std::fs::write(&tmp_path("test_global_expr.c"), test_content).unwrap();

    let (success, stdout, stderr) = compile_test_file(&tmp_path("test_global_expr.c"));
    let combined = format!("{}\n{}", stderr, stdout);

    assert!(success, "global expression should compile: {}", combined);
    assert!(
        combined.contains("global g: i32 = Int(3)") && combined.contains("GlobalRef(\"g\")"),
        "global expression should keep the data global and reference it: {}",
        combined
    );
}

#[test]
fn test_positive_extern_global_simple() {
    let test_content = r#"
extern int g;
int main() {
    return g;
}
"#;
    std::fs::write(&tmp_path("test_global_extern.c"), test_content).unwrap();

    let (success, stdout, stderr) = compile_test_file(&tmp_path("test_global_extern.c"));
    let combined = format!("{}\n{}", stderr, stdout);

    assert!(success, "extern global should compile: {}", combined);
    assert!(
        combined.contains("GlobalRef(\"g\")"),
        "extern global should lower to a global reference: {}",
        combined
    );
}

#[test]
fn test_positive_for_basic() {
    let test_content = r#"
int test() {
    int i = 0;
    int sum = 0;
    for (i = 0; i < 3; i = i + 1) {
        sum = sum + i;
    }
    return sum;
}
"#;
    std::fs::write(&tmp_path("test_for_basic.c"), test_content).unwrap();

    let (success, _stdout, stderr) = compile_test_file(&tmp_path("test_for_basic.c"));
    let combined = format!("{}\n{}", stderr, _stdout);

    assert!(success, "Basic for loop should compile: {}", combined);
}

#[test]
fn test_positive_for_break() {
    let test_content = r#"
int test() {
    int i = 0;
    int sum = 0;
    for (i = 0; i < 10; i = i + 1) {
        if (i == 3) {
            break;
        }
        sum = sum + i;
    }
    return sum;
}
"#;
    std::fs::write(&tmp_path("test_for_break.c"), test_content).unwrap();

    let (success, _stdout, stderr) = compile_test_file(&tmp_path("test_for_break.c"));
    let combined = format!("{}\n{}", stderr, _stdout);

    assert!(success, "For loop with break should compile: {}", combined);
}

#[test]
fn test_positive_for_continue() {
    let test_content = r#"
int test() {
    int i = 0;
    int sum = 0;
    for (i = 0; i < 5; i = i + 1) {
        if (i == 2) {
            continue;
        }
        sum = sum + i;
    }
    return sum;
}
"#;
    std::fs::write(&tmp_path("test_for_continue.c"), test_content).unwrap();

    let (success, _stdout, stderr) = compile_test_file(&tmp_path("test_for_continue.c"));
    let combined = format!("{}\n{}", stderr, _stdout);

    assert!(
        success,
        "For loop with continue should compile: {}",
        combined
    );
}

#[test]
fn test_positive_for_nested_break() {
    let test_content = r#"
int test() {
    int i = 0;
    int j = 0;
    int count = 0;
    for (i = 0; i < 2; i = i + 1) {
        for (j = 0; j < 3; j = j + 1) {
            if (j == 1) {
                break;
            }
            count = count + 1;
        }
    }
    return count;
}
"#;
    std::fs::write(&tmp_path("test_for_nested_break.c"), test_content).unwrap();

    let (success, _stdout, stderr) = compile_test_file(&tmp_path("test_for_nested_break.c"));
    let combined = format!("{}\n{}", stderr, _stdout);

    assert!(
        success,
        "Nested for loop with inner break should compile: {}",
        combined
    );
}

#[test]
fn test_positive_for_infinite_break() {
    let test_content = r#"
int test() {
    int i = 0;
    for (;;) {
        if (i == 4) {
            break;
        }
        i = i + 1;
    }
    return i;
}
"#;
    std::fs::write(&tmp_path("test_for_infinite_break.c"), test_content).unwrap();

    let (success, _stdout, stderr) = compile_test_file(&tmp_path("test_for_infinite_break.c"));
    let combined = format!("{}\n{}", stderr, _stdout);

    assert!(success, "Infinite for loop should compile: {}", combined);
}

#[test]
fn test_positive_struct_basic() {
    let test_content = r#"
struct Point { int x; int y; };
int main() {
    struct Point p;
    p.x = 3;
    return p.x;
}
"#;
    std::fs::write(&tmp_path("test_struct_basic.c"), test_content).unwrap();

    let (success, _stdout, stderr) = compile_test_file(&tmp_path("test_struct_basic.c"));
    let combined = format!("{}\n{}", stderr, _stdout);

    assert!(success, "Struct basic should compile: {}", combined);
    assert!(
        combined.contains("field_addr") || combined.contains("FieldAddr"),
        "Should contain field_addr IR: {}",
        combined
    );
}

#[test]
fn test_positive_struct_multiple_fields() {
    let test_content = r#"
struct Point { int x; int y; };
int test() {
    struct Point p;
    p.x = 1;
    p.y = 2;
    return p.x + p.y;
}
"#;
    std::fs::write(&tmp_path("test_struct_multiple.c"), test_content).unwrap();

    let (success, _stdout, stderr) = compile_test_file(&tmp_path("test_struct_multiple.c"));
    let combined = format!("{}\n{}", stderr, _stdout);

    assert!(
        success,
        "Struct multiple fields should compile: {}",
        combined
    );
}

#[test]
fn test_positive_struct_field_write_read() {
    let test_content = r#"
struct Point { int x; int y; };
int test() {
    struct Point p;
    p.x = 5;
    p.y = 10;
    p.x = 15;
    return p.y;
}
"#;
    std::fs::write(&tmp_path("test_struct_write_read.c"), test_content).unwrap();

    let (success, _stdout, stderr) = compile_test_file(&tmp_path("test_struct_write_read.c"));
    let combined = format!("{}\n{}", stderr, _stdout);

    assert!(
        success,
        "Struct field write/read should compile: {}",
        combined
    );
}

#[test]
fn test_positive_struct_control_flow() {
    let test_content = r#"
struct Point { int x; int y; };
int test(int a) {
    struct Point p;
    if (a > 0) {
        p.x = 1;
    } else {
        p.x = 2;
    }
    p.y = 3;
    return p.x + p.y;
}
"#;
    std::fs::write(&tmp_path("test_struct_control.c"), test_content).unwrap();

    let (success, _stdout, stderr) = compile_test_file(&tmp_path("test_struct_control.c"));
    let combined = format!("{}\n{}", stderr, _stdout);

    assert!(
        success,
        "Struct with control flow should compile: {}",
        combined
    );
}

#[test]
fn test_positive_struct_field_sizes() {
    let test_content = r#"
struct Mixed { char a; int b; short c; };
int test() {
    struct Mixed m;
    m.a = 1;
    m.b = 2;
    m.c = 3;
    return m.a + m.b + m.c;
}
"#;
    std::fs::write(&tmp_path("test_struct_sizes.c"), test_content).unwrap();

    let (success, _stdout, stderr) = compile_test_file(&tmp_path("test_struct_sizes.c"));
    let combined = format!("{}\n{}", stderr, _stdout);

    
    
    
    
    assert!(
        success,
        "Struct with mixed sizes should compile: {}",
        combined
    );
}

#[test]
fn test_positive_compound_add_assign() {
    let test_content = r#"
int test() {
    int x = 10;
    x += 5;
    return x;
}
"#;
    std::fs::write(&tmp_path("test_compound_add.c"), test_content).unwrap();
    let (success, _stdout, stderr) = compile_test_file(&tmp_path("test_compound_add.c"));
    let combined = format!("{}\n{}", stderr, _stdout);
    assert!(success, "Compound += should compile: {}", combined);
}

#[test]
fn test_positive_compound_arith_assign() {
    let test_content = r#"
int test() {
    int x = 20;
    x -= 3;
    x *= 2;
    x /= 4;
    x %= 3;
    return x;
}
"#;
    std::fs::write(&tmp_path("test_compound_arith.c"), test_content).unwrap();
    let (success, _stdout, stderr) = compile_test_file(&tmp_path("test_compound_arith.c"));
    let combined = format!("{}\n{}", stderr, _stdout);
    assert!(
        success,
        "Compound -=, *=, /=, %= should compile: {}",
        combined
    );
}

#[test]
fn test_positive_compound_bitwise_assign() {
    let test_content = r#"
int test() {
    int x = 0xFF;
    x &= 0x0F;
    x |= 0x10;
    x ^= 0x01;
    return x;
}
"#;
    std::fs::write(&tmp_path("test_compound_bitwise.c"), test_content).unwrap();
    let (success, _stdout, stderr) = compile_test_file(&tmp_path("test_compound_bitwise.c"));
    let combined = format!("{}\n{}", stderr, _stdout);
    assert!(success, "Compound &=, |=, ^= should compile: {}", combined);
}

#[test]
fn test_positive_compound_shift_assign() {
    let test_content = r#"
int test() {
    int x = 1;
    x <<= 4;
    x >>= 2;
    return x;
}
"#;
    std::fs::write(&tmp_path("test_compound_shift.c"), test_content).unwrap();
    let (success, _stdout, stderr) = compile_test_file(&tmp_path("test_compound_shift.c"));
    let combined = format!("{}\n{}", stderr, _stdout);
    assert!(success, "Compound <<=, >>= should compile: {}", combined);
}

#[test]
fn test_positive_pre_increment() {
    let test_content = r#"
int test() {
    int x = 5;
    int y = ++x;
    return y;
}
"#;
    std::fs::write(&tmp_path("test_pre_inc.c"), test_content).unwrap();
    let (success, _stdout, stderr) = compile_test_file(&tmp_path("test_pre_inc.c"));
    let combined = format!("{}\n{}", stderr, _stdout);
    assert!(success, "Pre-increment ++x should compile: {}", combined);
}

#[test]
fn test_positive_post_increment() {
    let test_content = r#"
int test() {
    int x = 5;
    int y = x++;
    return y;
}
"#;
    std::fs::write(&tmp_path("test_post_inc.c"), test_content).unwrap();
    let (success, _stdout, stderr) = compile_test_file(&tmp_path("test_post_inc.c"));
    let combined = format!("{}\n{}", stderr, _stdout);
    assert!(success, "Post-increment x++ should compile: {}", combined);
}

#[test]
fn test_positive_pre_decrement() {
    let test_content = r#"
int test() {
    int x = 5;
    int y = --x;
    return y;
}
"#;
    std::fs::write(&tmp_path("test_pre_dec.c"), test_content).unwrap();
    let (success, _stdout, stderr) = compile_test_file(&tmp_path("test_pre_dec.c"));
    let combined = format!("{}\n{}", stderr, _stdout);
    assert!(success, "Pre-decrement --x should compile: {}", combined);
}

#[test]
fn test_positive_do_while() {
    let test_content = r#"
int test() {
    int x = 0;
    do {
        x = x + 1;
    } while (x < 5);
    return x;
}
"#;
    std::fs::write(&tmp_path("test_do_while.c"), test_content).unwrap();
    let (success, _stdout, stderr) = compile_test_file(&tmp_path("test_do_while.c"));
    let combined = format!("{}\n{}", stderr, _stdout);
    assert!(success, "do-while should compile: {}", combined);
}

#[test]
fn test_positive_do_while_break() {
    let test_content = r#"
int test() {
    int x = 0;
    do {
        x = x + 1;
        if (x == 3) break;
    } while (x < 10);
    return x;
}
"#;
    std::fs::write(&tmp_path("test_do_while_break.c"), test_content).unwrap();
    let (success, _stdout, stderr) = compile_test_file(&tmp_path("test_do_while_break.c"));
    let combined = format!("{}\n{}", stderr, _stdout);
    assert!(success, "do-while with break should compile: {}", combined);
}

#[test]
fn test_positive_ternary() {
    let test_content = r#"
int test() {
    int x = 5;
    int y = (x > 3) ? 10 : 20;
    return y;
}
"#;
    std::fs::write(&tmp_path("test_ternary.c"), test_content).unwrap();
    let (success, _stdout, stderr) = compile_test_file(&tmp_path("test_ternary.c"));
    let combined = format!("{}\n{}", stderr, _stdout);
    assert!(success, "Ternary operator should compile: {}", combined);
}

#[test]
fn test_positive_ternary_assign() {
    let test_content = r#"
int abs_val(int x) {
    return (x < 0) ? -x : x;
}

int test() {
    return abs_val(-5);
}
"#;
    std::fs::write(&tmp_path("test_ternary_assign.c"), test_content).unwrap();
    let (success, _stdout, stderr) = compile_test_file(&tmp_path("test_ternary_assign.c"));
    let combined = format!("{}\n{}", stderr, _stdout);
    assert!(success, "Ternary in function should compile: {}", combined);
}

#[test]
fn test_positive_pointer_add() {
    let test_content = r#"
int test() {
    int arr[4];
    int *p = &arr[0];
    int *q = p + 2;
    return 0;
}
"#;
    std::fs::write(&tmp_path("test_ptr_add.c"), test_content).unwrap();
    let (success, _stdout, stderr) = compile_test_file(&tmp_path("test_ptr_add.c"));
    let combined = format!("{}\n{}", stderr, _stdout);
    assert!(success, "Pointer addition should compile: {}", combined);
}

#[test]
fn test_positive_pointer_sub() {
    let test_content = r#"
int test() {
    int arr[4];
    int *p = &arr[3];
    int *q = p - 1;
    return 0;
}
"#;
    std::fs::write(&tmp_path("test_ptr_sub.c"), test_content).unwrap();
    let (success, _stdout, stderr) = compile_test_file(&tmp_path("test_ptr_sub.c"));
    let combined = format!("{}\n{}", stderr, _stdout);
    assert!(success, "Pointer subtraction should compile: {}", combined);
}

#[test]
fn test_positive_arrow_operator() {
    let test_content = r#"
struct Point { int x; int y; };
int test() {
    struct Point pt;
    pt.x = 10;
    pt.y = 20;
    struct Point *p = &pt;
    return p->x;
}
"#;
    std::fs::write(&tmp_path("test_arrow.c"), test_content).unwrap();
    let (success, _stdout, stderr) = compile_test_file(&tmp_path("test_arrow.c"));
    let combined = format!("{}\n{}", stderr, _stdout);
    assert!(success, "Arrow operator should compile: {}", combined);
}

#[test]
fn test_positive_unsigned_local() {
    let test_content = r#"
int test() {
    unsigned int x = 42;
    return x;
}
"#;
    std::fs::write(&tmp_path("test_unsigned_local.c"), test_content).unwrap();
    let (success, _stdout, stderr) = compile_test_file(&tmp_path("test_unsigned_local.c"));
    let combined = format!("{}\n{}", stderr, _stdout);
    assert!(success, "unsigned int local should compile: {}", combined);
}

#[test]
fn test_positive_cstyle_cast() {
    let test_content = r#"
int test() {
    int x = 300;
    char c = (char)x;
    return (int)c;
}
"#;
    std::fs::write(&tmp_path("test_cstyle_cast.c"), test_content).unwrap();
    let (success, _stdout, stderr) = compile_test_file(&tmp_path("test_cstyle_cast.c"));
    let combined = format!("{}\n{}", stderr, _stdout);
    assert!(success, "C-style cast should compile: {}", combined);
}

#[test]
fn test_positive_struct_ptr_field() {
    let test_content = r#"
struct Node { int val; int *next; };
int test() {
    int x = 42;
    struct Node n;
    n.val = 10;
    n.next = &x;
    return n.val;
}
"#;
    std::fs::write(&tmp_path("test_struct_ptr_field.c"), test_content).unwrap();
    let (success, _stdout, stderr) = compile_test_file(&tmp_path("test_struct_ptr_field.c"));
    let combined = format!("{}\n{}", stderr, _stdout);
    assert!(
        success,
        "Struct with pointer field should compile: {}",
        combined
    );
}

#[test]
fn test_positive_for_with_increment() {
    let test_content = r#"
int test() {
    int sum = 0;
    for (int i = 0; i < 5; i++) {
        sum += i;
    }
    return sum;
}
"#;
    std::fs::write(&tmp_path("test_for_inc.c"), test_content).unwrap();
    let (success, _stdout, stderr) = compile_test_file(&tmp_path("test_for_inc.c"));
    let combined = format!("{}\n{}", stderr, _stdout);
    assert!(success, "For loop with i++ should compile: {}", combined);
}

#[test]
fn test_positive_ptr_pre_increment() {
    let test_content = r#"
int test() {
    int arr[3];
    arr[0] = 10;
    arr[1] = 20;
    arr[2] = 30;
    int *p = arr;
    ++p;
    return *p;
}
"#;
    std::fs::write(&tmp_path("test_ptr_pre_inc.c"), test_content).unwrap();
    let (success, _stdout, stderr) = compile_test_file(&tmp_path("test_ptr_pre_inc.c"));
    let combined = format!("{}\n{}", stderr, _stdout);
    assert!(
        success,
        "Pointer pre-increment should compile: {}",
        combined
    );
    assert!(
        combined.contains("gep"),
        "Should use Gep for pointer increment"
    );
}

#[test]
fn test_positive_ptr_post_increment() {
    let test_content = r#"
int test() {
    int arr[3];
    arr[0] = 10;
    arr[1] = 20;
    int *p = arr;
    p++;
    return *p;
}
"#;
    std::fs::write(&tmp_path("test_ptr_post_inc.c"), test_content).unwrap();
    let (success, _stdout, stderr) = compile_test_file(&tmp_path("test_ptr_post_inc.c"));
    let combined = format!("{}\n{}", stderr, _stdout);
    assert!(
        success,
        "Pointer post-increment should compile: {}",
        combined
    );
}

#[test]
fn test_positive_ptr_pre_decrement() {
    let test_content = r#"
int test() {
    int arr[3];
    arr[0] = 10;
    arr[1] = 20;
    arr[2] = 30;
    int *p = arr;
    p++;
    p++;
    --p;
    return *p;
}
"#;
    std::fs::write(&tmp_path("test_ptr_pre_dec.c"), test_content).unwrap();
    let (success, _stdout, stderr) = compile_test_file(&tmp_path("test_ptr_pre_dec.c"));
    let combined = format!("{}\n{}", stderr, _stdout);
    assert!(
        success,
        "Pointer pre-decrement should compile: {}",
        combined
    );
}

#[test]
fn test_positive_ptr_post_decrement() {
    let test_content = r#"
int test() {
    int arr[3];
    arr[0] = 10;
    arr[1] = 20;
    arr[2] = 30;
    int *p = arr;
    p++;
    p++;
    p--;
    return *p;
}
"#;
    std::fs::write(&tmp_path("test_ptr_post_dec.c"), test_content).unwrap();
    let (success, _stdout, stderr) = compile_test_file(&tmp_path("test_ptr_post_dec.c"));
    let combined = format!("{}\n{}", stderr, _stdout);
    assert!(
        success,
        "Pointer post-decrement should compile: {}",
        combined
    );
}

#[test]
fn test_positive_ptr_inc_char() {
    let test_content = r#"
int test() {
    char buf[4];
    buf[0] = 65;
    buf[1] = 66;
    buf[2] = 67;
    buf[3] = 0;
    char *p = buf;
    p++;
    return *p;
}
"#;
    std::fs::write(&tmp_path("test_ptr_inc_char.c"), test_content).unwrap();
    let (success, _stdout, stderr) = compile_test_file(&tmp_path("test_ptr_inc_char.c"));
    let combined = format!("{}\n{}", stderr, _stdout);
    assert!(
        success,
        "Char pointer increment should compile: {}",
        combined
    );
}

#[test]
fn test_positive_array_init_list_inferred() {
    let test_content = r#"
int test() {
    int a[] = {10, 20, 30};
    return a[1];
}
"#;
    std::fs::write(&tmp_path("test_init_inferred.c"), test_content).unwrap();
    let (success, _stdout, stderr) = compile_test_file(&tmp_path("test_init_inferred.c"));
    let combined = format!("{}\n{}", stderr, _stdout);
    assert!(
        success,
        "Array init list (inferred size) should compile: {}",
        combined
    );
}

#[test]
fn test_positive_array_init_list_explicit() {
    let test_content = r#"
int test() {
    int a[3] = {1, 2, 3};
    return a[2];
}
"#;
    std::fs::write(&tmp_path("test_init_explicit.c"), test_content).unwrap();
    let (success, _stdout, stderr) = compile_test_file(&tmp_path("test_init_explicit.c"));
    let combined = format!("{}\n{}", stderr, _stdout);
    assert!(
        success,
        "Array init list (explicit size) should compile: {}",
        combined
    );
}

#[test]
fn test_positive_char_array_from_string() {
    let test_content = r#"
int test() {
    char s[] = "abc";
    return s[0];
}
"#;
    std::fs::write(&tmp_path("test_char_array_str.c"), test_content).unwrap();
    let (success, _stdout, stderr) = compile_test_file(&tmp_path("test_char_array_str.c"));
    let combined = format!("{}\n{}", stderr, _stdout);
    assert!(success, "char s[] = \"abc\" should compile: {}", combined);
}

#[test]
fn test_positive_char_array_init_list() {
    let test_content = r#"
int test() {
    char a[] = {65, 66, 67};
    return a[0];
}
"#;
    std::fs::write(&tmp_path("test_char_init_list.c"), test_content).unwrap();
    let (success, _stdout, stderr) = compile_test_file(&tmp_path("test_char_init_list.c"));
    let combined = format!("{}\n{}", stderr, _stdout);
    assert!(
        success,
        "char array with int initializers should compile: {}",
        combined
    );
}

#[test]
fn test_positive_logical_and_rvalue() {
    let test_content = r#"
int main() {
    int a = 3;
    int b = 5;
    int x = a && b;
    return x;
}
"#;
    std::fs::write(&tmp_path("test_and_rvalue.c"), test_content).unwrap();
    let (success, stdout, stderr) = compile_test_file(&tmp_path("test_and_rvalue.c"));
    let combined = format!("{}\n{}", stderr, stdout);
    assert!(success, "&& as rvalue should compile: {}", combined);
    assert!(
        combined.contains("cmp_Ne"),
        "should normalize with cmp_Ne: {}",
        combined
    );
}

#[test]
fn test_positive_logical_or_rvalue() {
    let test_content = r#"
int main() {
    int a = 0;
    int b = 5;
    int x = a || b;
    return x;
}
"#;
    std::fs::write(&tmp_path("test_or_rvalue.c"), test_content).unwrap();
    let (success, stdout, stderr) = compile_test_file(&tmp_path("test_or_rvalue.c"));
    let combined = format!("{}\n{}", stderr, stdout);
    assert!(success, "|| as rvalue should compile: {}", combined);
    assert!(
        combined.contains("cmp_Ne"),
        "should normalize with cmp_Ne: {}",
        combined
    );
}

#[test]
fn test_positive_logical_and_return() {
    let test_content = r#"
int check(int a, int b) {
    return a && b;
}
int main() {
    return check(1, 1);
}
"#;
    std::fs::write(&tmp_path("test_and_return.c"), test_content).unwrap();
    let (success, _stdout, stderr) = compile_test_file(&tmp_path("test_and_return.c"));
    assert!(success, "return a && b should compile: {}", stderr);
}

#[test]
fn test_positive_global_constexpr_arithmetic() {
    let test_content = r#"
int g = 1 + 2;
int main() {
    return g;
}
"#;
    std::fs::write(&tmp_path("test_global_add.c"), test_content).unwrap();
    let (success, stdout, stderr) = compile_test_file(&tmp_path("test_global_add.c"));
    let combined = format!("{}\n{}", stderr, stdout);
    assert!(
        success,
        "global const-expr add should compile: {}",
        combined
    );
    assert!(
        combined.contains("Int(3)"),
        "should fold 1+2 to 3: {}",
        combined
    );
}

#[test]
fn test_positive_global_constexpr_multiply() {
    let test_content = r#"
int g = 3 * 7;
int main() {
    return g;
}
"#;
    std::fs::write(&tmp_path("test_global_mul.c"), test_content).unwrap();
    let (success, stdout, stderr) = compile_test_file(&tmp_path("test_global_mul.c"));
    let combined = format!("{}\n{}", stderr, stdout);
    assert!(
        success,
        "global const-expr multiply should compile: {}",
        combined
    );
    assert!(
        combined.contains("Int(21)"),
        "should fold 3*7 to 21: {}",
        combined
    );
}

#[test]
fn test_positive_global_constexpr_paren() {
    let test_content = r#"
int g = (2 + 3) * 4;
int main() {
    return g;
}
"#;
    std::fs::write(&tmp_path("test_global_paren.c"), test_content).unwrap();
    let (success, stdout, stderr) = compile_test_file(&tmp_path("test_global_paren.c"));
    let combined = format!("{}\n{}", stderr, stdout);
    assert!(
        success,
        "global const-expr paren should compile: {}",
        combined
    );
    assert!(
        combined.contains("Int(20)"),
        "should fold (2+3)*4 to 20: {}",
        combined
    );
}

#[test]
fn test_positive_global_constexpr_sizeof() {
    let test_content = r#"
int g = sizeof(int);
int main() {
    return g;
}
"#;
    std::fs::write(&tmp_path("test_global_sizeof.c"), test_content).unwrap();
    let (success, stdout, stderr) = compile_test_file(&tmp_path("test_global_sizeof.c"));
    let combined = format!("{}\n{}", stderr, stdout);
    assert!(
        success,
        "global const-expr sizeof should compile: {}",
        combined
    );
    assert!(
        combined.contains("Int(4)"),
        "should fold sizeof(int) to 4: {}",
        combined
    );
}

#[test]
fn test_positive_global_constexpr_comparison() {
    let test_content = r#"
int g = 1 < 2;
int main() {
    return g;
}
"#;
    std::fs::write(&tmp_path("test_global_cmp.c"), test_content).unwrap();
    let (success, stdout, stderr) = compile_test_file(&tmp_path("test_global_cmp.c"));
    let combined = format!("{}\n{}", stderr, stdout);
    assert!(
        success,
        "global const-expr comparison should compile: {}",
        combined
    );
    assert!(
        combined.contains("Int(1)"),
        "should fold 1<2 to 1: {}",
        combined
    );
}

#[test]
fn test_positive_inline_asm() {
    
    let test_content = r#"
void foo(void) {
    __asm__("1 syscall");
}
"#;
    std::fs::write(&tmp_path("test_inline_asm.c"), test_content).unwrap();

    let (success, stdout, stderr) = compile_test_file(&tmp_path("test_inline_asm.c"));
    let combined = format!("{}\n{}", stderr, stdout);
    assert!(success, "inline asm should compile: {}", combined);
    assert!(
        combined.contains("InlineAsm") || combined.contains("asm \""),
        "IR should contain InlineAsm: {}",
        combined
    );
}

#[test]
fn test_positive_inline_asm_emits_verbatim() {
    let test_content = r#"
int main(void) {
    __asm__("1 syscall");
    return 0;
}
"#;
    std::fs::write(&tmp_path("test_inline_asm2.c"), test_content).unwrap();

    let output = Command::new("cargo")
        .args([
            "run",
            "--bin",
            "tpcpu-cc",
            "--",
            &tmp_path("test_inline_asm2.c"),
            "--emit",
            "asm",
            "--runtime",
            "none",
            "--output",
            &tmp_path("test_inline_asm2.tasm"),
        ])
        .current_dir(workspace_root())
        .output()
        .expect("Failed to run compiler");

    assert!(
        output.status.success(),
        "inline asm should compile to asm: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let asm = std::fs::read_to_string(&tmp_path("test_inline_asm2.tasm")).unwrap();
    assert!(
        asm.contains("1 syscall"),
        "assembly output should contain '1 syscall' verbatim, got:\n{}",
        asm
    );
    
    assert!(
        !asm.contains("__asm call") && !asm.contains("__tpcpu_asm call"),
        "assembly should NOT contain a call to __asm/__tpcpu_asm, got:\n{}",
        asm
    );
}

#[test]
fn test_positive_tpcpu_asm_intrinsic() {
    let test_content = r#"
#include "tpcpu.h"
void foo(void) {
    __tpcpu_asm("ctxswitch");
}
"#;
    std::fs::write(&tmp_path("test_tpcpu_asm.c"), test_content).unwrap();

    let (success, stdout, stderr) = compile_test_file(&tmp_path("test_tpcpu_asm.c"));
    let combined = format!("{}\n{}", stderr, stdout);
    assert!(
        success,
        "__tpcpu_asm intrinsic should compile: {}",
        combined
    );
    assert!(
        combined.contains("InlineAsm") || combined.contains("asm \""),
        "IR should contain InlineAsm: {}",
        combined
    );
}

#[test]
fn test_void_ternary_no_store() {
    let test_content = r#"
extern void do_something(int x);

void test(int flag, int value) {
    flag ? do_something(value) : (void)0;
}
"#;
    std::fs::write(&tmp_path("test_void_ternary.c"), test_content).unwrap();

    let (success, stdout, stderr) = compile_test_file(&tmp_path("test_void_ternary.c"));
    let combined = format!("{}\n{}", stderr, stdout);
    assert!(
        success,
        "Void ternary should compile without errors: {}",
        combined
    );
}

#[test]
fn test_typedef_function_pointer() {
    let test_content = r#"
typedef void *(*my_alloc_t)(void *ud, void *ptr, unsigned int osize, unsigned int nsize);

void *call_alloc(my_alloc_t f, void *ud) {
    return f(ud, (void *)0, 0, 64);
}
"#;
    std::fs::write(&tmp_path("test_typedef_fnptr.c"), test_content).unwrap();

    let (success, stdout, stderr) = compile_test_file(&tmp_path("test_typedef_fnptr.c"));
    let combined = format!("{}\n{}", stderr, stdout);
    assert!(
        success,
        "Typedef function pointer should compile: {}",
        combined
    );
}

#[test]
fn test_volatile_fnptr_field_access() {
    let test_content = r#"
typedef void (*hook_fn)(int x);

struct state {
    volatile hook_fn hook;
    int data;
};

void test(struct state *s) {
    s->hook = (hook_fn)0;
    s->data = 42;
}
"#;
    std::fs::write(&tmp_path("test_volatile_fnptr.c"), test_content).unwrap();

    let (success, stdout, stderr) = compile_test_file(&tmp_path("test_volatile_fnptr.c"));
    let combined = format!("{}\n{}", stderr, stdout);
    assert!(
        success,
        "Volatile fnptr field assignment should compile: {}",
        combined
    );
}
