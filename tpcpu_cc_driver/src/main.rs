//! TPCPU C Compiler Main entry point

mod cmd_new;
mod commands;
mod commands_run;
mod embedded;
mod legacy;
mod libc_deps;
mod progress;
mod render;
mod tools;

use c32_libc_tpcpu::Target;
use c32_runtime_tpcpu_min::RuntimeMode;
use clap::{Parser, Subcommand};
use cmd_new::cmd_new;
use commands::cmd_build;
use commands_run::{cmd_phobos, cmd_run};
use legacy::legacy_compile;
use tools::{find_libc_dir, find_vendor_file};

#[derive(clap::ValueEnum, Clone, Debug)]
enum CliEmitMode {
    Bin,
    Asm,
    C32,
}

#[derive(clap::ValueEnum, Clone, Debug)]
enum EmitMode {
    Asm,
    C32,
}

#[derive(clap::ValueEnum, Clone, Debug)]
enum CliRuntimeMode {
    None,
    Minimal,
}

#[derive(clap::ValueEnum, Clone, Debug, Default)]
enum CliTarget {
    #[default]
    Standalone,
    Phobos,
}

/// TPCPU C Compiler - C99 to TPCPU assembly
#[derive(Parser, Debug)]
#[command(name = "tpcpu-cc")]
#[command(version = "0.1.0")]
#[command(about = "TPCPU C Compiler - C99 to TPCPU assembly")]
#[command(disable_help_flag = true, disable_help_subcommand = true)]
struct Cli {
    #[arg(long, short)]
    help: bool,
    #[command(subcommand)]
    command: Option<Commands>,
    #[arg(global = false)]
    inputs: Vec<String>,
    #[arg(short, long)]
    output: Option<String>,
    #[arg(short, long, global = true)]
    verbose: bool,
    #[arg(long, value_enum, default_value = "c32")]
    emit: EmitMode,
    #[arg(long, value_enum, default_value = "minimal")]
    runtime: CliRuntimeMode,
    #[arg(long, value_enum, default_value = "standalone")]
    target: CliTarget,
    #[arg(long = "libc-path")]
    libc_path: bool,
    #[arg(long = "phobos-bin-path")]
    phobos_bin_path: bool,
}

#[derive(Subcommand, Debug)]
enum Commands {
    New {
        name: String,
        /// Target platform [default: standalone]
        #[arg(long, value_enum, default_value = "standalone")]
        target: CliTarget,
    },
    Build {
        inputs: Vec<String>,
        #[arg(long, value_enum, default_value = "standalone")]
        target: CliTarget,
        #[arg(long, value_enum, default_value = "minimal")]
        runtime: CliRuntimeMode,
        #[arg(long)]
        no_libc: bool,
        #[arg(short, long)]
        output: Option<String>,
        #[arg(short = 'D', long = "define")]
        defines: Vec<String>,
        #[arg(short = 'I', long = "include")]
        includes: Vec<String>,
        #[arg(long, value_enum, default_value = "bin")]
        emit: CliEmitMode,
        #[arg(long)]
        optimize: bool,
        #[arg(long)]
        trom_asm: bool,
    },
    Run {
        inputs: Vec<String>,
        #[arg(long, value_enum, default_value = "standalone")]
        target: CliTarget,
        #[arg(long, value_enum, default_value = "minimal")]
        runtime: CliRuntimeMode,
        #[arg(long)]
        no_libc: bool,
        #[arg(long)]
        optimize: bool,
        #[arg(long)]
        trom_asm: bool,
        #[arg(short = 'D', long = "define")]
        defines: Vec<String>,
        #[arg(short = 'I', long = "include")]
        includes: Vec<String>,
    },
    Phobos {
        bin: Option<String>,
    },
}

