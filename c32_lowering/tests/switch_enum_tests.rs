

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
fn test_enum_implicit_values() {
    let test_content = r#"
enum Color { RED, GREEN, BLUE };
int test() {
    int r = RED;
    int g = GREEN;
    int b = BLUE;
    return r + g + b;
}
"#;
    std::fs::write(&tmp_path("test_enum_implicit.c"), test_content).unwrap();
    let (success, stdout, stderr) = compile_test_file(&tmp_path("test_enum_implicit.c"));
    assert!(
        success,
        "Enum implicit values should compile:\n{}\n{}",
        stderr, stdout
    );
    
    let combined = format!("{}\n{}", stderr, stdout);
    assert!(
        combined.contains("fn test"),
        "Should contain function: {}",
        combined
    );
}

#[test]
fn test_enum_explicit_values() {
    let test_content = r#"
enum Status { OK = 0, ERR = 1, RETRY = 5, NEXT };
int test() {
    int a = OK;
    int b = ERR;
    int c = RETRY;
    int d = NEXT;
    return a + b + c + d;
}
"#;
    std::fs::write(&tmp_path("test_enum_explicit.c"), test_content).unwrap();
    let (success, stdout, stderr) = compile_test_file(&tmp_path("test_enum_explicit.c"));
    assert!(
        success,
        "Enum explicit values should compile:\n{}\n{}",
        stderr, stdout
    );
}

#[test]
fn test_enum_in_comparison() {
    let test_content = r#"
enum Color { RED, GREEN, BLUE };
int is_red(int c) {
    if (c == RED) return 1;
    return 0;
}
"#;
    std::fs::write(&tmp_path("test_enum_compare.c"), test_content).unwrap();
    let (success, stdout, stderr) = compile_test_file(&tmp_path("test_enum_compare.c"));
    assert!(
        success,
        "Enum in comparison should compile:\n{}\n{}",
        stderr, stdout
    );
}

#[test]
fn test_enum_as_return_value() {
    let test_content = r#"
enum Color { RED, GREEN, BLUE };
int get_color() {
    return GREEN;
}
"#;
    std::fs::write(&tmp_path("test_enum_return.c"), test_content).unwrap();
    let (success, stdout, stderr) = compile_test_file(&tmp_path("test_enum_return.c"));
    assert!(
        success,
        "Enum as return value should compile:\n{}\n{}",
        stderr, stdout
    );
}

#[test]
fn test_enum_variable_assignment() {
    let test_content = r#"
enum Color { RED, GREEN, BLUE };
int test() {
    enum Color c = RED;
    c = BLUE;
    return c;
}
"#;
    std::fs::write(&tmp_path("test_enum_assign.c"), test_content).unwrap();
    let (success, stdout, stderr) = compile_test_file(&tmp_path("test_enum_assign.c"));
    assert!(
        success,
        "Enum variable assignment should compile:\n{}\n{}",
        stderr, stdout
    );
}

#[test]
fn test_switch_simple() {
    let test_content = r#"
int classify(int x) {
    switch (x) {
        case 1:
            return 10;
        case 2:
            return 20;
        case 3:
            return 30;
        default:
            return 0;
    }
}
"#;
    std::fs::write(&tmp_path("test_switch_simple.c"), test_content).unwrap();
    let (success, stdout, stderr) = compile_test_file(&tmp_path("test_switch_simple.c"));
    let combined = format!("{}\n{}", stderr, stdout);
    assert!(success, "Simple switch should compile:\n{}", combined);
    assert!(
        combined.contains("switch"),
        "Should emit Switch IR:\n{}",
        combined
    );
}

#[test]
fn test_switch_with_break() {
    let test_content = r#"
int test(int x) {
    int result = 0;
    switch (x) {
        case 1:
            result = 10;
            break;
        case 2:
            result = 20;
            break;
        default:
            result = 99;
            break;
    }
    return result;
}
"#;
    std::fs::write(&tmp_path("test_switch_break.c"), test_content).unwrap();
    let (success, stdout, stderr) = compile_test_file(&tmp_path("test_switch_break.c"));
    assert!(
        success,
        "Switch with break should compile:\n{}\n{}",
        stderr, stdout
    );
}

