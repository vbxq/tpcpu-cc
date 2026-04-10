//! Subcommand: `tpcpu-cc new`.

use anyhow::{bail, Result};
use std::path::Path;

use crate::CliTarget;

pub(crate) fn cmd_new(name: &str, target: &CliTarget) -> Result<()> {
    let dir = Path::new(name);
    if dir.exists() {
        bail!("directory '{}' already exists", name);
    }
    let short_name = dir.file_name().unwrap_or(dir.as_ref()).to_string_lossy();
    std::fs::create_dir_all(dir)?;

    // main.c
    let (default_mem_pow2, default_stacksize) = match target {
        CliTarget::Standalone => (24, 2097152),
        CliTarget::Phobos => (29, 2097152),
    };
    std::fs::write(
        dir.join("main.c"),
        format!(
            "\
// Total memory available to the program: 2^{mem_pow2} = {mem_total} bytes, default is 16Mb on standalone, and 512 on phobos
#pragma tpcpu mem_pow2 {mem_pow2}
// Stack size in bytes (grows upward from end of code)
#pragma tpcpu stacksize {stacksize}
// Fixed-point fractional bits (for legacy fixed-point math)
#pragma tpcpu init_fixedprec 15

#include \"stdio.h\"

int main(void) {{
    printf(\"Hello from {name}!\\n\");
    return 0;
}}
",
            mem_pow2 = default_mem_pow2,
            mem_total = 1u64 << default_mem_pow2,
            stacksize = default_stacksize,
            name = short_name,
        ),
    )?;

    // Makefile
    let makefile = match target {
        CliTarget::Standalone => "\
# TPCPU project Makefile
# Run 'make' to build, 'make run' to build and execute

CC     = tpcpu-cc
TARGET = standalone
SRCS   = main.c

.PHONY: build run clean

build:
\t$(CC) build $(SRCS) --target $(TARGET)

run:
\t$(CC) run $(SRCS) --target $(TARGET)

clean:
\trm -f *.bin
\trm -rf .tpcpu
"
        .to_string(),
        CliTarget::Phobos => format!(
            "\
# TPCPU project Makefile
# Run 'make build' to compile, 'make install' to deploy to Phobos

CC         = tpcpu-cc
TARGET     = phobos
SRCS       = main.c
PHOBOS_BIN = $(shell $(CC) --phobos-bin-path)

.PHONY: build install phobos clean

build:
\t$(CC) build $(SRCS) --target $(TARGET)

install: build
\tcp main.bin $(PHOBOS_BIN)/{name}
\t@echo \"\"
\t@echo \"  Installed. Now run:  make phobos\"
\t@echo \"  Then type '{name}' in the Phobos shell.\"
\t@echo \"\"

phobos:
\t$(CC) phobos

clean:
\trm -f *.bin
\trm -rf .tpcpu
",
            name = short_name
        ),
    };
    std::fs::write(dir.join("Makefile"), makefile)?;

    eprintln!();
    match target {
        CliTarget::Standalone => {
            eprintln!("  Created '{}'", name);
            eprintln!();
            eprintln!("    cd {} && make run", name);
            eprintln!();
        }
        CliTarget::Phobos => {
            eprintln!("  Created '{}' (Phobos target)", name);
            eprintln!();
            eprintln!("    cd {}", name);
            eprintln!("    make install   # compile and install into Phobos");
            eprintln!(
                "    make phobos    # boot Phobos OS, type '{}' to run",
                short_name
            );
            eprintln!();
        }
    }
    Ok(())
}
