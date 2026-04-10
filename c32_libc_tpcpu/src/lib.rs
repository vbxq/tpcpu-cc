//! TPCPU libc symbol implementations.
//!
//! this crate owns the ASM snippets for all libc functions available to programs compiled by tpcpu-cc. 
//! Symbols are classified as either **common** (platform-agnostic, pure computation) or **platform-dependent** (require different implementations per target).
//!
//! The runtime crate (`c32_runtime_tpcpu_min`) uses this crate for demand-driven bundling: 
//! it asks which symbols exist and retrieves their ASM text for a given target.
//!
//! ## Target model
//!
//! Two targets are supported:
//!
//! - **Standalone**: bare-metal execution, I/O via `dev_int` instructions.
//! - **Phobos**: user-mode execution under Phobos Workstation kernel, I/O via `syscall` instructions (0x101 putchar, 0x102 getchar).
//!
//! Common symbols (abort, memcpy, memset, strlen, strcmp, memcmp, setjmp,
//! longjmp) use the same ASM on both targets.  
//! 
//! Platform-dependent symbols (putchar, getchar) have separate implementations per target.
//! heap_init uses `get_mem_mask` instruction on both targets (works in user-mode and kernel-mode), but is kept as platform-dependent for
//! organizational reasons (lives under standalone/ and phobos/ directories).

/// Compilation target: determines which platform glue is selected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    /// Bare-metal standalone execution. I/O via `dev_int`.
    Standalone,
    /// Phobos Workstation user-mode. I/O via `syscall`.
    Phobos,
}

/// Classification of a libc symbol by platform dependency.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SymbolKind {
    /// Platform-agnostic: identical ASM on all targets.
    Common,
    /// Platform-dependent: different ASM per target.
    PlatformDependent,
}

/// All symbols provided by this crate, in canonical bundling order.
pub fn provided_symbols() -> &'static [&'static str] {
    &[
        "putchar",
        "abort",
        "getchar",
        "memcpy",
        "memset",
        "strlen",
        "strcmp",
        "memcmp",
        "setjmp",
        "longjmp",
        "__sys_freadbytes",
        "__sys_fwritebytes",
        "__sys_fsize",
        "__sys_fnew",
        "__sys_delete_file",
        "__sys_declare_mailbox",
        "__sys_sendmail",
        "__sys_undeclare_mailbox",
        "__c32__heap_init",
        "tpcpu_time_seconds",
        "tpcpu_time_millis",
        "tpcpu_time_tenths_ms",
        "tpcpu_time_hundredths_ms",
        "tpcpu_time_micros",
        "tpcpu_murder",
        "tpcpu_getpid",
        "tpcpu_ntasks",
        "tpcpu_pidstat",
        "tpcpu_flush_stdout",
        "tpcpu_clear_term",
        "tpcpu_claim_foreground",
        "tpcpu_relinquish_foreground",
        "tpcpu_get_foreground_pid",
        "tpcpu_get_provider",
        "tpcpu_become_provider",
        "tpcpu_stop_providing",
        "__sys_spawn_task",
        "__sys_mkdir",
        "__sys_rmdir",
        "__sys_get_dir_nentries",
        "__sys_get_dir_entry",
        "__sys_dir_exists",
    ]
}

/// Classify a symbol by platform dependency.
pub fn symbol_kind(name: &str) -> Option<SymbolKind> {
    match name {
        "putchar"
        | "getchar"
        | "__c32__heap_init"
        | "__sys_freadbytes"
        | "__sys_fwritebytes"
        | "__sys_fsize"
        | "__sys_fnew"
        | "__sys_delete_file"
        | "__sys_declare_mailbox"
        | "__sys_sendmail"
        | "__sys_undeclare_mailbox"
        | "tpcpu_time_seconds"
        | "tpcpu_time_millis"
        | "tpcpu_time_tenths_ms"
        | "tpcpu_time_hundredths_ms"
        | "tpcpu_time_micros"
        | "tpcpu_murder"
        | "tpcpu_getpid"
        | "tpcpu_ntasks"
        | "tpcpu_pidstat"
        | "tpcpu_flush_stdout"
        | "tpcpu_clear_term"
        | "tpcpu_claim_foreground"
        | "tpcpu_relinquish_foreground"
        | "tpcpu_get_foreground_pid"
        | "tpcpu_get_provider"
        | "tpcpu_become_provider"
        | "tpcpu_stop_providing"
        | "__sys_spawn_task"
        | "__sys_mkdir"
        | "__sys_rmdir"
        | "__sys_get_dir_nentries"
        | "__sys_get_dir_entry"
        | "__sys_dir_exists" => Some(SymbolKind::PlatformDependent),
        "abort" | "memcpy" | "memset" | "strlen" | "strcmp" | "memcmp" | "setjmp" | "longjmp" => {
            Some(SymbolKind::Common)
        }
        _ => None,
    }
}

