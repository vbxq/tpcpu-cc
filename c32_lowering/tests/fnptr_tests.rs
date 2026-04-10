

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
fn test_fnptr_declaration() {
    let code = r#"
int foo(int x) { return x; }
int main() {
    int (*fp)(int);
    return 0;
}
"#;
    std::fs::write(&tmp_path("test_fnptr_decl.c"), code).unwrap();
    let (success, stdout, stderr) = compile_test_file(&tmp_path("test_fnptr_decl.c"));
    let combined = format!("{}\n{}", stderr, stdout);
    assert!(success, "FnPtr declaration should compile: {}", combined);
    assert!(
        combined.contains("fn(i32) -> i32"),
        "Should contain FnPtr type in IR: {}",
        combined
    );
}

#[test]
fn test_fnptr_assignment() {
    let code = r#"
int foo(int x) { return x; }
int main() {
    int (*fp)(int);
    fp = foo;
    return 0;
}
"#;
    std::fs::write(&tmp_path("test_fnptr_assign.c"), code).unwrap();
    let (success, stdout, stderr) = compile_test_file(&tmp_path("test_fnptr_assign.c"));
    let combined = format!("{}\n{}", stderr, stdout);
    assert!(success, "FnPtr assignment should compile: {}", combined);
    assert!(
        combined.contains("GlobalRef(\"foo\")"),
        "Should store function address as GlobalRef: {}",
        combined
    );
}

#[test]
fn test_fnptr_init() {
    let code = r#"
int foo(int x) { return x; }
int main() {
    int (*fp)(int) = foo;
    return 0;
}
"#;
    std::fs::write(&tmp_path("test_fnptr_init.c"), code).unwrap();
    let (success, stdout, stderr) = compile_test_file(&tmp_path("test_fnptr_init.c"));
    let combined = format!("{}\n{}", stderr, stdout);
    assert!(success, "FnPtr init should compile: {}", combined);
    assert!(
        combined.contains("GlobalRef(\"foo\")"),
        "Should store function address as GlobalRef: {}",
        combined
    );
}

#[test]
fn test_fnptr_indirect_call() {
    let code = r#"
int foo(int x) { return x; }
int main() {
    int (*fp)(int) = foo;
    int result = fp(42);
    return result;
}
"#;
    std::fs::write(&tmp_path("test_fnptr_icall.c"), code).unwrap();
    let (success, stdout, stderr) = compile_test_file(&tmp_path("test_fnptr_icall.c"));
    let combined = format!("{}\n{}", stderr, stdout);
    assert!(success, "FnPtr indirect call should compile: {}", combined);
    assert!(
        combined.contains("call_indirect"),
        "Should emit call_indirect IR: {}",
        combined
    );
}

#[test]
fn test_fnptr_as_argument() {
    let code = r#"
int double_it(int x) { return x + x; }
int apply(int (*f)(int), int x) {
    return f(x);
}
int main() {
    int result = apply(double_it, 21);
    return result;
}
"#;
    std::fs::write(&tmp_path("test_fnptr_arg.c"), code).unwrap();
    let (success, stdout, stderr) = compile_test_file(&tmp_path("test_fnptr_arg.c"));
    let combined = format!("{}\n{}", stderr, stdout);
    assert!(success, "FnPtr as argument should compile: {}", combined);
    assert!(
        combined.contains("call_indirect"),
        "apply() should emit call_indirect: {}",
        combined
    );
    assert!(
        combined.contains("GlobalRef(\"double_it\")"),
        "Should pass double_it as GlobalRef: {}",
        combined
    );
}

#[test]
fn test_fnptr_void_return() {
    let code = r#"
extern int putchar(int);
void greet(int c) { putchar(c); }
int main() {
    void (*fp)(int) = greet;
    fp(65);
    return 0;
}
"#;
    std::fs::write(&tmp_path("test_fnptr_void.c"), code).unwrap();
    let (success, stdout, stderr) = compile_test_file(&tmp_path("test_fnptr_void.c"));
    let combined = format!("{}\n{}", stderr, stdout);
    assert!(
        success,
        "FnPtr with void return should compile: {}",
        combined
    );
    assert!(
        combined.contains("call_indirect"),
        "Should emit call_indirect for void fnptr call: {}",
        combined
    );
}

