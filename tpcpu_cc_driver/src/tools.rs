//! Tool caching and discovery (bootstrap assembler, emulator, libc, vendor files).

use anyhow::{bail, Context, Result};
use std::path::{Path, PathBuf};
use std::process::Command;

pub(crate) fn ensure_tool(
    cache_name: &str,
    source_relative: &str,
    extra_flags: &[&str],
    verbose: bool,
) -> Result<PathBuf> {
    let bin_dir = std::env::current_dir()?.join(".tpcpu/bin");
    std::fs::create_dir_all(&bin_dir)?;
    let tool_path = bin_dir.join(cache_name);

    let source = find_vendor_file(source_relative)?;

    let needs_build = if tool_path.exists() {
        let src_mod = std::fs::metadata(&source)?.modified()?;
        let tool_mod = std::fs::metadata(&tool_path)?.modified()?;
        src_mod > tool_mod
    } else {
        true
    };

    if needs_build {
        if verbose {
            eprintln!("Building {} from {}...", cache_name, source.display());
        }
        let mut cmd = Command::new("cc");
        cmd.arg(&source).arg("-o").arg(&tool_path).arg("-O2");
        for flag in extra_flags {
            cmd.arg(flag);
        }
        let out = cmd.output().context("failed to run cc")?;
        if !out.status.success() {
            bail!(
                "failed to compile {}:\n{}",
                cache_name,
                String::from_utf8_lossy(&out.stderr)
            );
        }
    }

    Ok(tool_path)
}

pub(crate) fn ensure_bootstrap_assembler() -> Result<PathBuf> {
    ensure_tool(
        "bootstrap_as",
        "vendor/TPCPU/distro/sources/bootstrap_assembler.c",
        &[],
        false,
    )
}

pub(crate) fn ensure_emulator(verbose: bool) -> Result<PathBuf> {
    ensure_tool(
        "tpcpu_emu",
        "vendor/TPCPU/distro/opt/faster_pc_emulator_linux.c",
        &["-lm", "-lpthread"],
        verbose,
    )
}

pub(crate) fn find_vendor_file(relative: &str) -> Result<PathBuf> {
    if let Ok(exe) = std::env::current_exe() {
        let mut dir = exe.parent().map(|p| p.to_path_buf());
        for _ in 0..5 {
            if let Some(ref d) = dir {
                let candidate = d.join(relative);
                if candidate.exists() {
                    return Ok(candidate);
                }
                dir = d.parent().map(|p| p.to_path_buf());
            }
        }
    }
    let cwd = PathBuf::from(relative);
    if cwd.exists() {
        return Ok(cwd);
    }
    // Fallback: extract embedded files to the data directory and look there.
    if let Ok(data_dir) = crate::embedded::ensure_data_dir() {
        let candidate = relative
            .split('/')
            .fold(data_dir, |acc, part| acc.join(part));
        if candidate.exists() {
            return Ok(candidate);
        }
    }
    bail!("could not find {}", relative);
}

pub(crate) fn find_libc_dir() -> Option<PathBuf> {
    if let Ok(dir) = std::env::var("TPCPU_CC_LIBC") {
        let p = PathBuf::from(dir);
        if p.exists() {
            return Some(p);
        }
    }
    if let Ok(exe) = std::env::current_exe() {
        let mut dir = exe.parent().map(|p| p.to_path_buf());
        for _ in 0..5 {
            if let Some(ref d) = dir {
                let candidate = d.join("libc");
                if candidate.join("stdio.c").exists() {
                    return Some(std::fs::canonicalize(&candidate).unwrap_or(candidate));
                }
                dir = d.parent().map(|p| p.to_path_buf());
            }
        }
    }
    let cwd = Path::new("libc");
    if cwd.join("stdio.c").exists() {
        return Some(std::fs::canonicalize(cwd).unwrap_or_else(|_| cwd.to_path_buf()));
    }
    // Fallback: extract embedded files to the data directory and look there.
    if let Ok(data_dir) = crate::embedded::ensure_data_dir() {
        let candidate = data_dir.join("libc");
        if candidate.join("stdio.c").exists() {
            return Some(candidate);
        }
    }
    None
}
