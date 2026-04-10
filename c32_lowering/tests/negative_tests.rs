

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
fn test_negative_struct_def() {
    std::fs::write(&tmp_path("negative_struct.c"), "int test() { struct Foo { int x; }; return 0; }").unwrap();
    let (success, _stdout, stderr) = compile_test_file(&tmp_path("negative_struct.c"));

    assert!(!success, "Struct definition should fail");

    let combined = format!("{}\n{}", stderr, _stdout);
    assert!(
        combined.contains("not supported") || combined.contains("declaration kind"),
        "Should contain an unsupported declaration error, got: {}",
        combined
    );
}

#[test]
fn test_negative_partial_array_init() {
    let test_content = r#"
int test() {
    int arr[5] = {1, 2};
    return arr[0];
}
"#;
    std::fs::write(&tmp_path("test_partial_init.c"), test_content).unwrap();

    let (success, _stdout, stderr) = compile_test_file(&tmp_path("test_partial_init.c"));
    let combined = format!("{}\n{}", stderr, _stdout);

    assert!(
        success,
        "Partial array initializer should compile successfully: {}",
        combined
    );
}

#[test]
fn test_negative_pointer() {
    let test_content = r#"
int test() {
    int *p;
    return 0;
}
"#;
    std::fs::write(&tmp_path("test_pointer.c"), test_content).unwrap();

    let (success, _stdout, stderr) = compile_test_file(&tmp_path("test_pointer.c"));
    let combined = format!("{}\n{}", stderr, _stdout);

    assert!(
        success,
        "Pointer declaration should now work in phase 5C: {}",
        combined
    );
}

#[test]
fn test_positive_float_return() {
    let test_content = r#"
float test() {
    return 0;
}
"#;
    std::fs::write(&tmp_path("test_float.c"), test_content).unwrap();

    let (success, _stdout, stderr) = compile_test_file(&tmp_path("test_float.c"));
    let combined = format!("{}\n{}", stderr, _stdout);

    assert!(success, "Float return type should compile successfully: {}", combined);
    assert!(
        combined.contains("fn test () -> f32") && combined.contains("ret f32"),
        "Float return type should lower to f32 IR: {}",
        combined
    );
}

#[test]
fn test_positive_global_initializer_constexpr() {
    let test_content = r#"
int g = 1 + 2;
int main() {
    return 0;
}
"#;
    std::fs::write(&tmp_path("test_global_constexpr_init.c"), test_content).unwrap();

    let (success, _stdout, stderr) = compile_test_file(&tmp_path("test_global_constexpr_init.c"));

    assert!(
        success,
        "Global const-expr initializer should compile successfully (M5a): {}",
        stderr
    );
}

#[test]
fn test_negative_global_initializer_funcall() {
    let test_content = r#"
int foo() { return 1; }
int g = foo();
int main() {
    return 0;
}
"#;
    std::fs::write(&tmp_path("test_global_funcall_init.c"), test_content).unwrap();

    let (success, _stdout, stderr) = compile_test_file(&tmp_path("test_global_funcall_init.c"));
    let combined = format!("{}\n{}", stderr, _stdout);

    assert!(
        !success,
        "Global initializer with function call should fail: {}",
        combined
    );
}

#[test]
fn test_float_global_type() {
    let test_content = r#"
float g;
int main() {
    return 0;
}
"#;
    std::fs::write(&tmp_path("test_global_type.c"), test_content).unwrap();

    let (success, _stdout, stderr) = compile_test_file(&tmp_path("test_global_type.c"));
    let combined = format!("{}\n{}", stderr, _stdout);

    assert!(
        success,
        "Float global should now compile successfully: {}",
        combined
    );
}

#[test]
fn test_static_global_accepted() {
    let test_content = r#"
static int g;
int main() {
    return 0;
}
"#;
    std::fs::write(&tmp_path("test_static_global.c"), test_content).unwrap();

    let (success, _stdout, stderr) = compile_test_file(&tmp_path("test_static_global.c"));

    assert!(
        success,
        "Static global should compile successfully (K6): {}",
        stderr
    );
}

#[test]
fn test_negative_extern_global_initializer() {
    let test_content = r#"
extern int g = 3;
int main() {
    return 0;
}
"#;
    std::fs::write(&tmp_path("test_extern_global_init.c"), test_content).unwrap();

    let (success, _stdout, stderr) = compile_test_file(&tmp_path("test_extern_global_init.c"));
    let combined = format!("{}\n{}", stderr, _stdout);

    assert!(
        !success && (combined.contains("extern global") || combined.contains("Unsupported")),
        "Extern global with initializer should fail explicitly: {}",
        combined
    );
}

#[test]
fn test_negative_for() {
    
    
    
    
    let test_content = r#"
int test() {
    int i = 0;
    for (i = 0; i < 10; ) { }
    return 0;
}
"#;
    std::fs::write(&tmp_path("test_for.c"), test_content).unwrap();

    let (success, _stdout, stderr) = compile_test_file(&tmp_path("test_for.c"));
    let combined = format!("{}\n{}", stderr, _stdout);

    assert!(
        success,
        "partial for loop (3-child form) should now compile: {}",
        combined
    );
}

