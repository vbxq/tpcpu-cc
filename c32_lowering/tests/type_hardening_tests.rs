

use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

static TEST_COUNTER: AtomicU32 = AtomicU32::new(0);

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_path_buf()
}

fn tmp_path(name: &str) -> String {
    std::env::temp_dir().join(name).to_string_lossy().into_owned()
}

fn compile_test(code: &str) -> (bool, String) {
    let id = TEST_COUNTER.fetch_add(1, Ordering::SeqCst);
    let path = tmp_path(&format!("type_hardening_test_{}.c", id));
    std::fs::write(&path, code).unwrap();

    let output = Command::new("cargo")
        .args(["run", "--bin", "tpcpu-cc", "--", &path, "--verbose"])
        .current_dir(workspace_root())
        .output()
        .expect("Failed to run compiler");

    let _ = std::fs::remove_file(&path);

    let stdout = String::from_utf8_lossy(&output.stdout).to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();
    let combined = format!("{}\n{}", stderr, stdout);
    (output.status.success(), combined)
}

#[test]
fn test_undeclared_function_call_fails() {
    let (ok, out) = compile_test(
        r#"
int main() {
    int x = unknown_func(42);
    return x;
}
"#,
    );
    assert!(!ok, "Calling undeclared function should fail: {}", out);
    assert!(
        out.contains("implicit declaration") || out.contains("undeclared") || out.contains("not found"),
        "Error should mention undeclared function: {}",
        out
    );
}

#[test]
fn test_cast_i32_to_u32() {
    let (ok, out) = compile_test(
        r#"
int main() {
    int x = -1;
    unsigned int y = (unsigned int)x;
    return 0;
}
"#,
    );
    assert!(ok, "Cast int to unsigned should succeed: {}", out);
}

#[test]
fn test_cast_u32_to_i32() {
    let (ok, out) = compile_test(
        r#"
unsigned int foo() { return 42; }
int main() {
    unsigned int x = 42;
    int y = (int)x;
    return y;
}
"#,
    );
    assert!(ok, "Cast unsigned to int should succeed: {}", out);
}

#[test]
fn test_cast_i8_to_i16() {
    let (ok, out) = compile_test(
        r#"
int main() {
    char c = 65;
    short s = (short)c;
    return (int)s;
}
"#,
    );
    assert!(
        ok,
        "Cast char to short (narrow-to-narrow) should succeed: {}",
        out
    );
}

#[test]
fn test_cast_u8_to_u32() {
    let (ok, out) = compile_test(
        r#"
int main() {
    unsigned char c = 200;
    unsigned int x = (unsigned int)c;
    return (int)x;
}
"#,
    );
    assert!(
        ok,
        "Cast unsigned char to unsigned int should succeed: {}",
        out
    );
}

#[test]
fn test_cast_i8_to_u8() {
    let (ok, out) = compile_test(
        r#"
int main() {
    char c = -1;
    unsigned char uc = (unsigned char)c;
    return (int)uc;
}
"#,
    );
    assert!(
        ok,
        "Cast signed char to unsigned char should succeed: {}",
        out
    );
}

#[test]
fn test_cast_i16_to_u16() {
    let (ok, out) = compile_test(
        r#"
int main() {
    short s = -1;
    unsigned short us = (unsigned short)s;
    return (int)us;
}
"#,
    );
    assert!(
        ok,
        "Cast signed short to unsigned short should succeed: {}",
        out
    );
}

#[test]
fn test_cast_u16_to_i8() {
    let (ok, out) = compile_test(
        r#"
int main() {
    unsigned short us = 300;
    char c = (char)us;
    return (int)c;
}
"#,
    );
    assert!(
        ok,
        "Cast unsigned short to char (narrow-to-narrow) should succeed: {}",
        out
    );
}

#[test]
fn test_if_with_bare_variable() {
    let (ok, out) = compile_test(
        r#"
extern void putchar(int c);
int main() {
    int x = 0;
    if (x) {
        putchar(89);
    } else {
        putchar(78);
    }
    return 0;
}
"#,
    );
    assert!(ok, "if(x) with bare variable should compile: {}", out);
    
    assert!(
        out.contains("Load") || out.contains("load"),
        "Condition should generate a Load for the variable: {}",
        out
    );
}

