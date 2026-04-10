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

fn temp_dir(prefix: &str) -> PathBuf {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("{}_{}", prefix, nonce));
    fs::create_dir_all(&dir).unwrap();
    dir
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

fn as_trom_path() -> PathBuf {
    workspace_root().join("vendor/TPCPU/distro/roms/as.trom")
}

fn compile_assemble_run(source: &str) -> (String, String) {
    let dir = temp_dir("tpcpu_runtime_e2e");
    let src = dir.join("main.c");
    let asm = dir.join("auto_out.t");
    let emu = dir.join("tpcpu");

    fs::write(&src, source).unwrap();

    let compile = Command::new("cargo")
        .args([
            "run",
            "--quiet",
            "--bin",
            "tpcpu-cc",
            "--",
            "--emit",
            "asm",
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

    let asm_text = fs::read_to_string(&asm).unwrap();
    assert!(
        asm_text.contains("putchar:"),
        "bundled runtime missing in asm\n{}",
        asm_text
    );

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

    (
        String::from_utf8_lossy(&run.stdout).to_string(),
        String::from_utf8_lossy(&run.stderr).to_string(),
    )
}

#[test]
fn runtime_putchar_executes_real_program() {
    let (stdout, stderr) = compile_assemble_run(
        "extern int putchar(int);\n\
         int main() {\n\
             putchar(65);\n\
             putchar(10);\n\
             return 0;\n\
         }\n",
    );

    assert!(
        stdout.contains("A\n"),
        "stdout mismatch\nstdout:\n{}\nstderr:\n{}",
        stdout,
        stderr
    );
}

#[test]
fn runtime_putchar_with_i32_locals_executes_real_program() {
    let (stdout, stderr) = compile_assemble_run(
        "extern int putchar(int);\n\
         int main() {\n\
             int h = 72;\n\
             int i = 105;\n\
             int nl = 10;\n\
             putchar(h);\n\
             putchar(i);\n\
             putchar(nl);\n\
             return 0;\n\
         }\n",
    );

    assert!(
        stdout.contains("Hi\n"),
        "stdout mismatch\nstdout:\n{}\nstderr:\n{}",
        stdout,
        stderr
    );
}

#[test]
fn e2e_ptr_post_increment() {
    
    
    let (stdout, _stderr) = compile_assemble_run(
        "extern int putchar(int);\n\
         int main() {\n\
             int arr[3];\n\
             arr[0] = 65;\n\
             arr[1] = 66;\n\
             arr[2] = 67;\n\
             int *p = arr;\n\
             putchar(*p);\n\
             p++;\n\
             putchar(*p);\n\
             p++;\n\
             putchar(*p);\n\
             putchar(10);\n\
             return 0;\n\
         }\n",
    );
    assert!(
        stdout.contains("ABC\n"),
        "ptr++ should walk through array: stdout={:?}",
        stdout
    );
}

#[test]
fn e2e_ptr_pre_increment() {
    let (stdout, _stderr) = compile_assemble_run(
        "extern int putchar(int);\n\
         int main() {\n\
             int arr[3];\n\
             arr[0] = 65;\n\
             arr[1] = 66;\n\
             arr[2] = 67;\n\
             int *p = arr;\n\
             putchar(*p);\n\
             ++p;\n\
             putchar(*p);\n\
             putchar(10);\n\
             return 0;\n\
         }\n",
    );
    assert!(
        stdout.contains("AB\n"),
        "++p should advance pointer: stdout={:?}",
        stdout
    );
}

#[test]
fn e2e_ptr_post_decrement() {
    let (stdout, _stderr) = compile_assemble_run(
        "extern int putchar(int);\n\
         int main() {\n\
             int arr[3];\n\
             arr[0] = 65;\n\
             arr[1] = 66;\n\
             arr[2] = 67;\n\
             int *p = arr;\n\
             p++;\n\
             p++;\n\
             putchar(*p);\n\
             p--;\n\
             putchar(*p);\n\
             p--;\n\
             putchar(*p);\n\
             putchar(10);\n\
             return 0;\n\
         }\n",
    );
    assert!(
        stdout.contains("CBA\n"),
        "p-- should walk back: stdout={:?}",
        stdout
    );
}

#[test]
fn e2e_ptr_pre_decrement() {
    let (stdout, _stderr) = compile_assemble_run(
        "extern int putchar(int);\n\
         int main() {\n\
             int arr[2];\n\
             arr[0] = 88;\n\
             arr[1] = 89;\n\
             int *p = arr;\n\
             p++;\n\
             putchar(*p);\n\
             --p;\n\
             putchar(*p);\n\
             putchar(10);\n\
             return 0;\n\
         }\n",
    );
    assert!(
        stdout.contains("YX\n"),
        "--p should go back: stdout={:?}",
        stdout
    );
}

#[test]
fn e2e_ptr_inc_char_pointer() {
    
    let (stdout, _stderr) = compile_assemble_run(
        "extern int putchar(int);\n\
         int main() {\n\
             char buf[4];\n\
             buf[0] = 72;\n\
             buf[1] = 105;\n\
             buf[2] = 33;\n\
             buf[3] = 0;\n\
             char *p = buf;\n\
             putchar(*p);\n\
             p++;\n\
             putchar(*p);\n\
             p++;\n\
             putchar(*p);\n\
             putchar(10);\n\
             return 0;\n\
         }\n",
    );
    assert!(
        stdout.contains("Hi!\n"),
        "char ptr++ should advance by 1 byte: stdout={:?}",
        stdout
    );
}

#[test]
fn e2e_int_array_init_list() {
    
    let (stdout, _stderr) = compile_assemble_run(
        "extern int putchar(int);\n\
         int main() {\n\
             int a[] = {65, 66, 67};\n\
             putchar(a[0]);\n\
             putchar(a[1]);\n\
             putchar(a[2]);\n\
             putchar(10);\n\
             return 0;\n\
         }\n",
    );
    assert!(
        stdout.contains("ABC\n"),
        "int array init list should store and read correctly: stdout={:?}",
        stdout
    );
}

#[test]
fn e2e_char_array_from_string_literal() {
    
    let (stdout, _stderr) = compile_assemble_run(
        "extern int putchar(int);\n\
         int main() {\n\
             char s[] = \"Hi!\";\n\
             putchar(s[0]);\n\
             putchar(s[1]);\n\
             putchar(s[2]);\n\
             putchar(10);\n\
             return 0;\n\
         }\n",
    );
    assert!(
        stdout.contains("Hi!\n"),
        "char s[] from string literal should work: stdout={:?}",
        stdout
    );
}

#[test]
fn e2e_init_list_with_ptr_walk() {
    
    let (stdout, _stderr) = compile_assemble_run(
        "extern int putchar(int);\n\
         int main() {\n\
             int letters[] = {79, 75, 10};\n\
             int *p = letters;\n\
             putchar(*p);\n\
             p++;\n\
             putchar(*p);\n\
             p++;\n\
             putchar(*p);\n\
             return 0;\n\
         }\n",
    );
    assert!(
        stdout.contains("OK\n"),
        "init list + ptr++ combo should work: stdout={:?}",
        stdout
    );
}

#[test]
fn e2e_char_array_strlen_manual() {
    
    let (stdout, _stderr) = compile_assemble_run(
        "extern int putchar(int);\n\
         int main() {\n\
             char s[] = \"abcd\";\n\
             char *p = s;\n\
             int len = 0;\n\
             while (*p != 0) {\n\
                 len++;\n\
                 p++;\n\
             }\n\
             putchar(48 + len);\n\
             putchar(10);\n\
             return 0;\n\
         }\n",
    );
    assert!(
        stdout.contains("4\n"),
        "manual strlen via ptr++ on char s[] should give 4: stdout={:?}",
        stdout
    );
}

#[test]
fn e2e_char_array_truncation() {
    
    let (stdout, _stderr) = compile_assemble_run(
        "extern int putchar(int);\n\
         int main() {\n\
             char s[2] = \"AB\";\n\
             putchar(s[0]);\n\
             putchar(s[1]);\n\
             putchar(10);\n\
             return 0;\n\
         }\n",
    );
    assert!(
        stdout.contains("AB\n"),
        "char s[2] = \"AB\" should truncate without NUL: stdout={:?}",
        stdout
    );
}

#[test]
fn e2e_ptr_pre_inc_return_value() {
    
    let (stdout, _stderr) = compile_assemble_run(
        "extern int putchar(int);\n\
         int main() {\n\
             int arr[3];\n\
             arr[0] = 65;\n\
             arr[1] = 66;\n\
             arr[2] = 67;\n\
             int *p = arr;\n\
             int val = *++p;\n\
             putchar(val);\n\
             putchar(10);\n\
             return 0;\n\
         }\n",
    );
    assert!(
        stdout.contains("B\n"),
        "*++p should give arr[1]=66='B': stdout={:?}",
        stdout
    );
}

#[test]
fn e2e_ptr_post_inc_return_value() {
    
    let (stdout, _stderr) = compile_assemble_run(
        "extern int putchar(int);\n\
         int main() {\n\
             int arr[3];\n\
             arr[0] = 65;\n\
             arr[1] = 66;\n\
             arr[2] = 67;\n\
             int *p = arr;\n\
             int val = *p++;\n\
             putchar(val);\n\
             putchar(*p);\n\
             putchar(10);\n\
             return 0;\n\
         }\n",
    );
    assert!(
        stdout.contains("AB\n"),
        "*p++ should give old val='A', then p points to 'B': stdout={:?}",
        stdout
    );
}