#[test]
fn test_fnptr_multi_param() {
    let code = r#"
int add(int a, int b) { return a + b; }
int main() {
    int (*fp)(int, int) = add;
    int result = fp(20, 22);
    return result;
}
"#;
    std::fs::write(&tmp_path("test_fnptr_multi.c"), code).unwrap();
    let (success, stdout, stderr) = compile_test_file(&tmp_path("test_fnptr_multi.c"));
    let combined = format!("{}\n{}", stderr, stdout);
    assert!(
        success,
        "FnPtr with multiple params should compile: {}",
        combined
    );
    assert!(
        combined.contains("call_indirect"),
        "Should emit call_indirect: {}",
        combined
    );
}

#[test]
fn test_fnptr_reassignment() {
    let code = r#"
int foo(int x) { return x; }
int bar(int x) { return x + 1; }
int main() {
    int (*fp)(int) = foo;
    fp = bar;
    int result = fp(41);
    return result;
}
"#;
    std::fs::write(&tmp_path("test_fnptr_reassign.c"), code).unwrap();
    let (success, stdout, stderr) = compile_test_file(&tmp_path("test_fnptr_reassign.c"));
    let combined = format!("{}\n{}", stderr, stdout);
    assert!(success, "FnPtr reassignment should compile: {}", combined);
}

#[test]
fn test_fnptr_with_extern() {
    let code = r#"
extern int putchar(int);
int main() {
    int (*fp)(int) = putchar;
    fp(65);
    return 0;
}
"#;
    std::fs::write(&tmp_path("test_fnptr_extern.c"), code).unwrap();
    let (success, stdout, stderr) = compile_test_file(&tmp_path("test_fnptr_extern.c"));
    let combined = format!("{}\n{}", stderr, stdout);
    assert!(
        success,
        "FnPtr with extern function should compile: {}",
        combined
    );
    assert!(
        combined.contains("call_indirect"),
        "Should emit call_indirect: {}",
        combined
    );
}

fn compile_to_asm(path: &str) -> (bool, String, String) {
    let output = Command::new("cargo")
        .args(["run", "--bin", "tpcpu-cc", "--", "--emit", "asm", path])
        .current_dir(workspace_root())
        .output()
        .expect("Failed to run compiler");

    let stdout = String::from_utf8_lossy(&output.stdout).to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();
    let success = output.status.success();

    (success, stdout, stderr)
}

#[test]
fn test_fnptr_asm_call_indirect() {
    let code = r#"
int foo(int x) { return x; }
int main() {
    int (*fp)(int) = foo;
    int result = fp(42);
    return result;
}
"#;
    std::fs::write(&tmp_path("test_fnptr_asm.c"), code).unwrap();
    let (success, stdout, _) = compile_to_asm(&tmp_path("test_fnptr_asm.c"));
    assert!(success, "Should produce ASM");
    
    assert!(
        stdout.contains("__c32__f.foo"),
        "ASM should reference foo via func label: {}",
        stdout
    );
    
    assert!(
        stdout.contains("call"),
        "ASM should contain call instruction: {}",
        stdout
    );
}

#[test]
fn test_fnptr_asm_no_confusion_with_globals() {
    let code = r#"
int g = 42;
int foo(int x) { return x; }
int main() {
    int (*fp)(int) = foo;
    int result = fp(g);
    return result;
}
"#;
    std::fs::write(&tmp_path("test_fnptr_asm_global.c"), code).unwrap();
    let (success, stdout, _) = compile_to_asm(&tmp_path("test_fnptr_asm_global.c"));
    assert!(success, "Should produce ASM");
    
    assert!(
        stdout.contains("__c32__f.foo"),
        "Function should use func label prefix: {}",
        stdout
    );
    
    assert!(
        stdout.contains("__c32__g.g"),
        "Global should use global label prefix: {}",
        stdout
    );
}
