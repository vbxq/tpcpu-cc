//! Legacy compile mode (backward compatible, no subcommand).

use c32_backend_tpcpu::{emit_program, BackendOptions};
use c32_ir_print;
use c32_libc_tpcpu::Target;
use c32_runtime_tpcpu_min::bundle_for_program;

use crate::render::print_diagnostics;
use crate::{cli_target, runtime_mode, Cli, EmitMode};
use tpcpu_cc_driver::compile::{compile, compile_multi};

pub(crate) fn legacy_compile(cli: &Cli) {
    if cli.inputs.is_empty() {
        eprintln!("error: no input files");
        std::process::exit(1);
    }

    if cli.verbose {
        eprintln!(
            "Compiling {} file(s): {} (target: {:?})...",
            cli.inputs.len(),
            cli.inputs.join(", "),
            cli.target
        );
    }

    let result = if cli.inputs.len() == 1 {
        compile(&cli.inputs[0], &[], &[])
    } else {
        compile_multi(&cli.inputs, &[], &[])
    };

    print_diagnostics(&result.diagnostics);

    if result.success {
        if cli.verbose {
            eprintln!("Compilation successful.");
            eprintln!(
                "Found {} top-level declarations:",
                result.top_level_decls.len()
            );
            for decl in &result.top_level_decls {
                let name = decl.name.as_deref().unwrap_or("<anonymous>");
                eprintln!("  - {:?}: {}", decl.kind, name);
            }
        }

        if let Some(program) = &result.program {
            let rendered = match cli.emit {
                EmitMode::C32 => {
                    if cli.verbose {
                        eprintln!("\nC32 IR");
                    }
                    c32_ir_print::format_program(program)
                }
                EmitMode::Asm => {
                    if cli.verbose {
                        eprintln!("\nTPCPU ASM");
                    }
                    let target = cli_target(&cli.target);
                    let runtime = bundle_for_program(program, runtime_mode(&cli.runtime), target);
                    let pragmas = &result.pragmas;
                    let options = BackendOptions {
                        entry_function: Some("main".to_string()),
                        emit_heap_init: runtime.needs_heap_init,
                        mem_pow2: pragmas.mem_pow2.unwrap_or(match target {
                            Target::Standalone => 24,
                            Target::Phobos => 29,
                        }),
                        stack_size: pragmas
                            .stacksize
                            .unwrap_or(c32_backend_tpcpu::abi::DEFAULT_STACK_SIZE),
                        init_fixed_prec: pragmas
                            .init_fixedprec
                            .unwrap_or(c32_backend_tpcpu::abi::DEFAULT_FIXED_PREC),
                        target,
                        ..BackendOptions::default()
                    };
                    match emit_program(program, &options) {
                        Ok(mut asm) => {
                            if !runtime.asm.is_empty() {
                                if !asm.ends_with('\n') {
                                    asm.push('\n');
                                }
                                asm.push('\n');
                                asm.push_str(&runtime.asm);
                            }
                            if !asm.ends_with('\n') {
                                asm.push('\n');
                            }
                            asm.push_str(&format!(
                                "\n__c32__stack_start:\n::+({})\n__c32__heap_start:\n",
                                options.stack_size
                            ));
                            if cli.verbose && !runtime.symbols.is_empty() {
                                eprintln!(
                                    "Bundled runtime symbols (target={:?}): {}",
                                    target,
                                    runtime.symbols.join(", ")
                                );
                            }
                            asm
                        }
                        Err(err) => {
                            eprintln!("Backend error: {}", err);
                            std::process::exit(1);
                        }
                    }
                }
            };

            if let Some(ref output) = cli.output {
                if let Err(err) = std::fs::write(output, &rendered) {
                    eprintln!("Failed to write {}: {}", output, err);
                    std::process::exit(1);
                }
                if cli.verbose {
                    eprintln!("Wrote {}", output);
                }
            } else {
                println!("{}", rendered);
            }
        }
    } else {
        eprintln!("Compilation failed.");
        std::process::exit(1);
    }
}