/// Return the ASM snippet for a known libc symbol on the given target.
/// Common symbols return the same ASM regardless of target.
/// Platform-dependent symbols return target-specific implementations.
/// Returns `None` for unknown symbols.
pub fn snippet_for_symbol(name: &str, target: Target) -> Option<&'static str> {
    match name {
        //  platform-dependent: standalone uses dev_int, phobos uses syscall 
        "putchar" => Some(match target {
            Target::Standalone => include_str!("../asm/standalone/putchar.tasm"),
            Target::Phobos => include_str!("../asm/phobos/putchar.tasm"),
        }),
        "getchar" => Some(match target {
            Target::Standalone => include_str!("../asm/standalone/getchar.tasm"),
            Target::Phobos => include_str!("../asm/phobos/getchar.tasm"),
        }),
        // common: same ASM on all targets
        "abort" => Some(include_str!("../asm/common/abort.tasm")),
        "memcpy" => Some(include_str!("../asm/common/memcpy.tasm")),
        "memset" => Some(include_str!("../asm/common/memset.tasm")),
        "strlen" => Some(include_str!("../asm/common/strlen.tasm")),
        "strcmp" => Some(include_str!("../asm/common/strcmp.tasm")),
        "memcmp" => Some(include_str!("../asm/common/memcmp.tasm")),
        "setjmp" => Some(include_str!("../asm/common/setjmp.tasm")),
        "longjmp" => Some(include_str!("../asm/common/longjmp.tasm")),
        "__c32__heap_init" => Some(match target {
            Target::Standalone => include_str!("../asm/standalone/heap_init.tasm"),
            Target::Phobos => include_str!("../asm/phobos/heap_init.tasm"),
        }),
        "__sys_freadbytes" => Some(match target {
            Target::Standalone => include_str!("../asm/standalone/sys_freadbytes.tasm"),
            Target::Phobos => include_str!("../asm/phobos/sys_freadbytes.tasm"),
        }),
        "__sys_fwritebytes" => Some(match target {
            Target::Standalone => include_str!("../asm/standalone/sys_fwritebytes.tasm"),
            Target::Phobos => include_str!("../asm/phobos/sys_fwritebytes.tasm"),
        }),
        "__sys_fsize" => Some(match target {
            Target::Standalone => include_str!("../asm/standalone/sys_fsize.tasm"),
            Target::Phobos => include_str!("../asm/phobos/sys_fsize.tasm"),
        }),
        "__sys_fnew" => Some(match target {
            Target::Standalone => include_str!("../asm/standalone/sys_fnew.tasm"),
            Target::Phobos => include_str!("../asm/phobos/sys_fnew.tasm"),
        }),
        "__sys_delete_file" => Some(match target {
            Target::Standalone => include_str!("../asm/standalone/sys_delete_file.tasm"),
            Target::Phobos => include_str!("../asm/phobos/sys_delete_file.tasm"),
        }),
        "__sys_declare_mailbox" => Some(match target {
            Target::Standalone => include_str!("../asm/standalone/sys_declare_mailbox.tasm"),
            Target::Phobos => include_str!("../asm/phobos/sys_declare_mailbox.tasm"),
        }),
        "__sys_sendmail" => Some(match target {
            Target::Standalone => include_str!("../asm/standalone/sys_sendmail.tasm"),
            Target::Phobos => include_str!("../asm/phobos/sys_sendmail.tasm"),
        }),
        "__sys_undeclare_mailbox" => Some(match target {
            Target::Standalone => include_str!("../asm/standalone/sys_undeclare_mailbox.tasm"),
            Target::Phobos => include_str!("../asm/phobos/sys_undeclare_mailbox.tasm"),
        }),
        // Phase 6: Phobos syscall surface
        "tpcpu_time_seconds" => Some(match target {
            Target::Standalone => include_str!("../asm/standalone/tpcpu_time_seconds.tasm"),
            Target::Phobos => include_str!("../asm/phobos/tpcpu_time_seconds.tasm"),
        }),
        "tpcpu_time_millis" => Some(match target {
            Target::Standalone => include_str!("../asm/standalone/tpcpu_time_millis.tasm"),
            Target::Phobos => include_str!("../asm/phobos/tpcpu_time_millis.tasm"),
        }),
        "tpcpu_time_tenths_ms" => Some(match target {
            Target::Standalone => include_str!("../asm/standalone/tpcpu_time_tenths_ms.tasm"),
            Target::Phobos => include_str!("../asm/phobos/tpcpu_time_tenths_ms.tasm"),
        }),
        "tpcpu_time_hundredths_ms" => Some(match target {
            Target::Standalone => {
                include_str!("../asm/standalone/tpcpu_time_hundredths_ms.tasm")
            }
            Target::Phobos => include_str!("../asm/phobos/tpcpu_time_hundredths_ms.tasm"),
        }),
        "tpcpu_time_micros" => Some(match target {
            Target::Standalone => include_str!("../asm/standalone/tpcpu_time_micros.tasm"),
            Target::Phobos => include_str!("../asm/phobos/tpcpu_time_micros.tasm"),
        }),
        "tpcpu_murder" => Some(match target {
            Target::Standalone => include_str!("../asm/standalone/tpcpu_murder.tasm"),
            Target::Phobos => include_str!("../asm/phobos/tpcpu_murder.tasm"),
        }),
        "tpcpu_getpid" => Some(match target {
            Target::Standalone => include_str!("../asm/standalone/tpcpu_getpid.tasm"),
            Target::Phobos => include_str!("../asm/phobos/tpcpu_getpid.tasm"),
        }),
        "tpcpu_ntasks" => Some(match target {
            Target::Standalone => include_str!("../asm/standalone/tpcpu_ntasks.tasm"),
            Target::Phobos => include_str!("../asm/phobos/tpcpu_ntasks.tasm"),
        }),
        "tpcpu_pidstat" => Some(match target {
            Target::Standalone => include_str!("../asm/standalone/tpcpu_pidstat.tasm"),
            Target::Phobos => include_str!("../asm/phobos/tpcpu_pidstat.tasm"),
        }),
        "tpcpu_flush_stdout" => Some(match target {
            Target::Standalone => include_str!("../asm/standalone/tpcpu_flush_stdout.tasm"),
            Target::Phobos => include_str!("../asm/phobos/tpcpu_flush_stdout.tasm"),
        }),
        "tpcpu_clear_term" => Some(match target {
            Target::Standalone => include_str!("../asm/standalone/tpcpu_clear_term.tasm"),
            Target::Phobos => include_str!("../asm/phobos/tpcpu_clear_term.tasm"),
        }),
        "tpcpu_claim_foreground" => Some(match target {
            Target::Standalone => include_str!("../asm/standalone/tpcpu_claim_foreground.tasm"),
            Target::Phobos => include_str!("../asm/phobos/tpcpu_claim_foreground.tasm"),
        }),
        "tpcpu_relinquish_foreground" => Some(match target {
            Target::Standalone => {
                include_str!("../asm/standalone/tpcpu_relinquish_foreground.tasm")
            }
            Target::Phobos => include_str!("../asm/phobos/tpcpu_relinquish_foreground.tasm"),
        }),
        "tpcpu_get_foreground_pid" => Some(match target {
            Target::Standalone => {
                include_str!("../asm/standalone/tpcpu_get_foreground_pid.tasm")
            }
            Target::Phobos => include_str!("../asm/phobos/tpcpu_get_foreground_pid.tasm"),
        }),
        "tpcpu_get_provider" => Some(match target {
            Target::Standalone => include_str!("../asm/standalone/tpcpu_get_provider.tasm"),
            Target::Phobos => include_str!("../asm/phobos/tpcpu_get_provider.tasm"),
        }),
        "tpcpu_become_provider" => Some(match target {
            Target::Standalone => include_str!("../asm/standalone/tpcpu_become_provider.tasm"),
            Target::Phobos => include_str!("../asm/phobos/tpcpu_become_provider.tasm"),
        }),
        "tpcpu_stop_providing" => Some(match target {
            Target::Standalone => include_str!("../asm/standalone/tpcpu_stop_providing.tasm"),
            Target::Phobos => include_str!("../asm/phobos/tpcpu_stop_providing.tasm"),
        }),
        // Path-based Phobos syscalls
        "__sys_spawn_task" => Some(match target {
            Target::Standalone => include_str!("../asm/standalone/sys_spawn_task.tasm"),
            Target::Phobos => include_str!("../asm/phobos/sys_spawn_task.tasm"),
        }),
        "__sys_mkdir" => Some(match target {
            Target::Standalone => include_str!("../asm/standalone/sys_mkdir.tasm"),
            Target::Phobos => include_str!("../asm/phobos/sys_mkdir.tasm"),
        }),
        "__sys_rmdir" => Some(match target {
            Target::Standalone => include_str!("../asm/standalone/sys_rmdir.tasm"),
            Target::Phobos => include_str!("../asm/phobos/sys_rmdir.tasm"),
        }),
        "__sys_get_dir_nentries" => Some(match target {
            Target::Standalone => include_str!("../asm/standalone/sys_get_dir_nentries.tasm"),
            Target::Phobos => include_str!("../asm/phobos/sys_get_dir_nentries.tasm"),
        }),
        "__sys_get_dir_entry" => Some(match target {
            Target::Standalone => include_str!("../asm/standalone/sys_get_dir_entry.tasm"),
            Target::Phobos => include_str!("../asm/phobos/sys_get_dir_entry.tasm"),
        }),
        "__sys_dir_exists" => Some(match target {
            Target::Standalone => include_str!("../asm/standalone/sys_dir_exists.tasm"),
            Target::Phobos => include_str!("../asm/phobos/sys_dir_exists.tasm"),
        }),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_symbols_have_snippets_standalone() {
        for sym in provided_symbols() {
            assert!(
                snippet_for_symbol(sym, Target::Standalone).is_some(),
                "missing standalone snippet for {}",
                sym
            );
        }
    }

    #[test]
    fn all_symbols_have_snippets_phobos() {
        for sym in provided_symbols() {
            assert!(
                snippet_for_symbol(sym, Target::Phobos).is_some(),
                "missing phobos snippet for {}",
                sym
            );
        }
    }

    #[test]
    fn all_symbols_have_kinds() {
        for sym in provided_symbols() {
            assert!(symbol_kind(sym).is_some(), "missing kind for {}", sym);
        }
    }

    #[test]
    fn common_symbols_are_platform_agnostic() {
        let common = &[
            "abort", "memcpy", "memset", "strlen", "strcmp", "memcmp", "setjmp", "longjmp",
        ];
        for sym in common {
            assert_eq!(symbol_kind(sym), Some(SymbolKind::Common), "{}", sym);
            let standalone = snippet_for_symbol(sym, Target::Standalone).unwrap();
            let phobos = snippet_for_symbol(sym, Target::Phobos).unwrap();
            assert_eq!(
                standalone, phobos,
                "common symbol {} should be identical",
                sym
            );
        }
    }

    #[test]
    fn platform_dependent_symbols_differ_by_target() {
        // putchar and getchar differ between targets (dev_int vs syscall)
        for sym in &["putchar", "getchar"] {
            assert_eq!(
                symbol_kind(sym),
                Some(SymbolKind::PlatformDependent),
                "{}",
                sym
            );
            let standalone = snippet_for_symbol(sym, Target::Standalone).unwrap();
            let phobos = snippet_for_symbol(sym, Target::Phobos).unwrap();
            assert_ne!(standalone, phobos, "{} should differ between targets", sym);
        }
        // heap_init is platform-dependent for organizational reasons but
        // now uses the same get_mem_mask instruction on both targets
        assert_eq!(
            symbol_kind("__c32__heap_init"),
            Some(SymbolKind::PlatformDependent)
        );
    }

    #[test]
    fn standalone_io_uses_dev_int() {
        for sym in &["putchar", "getchar"] {
            let snippet = snippet_for_symbol(sym, Target::Standalone).unwrap();
            assert!(
                snippet.contains("dev_int"),
                "standalone {} should use dev_int",
                sym
            );
            assert!(
                !snippet.contains("syscall"),
                "standalone {} must not use syscall",
                sym
            );
        }
    }

    #[test]
    fn phobos_io_uses_syscall() {
        for sym in &["putchar", "getchar"] {
            let snippet = snippet_for_symbol(sym, Target::Phobos).unwrap();
            assert!(
                snippet.contains("syscall"),
                "phobos {} should use syscall",
                sym
            );
            assert!(
                !snippet.contains("dev_int"),
                "phobos {} must not use dev_int",
                sym
            );
        }
    }

    #[test]
    fn phobos_putchar_uses_correct_syscall_code() {
        let snippet = snippet_for_symbol("putchar", Target::Phobos).unwrap();
        assert!(
            snippet.contains("0x101"),
            "phobos putchar should use syscall 0x101"
        );
    }

    #[test]
    fn phobos_getchar_uses_correct_syscall_code() {
        let snippet = snippet_for_symbol("getchar", Target::Phobos).unwrap();
        assert!(
            snippet.contains("0x102"),
            "phobos getchar should use syscall 0x102"
        );
    }

    #[test]
    fn abort_uses_hlt_on_both_targets() {
        for target in &[Target::Standalone, Target::Phobos] {
            let snippet = snippet_for_symbol("abort", *target).unwrap();
            assert!(
                snippet.contains("hlt"),
                "abort should use hlt on {:?}",
                target
            );
        }
    }

    #[test]
    fn strlen_snippet_has_label() {
        let s = snippet_for_symbol("strlen", Target::Standalone).unwrap();
        assert!(s.contains("strlen:"));
        assert!(s.contains("mread8"));
    }

    #[test]
    fn strcmp_snippet_has_label() {
        let s = snippet_for_symbol("strcmp", Target::Standalone).unwrap();
        assert!(s.contains("strcmp:"));
        assert!(s.contains("mread8"));
        assert!(s.contains("isub"));
    }

    #[test]
    fn memcmp_snippet_has_label() {
        let s = snippet_for_symbol("memcmp", Target::Standalone).unwrap();
        assert!(s.contains("memcmp:"));
        assert!(s.contains("mread8"));
        assert!(s.contains("isub"));
    }

    #[test]
    fn heap_init_standalone_uses_get_mem_mask() {
        let s = snippet_for_symbol("__c32__heap_init", Target::Standalone).unwrap();
        assert!(s.contains("__c32__heap_init:"));
        assert!(s.contains("get_mem_mask"));
        assert!(s.contains("__c32__heap_start"));
    }

    #[test]
    fn heap_init_phobos_uses_get_mem_mask() {
        let s = snippet_for_symbol("__c32__heap_init", Target::Phobos).unwrap();
        assert!(s.contains("__c32__heap_init:"));
        assert!(
            s.contains("get_mem_mask"),
            "phobos heap_init should use get_mem_mask instruction"
        );
        assert!(
            !s.contains("syscall"),
            "phobos heap_init should not use syscall anymore"
        );
    }

    #[test]
    fn heap_init_canonical_on_both_targets() {
        let standalone = snippet_for_symbol("__c32__heap_init", Target::Standalone).unwrap();
        let phobos = snippet_for_symbol("__c32__heap_init", Target::Phobos).unwrap();
        // Both use get_mem_mask now (canonical implementation)
        assert!(standalone.contains("get_mem_mask"));
        assert!(phobos.contains("get_mem_mask"));
    }

    #[test]
    fn ipc_symbols_have_snippets_both_targets() {
        for sym in &[
            "__sys_declare_mailbox",
            "__sys_sendmail",
            "__sys_undeclare_mailbox",
        ] {
            assert!(
                snippet_for_symbol(sym, Target::Standalone).is_some(),
                "missing standalone snippet for {}",
                sym
            );
            assert!(
                snippet_for_symbol(sym, Target::Phobos).is_some(),
                "missing phobos snippet for {}",
                sym
            );
        }
    }

    #[test]
    fn ipc_phobos_uses_syscall() {
        for sym in &[
            "__sys_declare_mailbox",
            "__sys_sendmail",
            "__sys_undeclare_mailbox",
        ] {
            let snippet = snippet_for_symbol(sym, Target::Phobos).unwrap();
            assert!(
                snippet.contains("syscall"),
                "phobos {} should use syscall",
                sym
            );
        }
    }

    #[test]
    fn ipc_standalone_no_syscall() {
        for sym in &[
            "__sys_declare_mailbox",
            "__sys_sendmail",
            "__sys_undeclare_mailbox",
        ] {
            let snippet = snippet_for_symbol(sym, Target::Standalone).unwrap();
            assert!(
                !snippet.contains("syscall"),
                "standalone {} must not use syscall",
                sym
            );
        }
    }

    #[test]
    fn ipc_phobos_correct_syscall_codes() {
        let s = snippet_for_symbol("__sys_declare_mailbox", Target::Phobos).unwrap();
        assert!(
            s.contains("0x206"),
            "declare_mailbox should use syscall 0x206"
        );

        let s = snippet_for_symbol("__sys_sendmail", Target::Phobos).unwrap();
        assert!(s.contains("0x207"), "sendmail should use syscall 0x207");

        let s = snippet_for_symbol("__sys_undeclare_mailbox", Target::Phobos).unwrap();
        assert!(
            s.contains("0x208"),
            "undeclare_mailbox should use syscall 0x208"
        );
    }

    #[test]
    fn unknown_symbol_returns_none() {
        assert!(snippet_for_symbol("printf", Target::Standalone).is_none());
        assert!(snippet_for_symbol("printf", Target::Phobos).is_none());
        assert!(symbol_kind("printf").is_none());
    }
}
