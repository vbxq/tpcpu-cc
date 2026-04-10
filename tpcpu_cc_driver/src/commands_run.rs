//! Subcommands: `tpcpu-cc run` and `tpcpu-cc phobos`.

use anyhow::{bail, Context, Result};
use std::path::PathBuf;
use std::process::Command;

use crate::commands::cmd_build;
use crate::tools::{ensure_emulator, find_vendor_file};
use crate::{CliEmitMode, CliRuntimeMode, CliTarget};

pub(crate) fn cmd_run(
    inputs: &[String],
    target: &CliTarget,
    runtime: &CliRuntimeMode,
    no_libc: bool,
    optimize: bool,
    fast_asm: bool,
    defines: &[String],
    includes: &[String],
) -> Result<()> {
    let tmp_dir = std::env::temp_dir().join(format!(
        "tpcpu_run_{}",
        std::process::id()
    ));
    std::fs::create_dir_all(&tmp_dir)?;
    let output = tmp_dir.join("program.bin");
    let output_str = output.to_string_lossy().to_string();

    cmd_build(inputs, target, runtime, no_libc, &output_str, &CliEmitMode::Bin, optimize, fast_asm, defines, includes)?;

    let emulator = ensure_emulator(false)?;

    let status = Command::new(&emulator)
        .arg(&output)
        .stdin(std::process::Stdio::inherit())
        .stdout(std::process::Stdio::inherit())
        .stderr(std::process::Stdio::inherit())
        .status()
        .context("failed to run emulator")?;

    let _ = std::fs::remove_dir_all(&tmp_dir);

    std::process::exit(status.code().unwrap_or(1));
}


pub(crate) fn cmd_phobos(bin: Option<&str>, verbose: bool) -> Result<()> {
    let emulator = ensure_emulator(verbose)?;

    match bin {
        None => {
            let kernel = find_vendor_file("vendor/TPCPU/distro/phobos_workstation/kernel.trom")?;
            let workstation_dir = kernel.parent().unwrap().to_path_buf();
            let status = Command::new(&emulator)
                .arg(&kernel)
                .current_dir(&workstation_dir)
                .stdin(std::process::Stdio::inherit())
                .stdout(std::process::Stdio::inherit())
                .stderr(std::process::Stdio::inherit())
                .status()
                .context("failed to run Phobos emulator")?;
            std::process::exit(status.code().unwrap_or(1));
        }
        Some(b) => {
            let bin_path = PathBuf::from(b);
            if !bin_path.exists() {
                bail!("binary not found: {}", b);
            }
            let status = Command::new(&emulator)
                .arg(&bin_path)
                .stdin(std::process::Stdio::inherit())
                .stdout(std::process::Stdio::inherit())
                .stderr(std::process::Stdio::inherit())
                .status()
                .context("failed to run emulator")?;
            std::process::exit(status.code().unwrap_or(1));
        }
    }
}