#[test]
fn test_negative_switch_info() {
    let test_content = r#"
int test(int x) {
    if (x == 1) return 1;
    return 0;
}
"#;
    std::fs::write(&tmp_path("test_switch.c"), test_content).unwrap();

    let (_success, _stdout, stderr) = compile_test_file(&tmp_path("test_switch.c"));
    let combined = format!("{}\n{}", stderr, _stdout);
    eprintln!("Switch test output: {}", combined);
}

#[test]
fn test_negative_break() {
    let test_content = r#"
int test() {
    break;
    return 0;
}
"#;
    std::fs::write(&tmp_path("test_break.c"), test_content).unwrap();

    let (success, _stdout, stderr) = compile_test_file(&tmp_path("test_break.c"));
    let combined = format!("{}\n{}", stderr, _stdout);

    assert!(
        !success
            && (combined.contains("break outside of loop")
                || combined.contains("not in loop")
                || combined.contains("Unsupported")),
        "break outside a loop should fail explicitly: {}",
        combined
    );
}

#[test]
fn test_negative_continue() {
    let test_content = r#"
int test() {
    continue;
    return 0;
}
"#;
    std::fs::write(&tmp_path("test_continue.c"), test_content).unwrap();

    let (success, _stdout, stderr) = compile_test_file(&tmp_path("test_continue.c"));
    let combined = format!("{}\n{}", stderr, _stdout);

    assert!(
        !success
            && (combined.contains("continue outside of loop")
                || combined.contains("not in loop")
                || combined.contains("Unsupported")),
        "continue outside a loop should fail explicitly: {}",
        combined
    );
}

#[test]
fn test_negative_multidim_array() {
    let test_content = r#"
int test() {
    int a[2][3];
    return a[0][0];
}
"#;
    std::fs::write(&tmp_path("test_multidim_array.c"), test_content).unwrap();

    let (success, _stdout, stderr) = compile_test_file(&tmp_path("test_multidim_array.c"));
    let combined = format!("{}\n{}", stderr, _stdout);

    assert!(
        success,
        "Multidimensional array should compile successfully: {}",
        combined
    );
}

#[test]
fn test_negative_vla() {
    let test_content = r#"
int test(int n) {
    return sizeof(int[n]);
}
"#;
    std::fs::write(&tmp_path("test_vla.c"), test_content).unwrap();

    let (success, _stdout, stderr) = compile_test_file(&tmp_path("test_vla.c"));
    let combined = format!("{}\n{}", stderr, _stdout);

    assert!(
        !success || combined.contains("Unsupported") || combined.contains("VLA"),
        "sizeof(VLA) should fail: {}",
        combined
    );
}

#[test]
fn test_positive_union() {
    let test_content = r#"
union U { int x; int y; };
int test() {
    return sizeof(union U);
}
"#;
    std::fs::write(&tmp_path("test_union.c"), test_content).unwrap();

    let (success, _stdout, stderr) = compile_test_file(&tmp_path("test_union.c"));
    let combined = format!("{}\n{}", stderr, _stdout);

    assert!(
        success,
        "union definition should compile successfully: {}",
        combined
    );
}

#[test]
fn test_negative_sizeof_unsupported_type() {
    let test_content = r#"
int test() {
    return sizeof(long long);
}
"#;
    std::fs::write(&tmp_path("test_sizeof_unsupported.c"), test_content).unwrap();

    let (success, _stdout, _stderr) = compile_test_file(&tmp_path("test_sizeof_unsupported.c"));

    
    
    assert!(
        success,
        "sizeof(long long) should now succeed via evaluate_as_int"
    );
}

#[test]
fn test_negative_bitfield() {
    let test_content = r#"
struct B { int x : 3; };
int test() {
    struct B b;
    return 0;
}
"#;
    std::fs::write(&tmp_path("test_bitfield.c"), test_content).unwrap();

    let (success, _stdout, stderr) = compile_test_file(&tmp_path("test_bitfield.c"));
    let combined = format!("{}\n{}", stderr, _stdout);

    
    
    assert!(
        !success || combined.contains("Unsupported") || combined.contains("bitfield"),
        "Bitfield should fail: {}",
        combined
    );
}

#[test]
fn test_designated_init_accepted() {
    let test_content = r#"
struct Point { int x; int y; };
int test() {
    struct Point p = { .x = 1, .y = 2 };
    return p.x;
}
"#;
    std::fs::write(&tmp_path("test_designated_init.c"), test_content).unwrap();

    let (success, _stdout, stderr) = compile_test_file(&tmp_path("test_designated_init.c"));
    let combined = format!("{}\n{}", stderr, _stdout);

    assert!(
        success,
        "Designated initializer should compile: {}",
        combined
    );
}

#[test]
fn test_negative_unknown_field() {
    let test_content = r#"
struct Point { int x; int y; };
int test() {
    struct Point p;
    return p.z;
}
"#;
    std::fs::write(&tmp_path("test_unknown_field.c"), test_content).unwrap();

    let (success, _stdout, stderr) = compile_test_file(&tmp_path("test_unknown_field.c"));
    let combined = format!("{}\n{}", stderr, _stdout);

    
    assert!(
        !success || combined.contains("not found") || combined.contains("Unsupported"),
        "Unknown field should fail: {}",
        combined
    );
}
