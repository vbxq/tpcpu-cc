//! Build script: embed libc, include, and vendor files into the binary.
use std::fs;
use std::path::{Path, PathBuf};

fn main() {
    let out_dir = std::env::var("OUT_DIR").unwrap();
    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").unwrap();
    let root = PathBuf::from(&manifest_dir).join("..").canonicalize().unwrap();

    let mut entries: Vec<(String, PathBuf)> = Vec::new();

    // libc/*.c
    collect_dir(&root.join("libc"), "libc", &["c"], &mut entries);

    // include/*.h
    collect_dir(&root.join("include"), "include", &["h"], &mut entries);

    // Vendor: bootstrap assembler + emulator source
    for rel in &[
        "vendor/TPCPU/distro/sources/bootstrap_assembler.c",
        "vendor/TPCPU/distro/opt/faster_pc_emulator_linux.c",
        "vendor/TPCPU/distro/roms/as.trom",
        "vendor/TPCPU/distro/roms/as.trom.sha256sum",
    ] {
        let abs = root.join(rel);
        if abs.exists() {
            entries.push((rel.replace('\\', "/"), abs.canonicalize().unwrap()));
        }
    }

    // Vendor: full phobos_workstation tree
    collect_tree(
        &root.join("vendor/TPCPU/distro/phobos_workstation"),
        "vendor/TPCPU/distro/phobos_workstation",
        &mut entries,
    );

    for (_, abs) in &entries {
        println!("cargo:rerun-if-changed={}", abs.display());
    }
    println!("cargo:rerun-if-changed={}", root.join("libc").display());
    println!("cargo:rerun-if-changed={}", root.join("include").display());

    let mut code = String::from(
        "/// Embedded (key, bytes) pairs bundled into the binary at compile time.\n\
         pub static EMBEDDED_FILES: &[(&str, &[u8])] = &[\n",
    );
    for (key, abs) in &entries {
        let abs_str = abs.to_str().expect("non-UTF-8 path");
        code.push_str(&format!("    ({key:?}, include_bytes!({abs_str:?})),\n"));
    }
    code.push_str("];\n");

    let out_path = Path::new(&out_dir).join("embedded_files.rs");
    fs::write(out_path, code).unwrap();
}

/// Collect files with matching extensions from a flat directory.
fn collect_dir(dir: &Path, prefix: &str, exts: &[&str], entries: &mut Vec<(String, PathBuf)>) {
    if !dir.exists() {
        return;
    }
    let mut files: Vec<_> = fs::read_dir(dir)
        .unwrap()
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| {
            p.is_file() && {
                let ext = p.extension().and_then(|e| e.to_str()).unwrap_or("");
                exts.contains(&ext)
            }
        })
        .collect();
    files.sort();
    for path in files {
        let fname = path.file_name().unwrap().to_str().unwrap();
        let key = format!("{}/{}", prefix, fname);
        entries.push((key, path.canonicalize().unwrap()));
    }
}

/// Recursively collect all files from a directory tree.
fn collect_tree(dir: &Path, prefix: &str, entries: &mut Vec<(String, PathBuf)>) {
    if !dir.exists() {
        return;
    }
    let mut children: Vec<_> = fs::read_dir(dir)
        .unwrap()
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .collect();
    children.sort();
    for path in children {
        let name = path.file_name().unwrap().to_str().unwrap();
        let key = format!("{}/{}", prefix, name);
        if path.is_dir() {
            collect_tree(&path, &key, entries);
        } else if path.is_file() {
            entries.push((key, path.canonicalize().unwrap()));
        }
    }
}