#[test]
fn test_while_with_bare_variable() {
    let (ok, out) = compile_test(
        r#"
int main() {
    int x = 1;
    int count = 0;
    while (x) {
        count = count + 1;
        x = 0;
    }
    return count;
}
"#,
    );
    assert!(ok, "while(x) with bare variable should compile: {}", out);
}

#[test]
fn test_assignment_type_preserves_lhs_type() {
    let (ok, out) = compile_test(
        r#"
int main() {
    int x = 0;
    char c = 65;
    x = c;
    return x;
}
"#,
    );
    assert!(
        ok,
        "Assigning char to int should compile with conversion: {}",
        out
    );
}

#[test]
fn test_return_unsigned_from_int_function() {
    let (ok, out) = compile_test(
        r#"
unsigned int get_val() { return 42; }
int main() {
    unsigned int x = get_val();
    return (int)x;
}
"#,
    );
    assert!(
        ok,
        "Returning unsigned from unsigned function should compile: {}",
        out
    );
}

#[test]
fn test_function_with_int_params() {
    let (ok, out) = compile_test(
        r#"
int add(int a, int b) {
    return a + b;
}
int main() {
    return add(1, 2);
}
"#,
    );
    assert!(ok, "Function with int params should compile: {}", out);
}

#[test]
fn test_accept_float_type() {
    let (ok, out) = compile_test(
        r#"
int main() {
    float x = 1.0;
    return 0;
}
"#,
    );
    assert!(ok, "Float type should compile: {}", out);
    assert!(
        out.contains(": f32") && out.contains("F32Bits"),
        "Float local should lower to f32 storage and constant bits: {}",
        out
    );
}

#[test]
fn test_reject_double_type() {
    let (ok, out) = compile_test(
        r#"
int main() {
    double x = 1.0;
    return 0;
}
"#,
    );
    assert!(!ok, "Double type should be rejected: {}", out);
}

#[test]
fn test_reject_long_long() {
    let (ok, out) = compile_test(
        r#"
int main() {
    long long x = 1;
    return 0;
}
"#,
    );
    assert!(!ok, "long long should be rejected: {}", out);
}

#[test]
fn test_unsigned_division() {
    let (ok, out) = compile_test(
        r#"
int main() {
    unsigned int a = 100;
    unsigned int b = 3;
    unsigned int c = a / b;
    return (int)c;
}
"#,
    );
    assert!(ok, "Unsigned division should compile: {}", out);
    assert!(
        out.contains("UDiv") || out.contains("udiv"),
        "Should use unsigned division: {}",
        out
    );
}

#[test]
fn test_unsigned_comparison() {
    let (ok, out) = compile_test(
        r#"
int main() {
    unsigned int a = 1;
    unsigned int b = 2;
    int result = 0;
    if (a < b) {
        result = 1;
    }
    return result;
}
"#,
    );
    assert!(ok, "Unsigned comparison should compile: {}", out);
    assert!(
        out.contains("Ult") || out.contains("ult"),
        "Should use unsigned comparison: {}",
        out
    );
}

#[test]
fn test_array_decay_in_call() {
    let (ok, out) = compile_test(
        r#"
extern void use_ptr(int *p);
int main() {
    int arr[4];
    arr[0] = 42;
    use_ptr(arr);
    return 0;
}
"#,
    );
    assert!(ok, "Array decay to pointer in call should compile: {}", out);
}

#[test]
fn test_void_function_call() {
    let (ok, out) = compile_test(
        r#"
extern void putchar(int c);
int main() {
    putchar(65);
    return 0;
}
"#,
    );
    assert!(ok, "Calling void function should compile: {}", out);
    
    assert!(
        out.contains("call @putchar"),
        "Should emit call for void function: {}",
        out
    );
}

#[test]
fn test_struct_with_pointer_field() {
    let (ok, out) = compile_test(
        r#"
struct Node {
    int value;
    int *next;
};
int main() {
    struct Node n;
    int x = 42;
    n.value = 10;
    n.next = &x;
    return n.value;
}
"#,
    );
    assert!(ok, "Struct with pointer field should compile: {}", out);
}
