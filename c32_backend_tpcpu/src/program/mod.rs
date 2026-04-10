mod emit_call;
mod emit_globals;
mod emit_inst;
mod emit_values;
mod helpers;

use crate::abi::{
    DEFAULT_DEVNAME, DEFAULT_ENTRYPOINT, DEFAULT_FIXED_PREC, DEFAULT_MEM_POW2, DEFAULT_STACK_SIZE,
};
use crate::emit::AsmBuilder;
use crate::error::{BackendError, BackendResult};
use crate::frame::FrameLayout;
use c32_ir::{Function, Program, Type};
use c32_libc_tpcpu::Target;

use emit_globals::emit_global;
use emit_inst::{emit_inst, emit_terminator};
use helpers::{block_label, format_paren_u32, format_u32, func_label, global_label};

#[derive(Debug, Clone)]
pub struct BackendOptions {
    pub entry_function: Option<String>,
    pub mem_pow2: u8,
    pub entrypoint: u32,
    pub stack_size: u32,
    pub init_fixed_prec: u8,
    pub devname: String,
    pub emit_heap_init: bool,
    pub target: Target,
    /// TODO: no need for that anymore because the default ASM backend will be the bootstrap assembler!
    /// emit `asm.set_flag_optimize` to request peephole optimization from the real TPCPU assembler.
    /// disabled by default because the optimizer runs as interpreted TPCPU bytecode and IS VERY SLOW on large files
    pub optimize: bool,
}

impl Default for BackendOptions {
    fn default() -> Self {
        Self {
            entry_function: None,
            mem_pow2: DEFAULT_MEM_POW2,
            entrypoint: DEFAULT_ENTRYPOINT,
            stack_size: DEFAULT_STACK_SIZE,
            init_fixed_prec: DEFAULT_FIXED_PREC,
            devname: DEFAULT_DEVNAME.to_string(),
            emit_heap_init: false,
            target: Target::Standalone,
            optimize: false,
        }
    }
}

pub fn emit_program(program: &Program, options: &BackendOptions) -> BackendResult<String> {
    let mut out = AsmBuilder::default();

    if let Some(entry) = &options.entry_function {
        let main = program
            .find_function(entry)
            .ok_or_else(|| BackendError::MissingEntry(entry.clone()))?;

        out.line(format!("mem_pow2 {}", options.mem_pow2));
        out.line(format!("entrypoint {}", format_u32(options.entrypoint)));
        out.line("initstp 0");
        out.line("initsbp 0");
        out.line(format!("initfixedprec {}", options.init_fixed_prec));
        out.line(format!("devname {}", options.devname));
        out.blank();
        if options.optimize {
            out.line("asm.set_flag_optimize");
        }
        out.line(format!("::{}", format_paren_u32(options.entrypoint)));
        emit_entry_stub(&mut out, main, program, options)?;
        out.blank();
    }

    for function in &program.functions {
        emit_function(&mut out, program, function)?;
        out.blank();
    }

    if !program.globals.is_empty() {
        for global in &program.globals {
            emit_global(&mut out, program, global)?;
            out.blank();
        }
    }

    // emit heap global: the first_free pointer used by the allocator.
    // this is always emitted (alongside other globals) so the assembler can resolve references from the allocator snippets
    if options.entry_function.is_some() {
        out.line("__heap_first_free:");
        out.line("dwords 0;");
        out.blank();
    }

    Ok(out.finish())
}

fn emit_entry_stub(
    out: &mut AsmBuilder,
    main: &Function,
    program: &Program,
    options: &BackendOptions,
) -> BackendResult<()> {
    out.line("__c32__entry:");
    out.line("    __c32__stack_start setstp");
    out.line("    __c32__stack_start setsbp");
    if options.emit_heap_init {
        out.line("    __c32__heap_init call");
    }
    // push arguments for main()
    // when the handshake runtime is present, use its argc/argv globals on both targets.
    // phobos populates them from IPC; standalone uses the runtime's synthetic fallback argv instead of raw null placeholders
    let n_params = main.params.len();
    let has_handshake = program.find_function("__c32__phobos_handshake").is_some()
        && program.find_global("__c32__argv").is_some()
        && program.find_global("__c32__argc").is_some();
    let use_handshake = n_params == 2 && has_handshake;

    let (hs_label, argv_label, argc_label) = if use_handshake {
        (
            func_label(program, "__c32__phobos_handshake"),
            global_label(program, "__c32__argv"),
            global_label(program, "__c32__argc"),
        )
    } else {
        (String::new(), String::new(), String::new())
    };

    if use_handshake {
        out.line(format!("    {} call", hs_label));
    }

    if main.ret_ty == Type::Void {
        if use_handshake {
            out.line(format!("    {} mread32", argv_label));
            out.line(format!("    {} mread32", argc_label));
        } else {
            for _ in 0..n_params {
                out.line("    0");
            }
        }
        out.line(format!("    {} call", func_label(program, &main.name)));
        for _ in 0..n_params {
            out.line("    pop");
        }
    } else {
        if use_handshake {
            out.line(format!("    {} mread32", argv_label));
            out.line(format!("    {} mread32", argc_label));
        } else if n_params == 0 {
            out.line("    push"); // dummy return slot
        } else {
            for _ in 0..n_params {
                out.line("    0");
            }
        }
        out.line(format!("    {} call", func_label(program, &main.name)));
        if use_handshake {
            for _ in 0..n_params {
                out.line("    pop");
            }
        } else if n_params == 0 {
            out.line("    pop");
        } else {
            for _ in 0..n_params {
                out.line("    pop");
            }
        }
    }
    out.line("    hlt");
    Ok(())
}

fn emit_function(
    out: &mut AsmBuilder,
    program: &Program,
    function: &Function,
) -> BackendResult<()> {
    let frame = FrameLayout::for_function(function, &program.structs)?;
    out.line(format!("{}:", func_label(program, &function.name)));

    if frame.frame_size() != 0 {
        out.line(format!(
            "    getstp {} iadd setstp",
            format_u32(frame.frame_size())
        ));
    }

    for block in function.blocks.iter() {
        out.line(format!("{}:", block_label(function, block.id)));
        for inst in &block.insts {
            emit_inst(out, program, function, &frame, inst)?;
        }
        emit_terminator(out, program, function, &frame, &block.terminator)?;
    }

    Ok(())
}
