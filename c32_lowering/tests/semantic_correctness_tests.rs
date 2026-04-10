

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
    let path = tmp_path(&format!("semantic_correctness_test_{}.c", id));
    std::fs::write(&path, code).unwrap();

    let output = Command::new("cargo")
        .args([
            "run",
            "--bin",
            "tpcpu-cc",
            "--",
            &path,
            "--emit",
            "c32",
            "--verbose",
        ])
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
fn test_logical_and_normalizes_to_bool() {
    let (ok, out) = compile_test(
        r#"
int main() {
    int a = 2;
    int b = 4;
    int c = a && b;
    return c;
}
"#,
    );
    assert!(ok, "Logical AND should compile: {}", out);
    
    assert!(
        out.contains("cmp_Ne"),
        "Logical AND must normalize RHS to 0/1 via Ne comparison: {}",
        out
    );
}

#[test]
fn test_logical_and_short_circuit_false() {
    let (ok, out) = compile_test(
        r#"
int main() {
    int a = 0;
    int b = 5;
    int c = a && b;
    return c;
}
"#,
    );
    assert!(ok, "Logical AND with false LHS should compile: {}", out);
}

#[test]
fn test_logical_and_both_nonzero() {
    let (ok, out) = compile_test(
        r#"
int main() {
    int a = 3;
    int b = 7;
    int result = a && b;
    return result;
}
"#,
    );
    assert!(ok, "Logical AND with both nonzero should compile: {}", out);
    assert!(
        out.contains("cmp_Ne"),
        "Must normalize RHS in AND via Ne comparison: {}",
        out
    );
}

#[test]
fn test_logical_or_normalizes_to_bool() {
    let (ok, out) = compile_test(
        r#"
int main() {
    int a = 0;
    int b = 7;
    int c = a || b;
    return c;
}
"#,
    );
    assert!(ok, "Logical OR should compile: {}", out);
    assert!(
        out.contains("cmp_Ne"),
        "Logical OR must normalize RHS to 0/1 via Ne comparison: {}",
        out
    );
}

#[test]
fn test_logical_or_short_circuit_true() {
    let (ok, out) = compile_test(
        r#"
int main() {
    int a = 1;
    int b = 0;
    int c = a || b;
    return c;
}
"#,
    );
    assert!(ok, "Logical OR with true LHS should compile: {}", out);
}

#[test]
fn test_logical_or_both_zero() {
    let (ok, out) = compile_test(
        r#"
int main() {
    int a = 0;
    int b = 0;
    int c = a || b;
    return c;
}
"#,
    );
    assert!(ok, "Logical OR with both zero should compile: {}", out);
}

#[test]
fn test_logical_not_nonzero() {
    let (ok, out) = compile_test(
        r#"
int main() {
    int a = 5;
    int b = !a;
    return b;
}
"#,
    );
    assert!(ok, "Logical NOT should compile: {}", out);
    assert!(
        out.contains("lognot") || out.contains("LogNot") || out.contains("log_not"),
        "Should use LogNot instruction: {}",
        out
    );
}

#[test]
fn test_logical_not_zero() {
    let (ok, out) = compile_test(
        r#"
int main() {
    int a = 0;
    int b = !a;
    return b;
}
"#,
    );
    assert!(ok, "Logical NOT of zero should compile: {}", out);
}

#[test]
fn test_comparison_as_value() {
    let (ok, out) = compile_test(
        r#"
int main() {
    int a = 3;
    int b = 5;
    int c = a < b;
    return c;
}
"#,
    );
    assert!(ok, "Comparison as value should compile: {}", out);
    assert!(
        out.contains("cmp_Slt") || out.contains("cmp_Ult"),
        "Should emit comparison instruction: {}",
        out
    );
}

#[test]
fn test_equality_as_value() {
    let (ok, out) = compile_test(
        r#"
int main() {
    int a = 5;
    int b = 5;
    int c = (a == b);
    return c;
}
"#,
    );
    assert!(ok, "Equality as value should compile: {}", out);
}

#[test]
fn test_chained_logical_and() {
    let (ok, out) = compile_test(
        r#"
int main() {
    int a = 1;
    int b = 2;
    int c = 3;
    int result = a && b && c;
    return result;
}
"#,
    );
    assert!(ok, "Chained AND should compile: {}", out);
}

#[test]
fn test_mixed_logical_ops() {
    let (ok, out) = compile_test(
        r#"
int main() {
    int a = 1;
    int b = 0;
    int c = 3;
    int result = (a || b) && c;
    return result;
}
"#,
    );
    assert!(ok, "Mixed logical ops should compile: {}", out);
}

#[test]
fn test_logical_in_condition() {
    let (ok, out) = compile_test(
        r#"
int main() {
    int a = 2;
    int b = 3;
    if (a && b) {
        return 1;
    }
    return 0;
}
"#,
    );
    assert!(ok, "Logical AND in condition should compile: {}", out);
}

