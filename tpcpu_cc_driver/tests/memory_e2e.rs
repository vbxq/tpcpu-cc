use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;
use std::time::{SystemTime, UNIX_EPOCH};

struct Toolchain {
    emulator: PathBuf,
}

struct E2eCase {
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
        let dir = temp_dir("tpcpu_memory_tools");
        let emulator = dir.join("tpcpu");
        build_tool(
            &emulator,
            &root.join("vendor/TPCPU/distro/opt/faster_pc_emulator_linux.c"),
            &["-O2", "-lm", "-lpthread"],
        );
        Toolchain { emulator }
    })
}

fn compile_to_asm(source: &Path, output: &Path) {
    let compile = Command::new(env!("CARGO_BIN_EXE_tpcpu-cc"))
        .args([
            "--emit",
            "asm",
            "--runtime",
            "minimal",
            source.to_str().unwrap(),
            "--output",
            output.to_str().unwrap(),
        ])
        .output()
        .expect("run tpcpu-cc");
    assert!(
        compile.status.success(),
        "compiler failed for {}\nstdout:\n{}\nstderr:\n{}",
        source.display(),
        String::from_utf8_lossy(&compile.stdout),
        String::from_utf8_lossy(&compile.stderr)
    );
}

fn assemble_and_run(asm_path: &Path) -> String {
    let tools = toolchain();
    let dir = asm_path.parent().unwrap();

    let auto_out_t = dir.join("auto_out.t");
    if asm_path != auto_out_t {
        fs::copy(asm_path, &auto_out_t).expect("copy asm to auto_out.t");
    }
    let assemble = Command::new(&tools.emulator)
        .arg(as_trom_path())
        .current_dir(dir)
        .output()
        .expect("run assembler");
    assert!(
        assemble.status.success(),
        "assembler failed for {}\nassembler output:\n{}",
        asm_path.display(),
        String::from_utf8_lossy(&assemble.stdout),
    );

    let rom = dir.join("auto_out.bin");
    assert!(
        rom.exists(),
        "assembler did not produce auto_out.bin for {}",
        asm_path.display()
    );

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

fn memory_cases() -> &'static [E2eCase] {
    &[
        E2eCase {
            name: "pointers",
            expected_stdout: "P\n",
        },
        E2eCase {
            name: "structs",
            expected_stdout: "S\n",
        },
    ]
}

#[test]
fn pointer_and_struct_corpus_examples_are_e2e_stable() {
    let root = workspace_root();
    let corpus_dir = root.join("examples/corpus");

    for case in memory_cases() {
        let dir = temp_dir(&format!("tpcpu_memory_{}", case.name));
        let asm = dir.join(format!("{}.t", case.name));
        let source = corpus_dir.join(format!("{}.c", case.name));

        assert!(
            source.exists(),
            "missing corpus source {}",
            source.display()
        );
        compile_to_asm(&source, &asm);
        let stdout = assemble_and_run(&asm);
        assert_eq!(
            stdout, case.expected_stdout,
            "stdout mismatch for {}",
            case.name
        );
    }
}