#[test]
fn test_switch_default_only() {
    let test_content = r#"
int test(int x) {
    switch (x) {
        default:
            return 42;
    }
}
"#;
    std::fs::write(&tmp_path("test_switch_default.c"), test_content).unwrap();
    let (success, stdout, stderr) = compile_test_file(&tmp_path("test_switch_default.c"));
    assert!(
        success,
        "Switch with only default should compile:\n{}\n{}",
        stderr, stdout
    );
}

#[test]
fn test_switch_fallthrough() {
    let test_content = r#"
int test(int x) {
    int result = 0;
    switch (x) {
        case 1:
        case 2:
            result = 10;
            break;
        case 3:
            result = 30;
            break;
    }
    return result;
}
"#;
    std::fs::write(&tmp_path("test_switch_fallthrough.c"), test_content).unwrap();
    let (success, stdout, stderr) = compile_test_file(&tmp_path("test_switch_fallthrough.c"));
    assert!(
        success,
        "Switch fallthrough should compile:\n{}\n{}",
        stderr, stdout
    );
}

#[test]
fn test_switch_with_enum() {
    let test_content = r#"
enum Color { RED, GREEN, BLUE };
int color_code(int c) {
    switch (c) {
        case RED:
            return 0xFF0000;
        case GREEN:
            return 0x00FF00;
        case BLUE:
            return 0x0000FF;
        default:
            return 0;
    }
}
"#;
    std::fs::write(&tmp_path("test_switch_enum.c"), test_content).unwrap();
    let (success, stdout, stderr) = compile_test_file(&tmp_path("test_switch_enum.c"));
    assert!(
        success,
        "Switch with enum cases should compile:\n{}\n{}",
        stderr, stdout
    );
}

#[test]
fn test_switch_nested() {
    let test_content = r#"
int test(int x, int y) {
    switch (x) {
        case 1:
            switch (y) {
                case 10:
                    return 110;
                case 20:
                    return 120;
                default:
                    return 100;
            }
        case 2:
            return 200;
        default:
            return 0;
    }
}
"#;
    std::fs::write(&tmp_path("test_switch_nested.c"), test_content).unwrap();
    let (success, stdout, stderr) = compile_test_file(&tmp_path("test_switch_nested.c"));
    assert!(
        success,
        "Nested switch should compile:\n{}\n{}",
        stderr, stdout
    );
}

#[test]
fn test_switch_break_in_loop() {
    let test_content = r#"
extern void putchar(int c);
void test() {
    int i = 0;
    while (i < 3) {
        switch (i) {
            case 0:
                putchar(65);
                break;
            case 1:
                putchar(66);
                break;
            default:
                putchar(67);
                break;
        }
        i = i + 1;
    }
}
"#;
    std::fs::write(&tmp_path("test_switch_in_loop.c"), test_content).unwrap();
    let (success, stdout, stderr) = compile_test_file(&tmp_path("test_switch_in_loop.c"));
    assert!(
        success,
        "Switch inside loop should compile:\n{}\n{}",
        stderr, stdout
    );
}

#[test]
fn test_switch_multiple_cases_same_body() {
    let test_content = r#"
int test(int x) {
    switch (x) {
        case 1:
        case 2:
        case 3:
            return 100;
        case 4:
        case 5:
            return 200;
        default:
            return 0;
    }
}
"#;
    std::fs::write(&tmp_path("test_switch_multi_case.c"), test_content).unwrap();
    let (success, stdout, stderr) = compile_test_file(&tmp_path("test_switch_multi_case.c"));
    assert!(
        success,
        "Multiple cases with same body should compile:\n{}\n{}",
        stderr, stdout
    );
}