fn print_help() {
    eprintln!(
        "\
TPCPU C Compiler

USAGE:
    tpcpu-cc <COMMAND> [FILES] [OPTIONS]

COMMANDS:
    new <name>      Create a new project (add --target phobos for a Phobos project)
    build <files>   Compile source files to binary
    run <file>      Compile and run a single file in the emulator
    phobos          Boot Phobos Workstation

OPTIONS:
    --target <t>    Target: standalone (default) or phobos
    --runtime <r>   Runtime: minimal (default) or none
    --emit <mode>   Output: bin (default), asm, c32
    -o <file>       Output file name
    -D <name>       Define preprocessor macro
    -I <dir>        Add include directory
    --no-libc       Don't link libc
    --optimize      Enable assembler peephole optimizer (requires --trom-asm)
    --trom-asm      Use TROM assembler (slower, supports --optimize)

EXAMPLES:
    tpcpu-cc new hello                  Create new project
    tpcpu-cc build main.c               Build for standalone
    tpcpu-cc run main.c                 Build and run
    tpcpu-cc build *.c --target phobos  Build for Phobos
    tpcpu-cc build main.c --emit asm    Output TPCPU assembly
    tpcpu-cc build main.c --emit c32    Output C32 IR
    tpcpu-cc build *.c --trom-asm       Use full TROM assembler
    tpcpu-cc build *.c --optimize       With peephole optimizer"
    );
}

fn main() {
    let cli = Cli::parse();

    if cli.help && cli.command.is_none() {
        print_help();
        std::process::exit(0);
    }

    if cli.libc_path {
        match find_libc_dir() {
            Some(p) => {
                println!("{}", p.display());
                std::process::exit(0);
            }
            None => {
                eprintln!("error: could not find libc/ directory");
                std::process::exit(1);
            }
        }
    }
    if cli.phobos_bin_path {
        match find_vendor_file("vendor/TPCPU/distro/phobos_workstation/bin") {
            Ok(p) => {
                println!("{}", p.display());
                std::process::exit(0);
            }
            Err(_) => {
                eprintln!("error: could not find Phobos bin/ directory");
                std::process::exit(1);
            }
        }
    }

    let result = match cli.command {
        Some(Commands::New { name, target }) => cmd_new(&name, &target),
        Some(Commands::Build {
            inputs,
            target,
            runtime,
            no_libc,
            output,
            emit,
            optimize,
            trom_asm,
            defines,
            includes,
        }) => {
            let default_ext = match emit {
                CliEmitMode::Bin => "bin",
                CliEmitMode::Asm => "t",
                CliEmitMode::C32 => "c32",
            };
            let output = output.unwrap_or_else(|| default_output_name(&inputs, default_ext));
            cmd_build(&inputs, &target, &runtime, no_libc, &output, &emit, optimize, !trom_asm, &defines, &includes)
        }
        Some(Commands::Run {
            inputs,
            target,
            runtime,
            no_libc,
            optimize,
            trom_asm,
            defines,
            includes,
        }) => cmd_run(&inputs, &target, &runtime, no_libc, optimize, !trom_asm, &defines, &includes),
        Some(Commands::Phobos { bin }) => cmd_phobos(bin.as_deref(), false),
        None => {
            if cli.inputs.is_empty() {
                print_help();
                std::process::exit(0);
            }
            // Legacy compile mode
            legacy_compile(&cli);
            return;
        }
    };

    if let Err(e) = result {
        eprintln!("error: {:#}", e);
        std::process::exit(1);
    }
}

fn default_output_name(inputs: &[String], ext: &str) -> String {
    if let Some(first) = inputs.first() {
        let stem = std::path::Path::new(first)
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("program");
        format!("{}.{}", stem, ext)
    } else {
        format!("program.{}", ext)
    }
}

fn runtime_mode(mode: &CliRuntimeMode) -> RuntimeMode {
    match mode {
        CliRuntimeMode::None => RuntimeMode::None,
        CliRuntimeMode::Minimal => RuntimeMode::Minimal,
    }
}

fn cli_target(target: &CliTarget) -> Target {
    match target {
        CliTarget::Standalone => Target::Standalone,
        CliTarget::Phobos => Target::Phobos,
    }
}