#[test]
fn test_compound_add_i32() {
    let (ok, out) = compile_test(
        r#"
int main() {
    int x = 10;
    x += 5;
    return x;
}
"#,
    );
    assert!(ok, "Compound add on int should compile: {}", out);
}

#[test]
fn test_compound_assignment_uses_i32_arithmetic() {
    
    let (ok, out) = compile_test(
        r#"
extern void putchar(int c);
int main() {
    int x = 10;
    x += 5;
    x -= 3;
    x *= 2;
    return x;
}
"#,
    );
    assert!(ok, "Compound assignment should compile: {}", out);
}

#[test]
fn test_pre_increment_i32() {
    let (ok, out) = compile_test(
        r#"
int main() {
    int x = 5;
    ++x;
    return x;
}
"#,
    );
    assert!(ok, "Pre-increment should compile: {}", out);
}

#[test]
fn test_post_increment_i32() {
    let (ok, out) = compile_test(
        r#"
int main() {
    int x = 5;
    int y = x++;
    return y;
}
"#,
    );
    assert!(ok, "Post-increment should compile: {}", out);
}

#[test]
fn test_pre_decrement() {
    let (ok, out) = compile_test(
        r#"
int main() {
    int x = 10;
    --x;
    return x;
}
"#,
    );
    assert!(ok, "Pre-decrement should compile: {}", out);
}

#[test]
fn test_array_decay_in_function_args() {
    let (ok, out) = compile_test(
        r#"
void take_ptr(int *p) {}

int main() {
    int arr[5];
    take_ptr(arr);
    return 0;
}
"#,
    );
    assert!(ok, "Array decay in function args should compile: {}", out);
}

#[test]
fn test_array_decay_in_init() {
    let (ok, out) = compile_test(
        r#"
int main() {
    int arr[5];
    int *p = arr;
    return 0;
}
"#,
    );
    assert!(ok, "Array decay in init should compile: {}", out);
}

#[test]
fn test_unsigned_comparison() {
    let (ok, out) = compile_test(
        r#"
int main() {
    unsigned int a = 10;
    unsigned int b = 20;
    int c = a < b;
    return c;
}
"#,
    );
    assert!(ok, "Unsigned comparison should compile: {}", out);
    assert!(
        out.contains("cmp_Ult"),
        "Should use unsigned comparison (Ult): {}",
        out
    );
}

#[test]
fn test_logical_and_with_large_values() {
    
    let (ok, out) = compile_test(
        r#"
int main() {
    int result = 2 && 4;
    return result;
}
"#,
    );
    assert!(ok, "Logical AND with large values should compile: {}", out);
    assert!(
        out.contains("cmp_Ne"),
        "AND must normalize RHS via Ne comparison: {}",
        out
    );
}

#[test]
fn test_logical_or_with_large_values() {
    
    let (ok, out) = compile_test(
        r#"
int main() {
    int result = 0 || 7;
    return result;
}
"#,
    );
    assert!(ok, "Logical OR with large values should compile: {}", out);
    assert!(
        out.contains("cmp_Ne"),
        "OR must normalize RHS via Ne comparison: {}",
        out
    );
}

#[test]
fn test_logical_result_in_arithmetic() {
    let (ok, out) = compile_test(
        r#"
int main() {
    int a = 5;
    int b = 3;
    int c = (a && b) + (a || b);
    return c;
}
"#,
    );
    assert!(ok, "Logical result in arithmetic should compile: {}", out);
}

#[test]
fn test_comparison_result_in_assignment() {
    let (ok, out) = compile_test(
        r#"
int main() {
    int a = 5;
    int b = 3;
    int less = (a < b);
    int greater = (a > b);
    int equal = (a == b);
    return less + greater + equal;
}
"#,
    );
    assert!(
        ok,
        "Comparison results in assignment should compile: {}",
        out
    );
}

#[test]
fn test_array_subscript() {
    let (ok, out) = compile_test(
        r#"
int main() {
    int arr[5];
    arr[0] = 10;
    arr[1] = 20;
    return arr[0];
}
"#,
    );
    assert!(ok, "Array subscript should compile: {}", out);
}

#[test]
fn test_ternary_basic() {
    let (ok, out) = compile_test(
        r#"
int main() {
    int a = 1;
    int b = a ? 10 : 20;
    return b;
}
"#,
    );
    assert!(ok, "Ternary should compile: {}", out);
}

#[test]
fn test_float_literal_lowers_to_f32_const() {
    let (ok, out) = compile_test(
        r#"
int main() {
    float x = 3.14;
    return 0;
}
"#,
    );
    assert!(ok, "Float literal should compile: {}", out);
    assert!(
        out.contains("Const(F32Bits("),
        "Float literal should lower to an f32 constant: {}",
        out
    );
}

#[test]
fn test_reject_long_long() {
    let (ok, _out) = compile_test(
        r#"
int main() {
    long long x = 123456789LL;
    return 0;
}
"#,
    );
    assert!(!ok, "long long should be rejected");
}
