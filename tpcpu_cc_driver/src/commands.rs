//! Subcommand: `tpcpu-cc build`.

use anyhow::{bail, Context, Result};
use c32_backend_tpcpu::{emit_program, BackendOptions};
use c32_ir_print;
use c32_libc_tpcpu::Target;
use c32_runtime_tpcpu_min::bundle_for_program;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::path::PathBuf;
use std::process::Command;
use std::sync::Arc;
use std::time::Instant;

use crate::libc_deps::libc_deps_for_sources;
use crate::progress::BuildProgress;
use crate::render::print_diagnostics;
use crate::tools::{ensure_bootstrap_assembler, ensure_emulator, find_libc_dir, find_vendor_file};
use crate::{cli_target, runtime_mode, CliEmitMode, CliRuntimeMode, CliTarget};
use tpcpu_cc_driver::compile::compile_multi_with_progress;

pub(crate) fn cmd_build(
    inputs: &[String],
    target: &CliTarget,
    runtime: &CliRuntimeMode,
    no_libc: bool,
    output: &str,
    emit: &CliEmitMode,
    optimize: bool,
    fast_asm: bool,
    defines: &[String],
    includes: &[String],
) -> Result<()> {
    if inputs.is_empty() {
        bail!("no input files");
    }
    let tgt = cli_target(target);

    let work_dir = PathBuf::from(".tpcpu/work");
    std::fs::create_dir_all(&work_dir)?;

    let needs_assemble = matches!(emit, CliEmitMode::Bin);
    let needs_emulator = needs_assemble && !fast_asm;

    let emu_bin_path = PathBuf::from(".tpcpu/bin/tpcpu_emu");
    let emu_first_time = needs_emulator && !emu_bin_path.exists();

    let total_steps = match (needs_assemble, emu_first_time, optimize && needs_assemble) {
        (false, _, _) => 1,        // emit asm/c32: just Compile
        (true, false, false) => 2, // Compile + Assemble
        (true, false, true) => 3,  // Compile + Assemble + Optimize
        (true, true, false) => 3,  // Emulator + Compile + Assemble
        (true, true, true) => 4,   // Emulator + Compile + Assemble + Optimize
    };

    let progress = BuildProgress::new(total_steps);
    let mut step = 0;

    if emu_first_time {
        step += 1;
        progress.step_update(step, "Emulator", "compiling (first time)...");
        let emu_start = Instant::now();
        let emulator = ensure_emulator(false)?;
        let emu_elapsed = emu_start.elapsed().as_secs_f64();
        progress.step_finish(step, "Emulator", &format!("{:.1}s (one-time)", emu_elapsed));
        unsafe { std::env::set_var("__TPCPU_EMU_PATH", emulator.to_string_lossy().as_ref()); }
    } else if needs_emulator {
        let emulator = ensure_emulator(false)?;
        unsafe { std::env::set_var("__TPCPU_EMU_PATH", emulator.to_string_lossy().as_ref()); }
    }

    step += 1;
    let compile_step = step;

    let mut all_sources: Vec<String> = inputs.to_vec();
    if !no_libc {
        if let Some(libc_dir) = find_libc_dir() {
            let libc_files = libc_deps_for_sources(inputs, &libc_dir, tgt);
            for path in &libc_files {
                all_sources.push(path.to_string_lossy().to_string());
            }
        } else {
            eprintln!("warning: could not find libc/ directory, building without libc");
        }
    }

    let n_total = all_sources.len();
    let compile_start = Instant::now();

    let progress_ref = Arc::new(progress);
    let progress_for_cb = Arc::clone(&progress_ref);
    let cb_step = compile_step;
    let on_file_compiled = Box::new(
        move |idx: usize, total: usize, filename: &str, functions: &[String]| {
            progress_for_cb.compile_file(cb_step, idx, total, filename, functions);
        },
    );

    let mut compile_defines = defines.to_vec();
    if tgt == Target::Phobos && !compile_defines.iter().any(|d| d == "__PHOBOS__") {
        compile_defines.push("__PHOBOS__".to_string());
    }

    let compile_result = compile_multi_with_progress(
        &all_sources,
        &compile_defines,
        includes,
        Some(on_file_compiled),
    );

    print_diagnostics(&compile_result.diagnostics);

    if !compile_result.success {
        progress_ref.failed();
        bail!("compilation failed");
    }

    let program = compile_result
        .program
        .as_ref()
        .context("no program produced")?;
    let runtime_kind = runtime_mode(runtime);

    if matches!(emit, CliEmitMode::C32) {
        let compile_elapsed = compile_start.elapsed().as_secs_f64();
        progress_ref.step_finish(
            compile_step,
            "Compile",
            &format!("{} files    {:.1}s", n_total, compile_elapsed),
        );
        let ir = c32_ir_print::format_program(program);
        std::fs::write(output, &ir)?;
        let size = ir.len() as u64;
        let output_name = std::path::Path::new(output)
            .file_name()
            .and_then(|f| f.to_str())
            .unwrap_or(output);
        progress_ref.done(output_name, size);
        return Ok(());
    }

    let rt = bundle_for_program(program, runtime_kind, tgt);
    let pragmas = &compile_result.pragmas;
    let options = BackendOptions {
        entry_function: Some("main".to_string()),
        emit_heap_init: matches!(runtime_kind, c32_runtime_tpcpu_min::RuntimeMode::Minimal)
            && !no_libc,
        mem_pow2: pragmas.mem_pow2.unwrap_or(match tgt {
            Target::Standalone => 24,
            Target::Phobos => 29,
        }),
        stack_size: pragmas
            .stacksize
            .unwrap_or(c32_backend_tpcpu::abi::DEFAULT_STACK_SIZE),
        init_fixed_prec: pragmas
            .init_fixedprec
            .unwrap_or(c32_backend_tpcpu::abi::DEFAULT_FIXED_PREC),
        target: tgt,
        optimize,
        ..BackendOptions::default()
    };

    let mut asm = emit_program(program, &options).context("backend error")?;
    if !rt.asm.is_empty() {
        if !asm.ends_with('\n') {
            asm.push('\n');
        }
        asm.push('\n');
        asm.push_str(&rt.asm);
    }
    if !asm.ends_with('\n') {
        asm.push('\n');
    }
    asm.push_str(&format!(
        "\n__c32__stack_start:\n::+({})\n__c32__heap_start:\n",
        options.stack_size
    ));

    asm = strip_asm_comments(&asm);

    let compile_elapsed = compile_start.elapsed().as_secs_f64();
    progress_ref.step_finish(
        compile_step,
        "Compile",
        &format!("{} files    {:.1}s", n_total, compile_elapsed),
    );

    if matches!(emit, CliEmitMode::Asm) {
        std::fs::write(output, &asm)?;
        let size = asm.len() as u64;
        let output_name = std::path::Path::new(output)
            .file_name()
            .and_then(|f| f.to_str())
            .unwrap_or(output);
        progress_ref.done(output_name, size);
        return Ok(());
    }

    step += 1;
    let asm_path = work_dir.join("auto_out.t");
    std::fs::write(&asm_path, &asm)?;

    let mut hasher = DefaultHasher::new();
    asm.hash(&mut hasher);
    fast_asm.hash(&mut hasher);
    let asm_hash = format!("{:016x}", hasher.finish());
    let cache_dir = PathBuf::from(".tpcpu/cache");
    std::fs::create_dir_all(&cache_dir)?;
    let cached_bin = cache_dir.join(format!("{}.bin", asm_hash));

    if cached_bin.exists() {
        progress_ref.step_finish(step, "Assemble", "cached");
        std::fs::copy(&cached_bin, output)?;
    } else if fast_asm {
        progress_ref.step_update(step, "Assemble", "bootstrap assembler");
        let asm_start = Instant::now();

        let bootstrap = ensure_bootstrap_assembler()?;
        let assemble = Command::new(&bootstrap)
            .arg("auto_out.t")
            .current_dir(&work_dir)
            .output()
            .context("failed to run bootstrap assembler")?;
        if !assemble.status.success() {
            progress_ref.failed();
            let stderr = String::from_utf8_lossy(&assemble.stderr);
            let stdout = String::from_utf8_lossy(&assemble.stdout);
            let msg = format!("{}{}", stdout, stderr).trim().to_string();
            if msg.contains("Unknown identifier") {
                bail!(
                    "bootstrap assembler failed: {}\nhint: bootstrap assembler has limited instruction support. Try --trom-asm for full instruction support.",
                    msg
                );
            }
            bail!("bootstrap assembler failed:\n{}", msg);
        }

        let assembled = work_dir.join("stage1.bin");
        if !assembled.exists() {
            progress_ref.failed();
            bail!("bootstrap assembler did not produce stage1.bin");
        }

        std::fs::copy(&assembled, &cached_bin)?;
        std::fs::copy(&assembled, output)?;

        let asm_elapsed = asm_start.elapsed().as_secs_f64();
        progress_ref.step_finish(step, "Assemble", &format!("{:.1}s (fast)", asm_elapsed));
    } else {
        let asm_size_kb = asm.len() / 1024;
        let detail = if optimize {
            format!("as.trom + optimizer ({}K ASM)", asm_size_kb)
        } else {
            format!("as.trom ({}K ASM)", asm_size_kb)
        };
        progress_ref.step_update(step, "Assemble", &detail);
        let asm_start = Instant::now();

        let emulator_path = std::env::var("__TPCPU_EMU_PATH")
            .map(PathBuf::from)
            .unwrap_or_else(|_| PathBuf::from(".tpcpu/bin/tpcpu_emu"));
        let as_trom = find_vendor_file("vendor/TPCPU/distro/roms/as.trom")?;

        let status = Command::new(&emulator_path)
            .arg(&as_trom)
            .current_dir(&work_dir)
            .stdout(std::process::Stdio::inherit())
            .stderr(std::process::Stdio::inherit())
            .status()
            .context("failed to run assembler")?;
        if !status.success() {
            progress_ref.failed();
            bail!("assembler failed (exit code {:?})", status.code());
        }

        let assembled = work_dir.join("auto_out.bin");
        if !assembled.exists() {
            progress_ref.failed();
            bail!("assembler did not produce auto_out.bin");
        }

        std::fs::copy(&assembled, &cached_bin)?;
        std::fs::copy(&assembled, output)?;

        let asm_elapsed = asm_start.elapsed().as_secs_f64();
        let suffix = if optimize { " (optimized)" } else { "" };
        progress_ref.step_finish(step, "Assemble", &format!("{:.1}s{}", asm_elapsed, suffix));
    }

    let size = std::fs::metadata(output).map(|m| m.len()).unwrap_or(0);
    let output_name = std::path::Path::new(output)
        .file_name()
        .and_then(|f| f.to_str())
        .unwrap_or(output);
    progress_ref.done(output_name, size);

    Ok(())
}

fn strip_asm_comments(asm: &str) -> String {
    let mut out = String::with_capacity(asm.len());
    let mut prev_blank = false;
    for line in asm.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("//") {
            continue;
        }
        if trimmed.is_empty() {
            if prev_blank {
                continue;
            }
            prev_blank = true;
        } else {
            prev_blank = false;
        }
        out.push_str(line);
        out.push('\n');
    }
    out
}
