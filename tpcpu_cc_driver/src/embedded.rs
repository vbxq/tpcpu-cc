//! Embedded data files and on-demand extraction to the platform data directory.
//!
//! `build.rs` embeds all files from `libc/`, `include/`, and the relevant
//! `vendor/TPCPU/distro/` subtrees into the binary at compile time.
//!
//! At runtime, `ensure_data_dir()` extracts those files to the platform data
//! directory the first time they are needed (or when the compiler version
//! changes).  This makes the binary self-contained when installed via
//! `cargo install`.
//!
//! ## Overrides
//!
//! - `TPCPU_CC_DATA_DIR` — override the entire data directory.
//! - `TPCPU_CC_LIBC`    — override only the libc path (checked first in `tools.rs`).
//! - `TPCPU_CC_INCLUDE` — override only the include path (checked first in `compile.rs`).

include!(concat!(env!("OUT_DIR"), "/embedded_files.rs"));

use anyhow::Result;
use std::path::PathBuf;

/// Extract all embedded files to the platform data directory if needed.
///
/// Re-extracts when the `VERSION` sentinel in the data directory differs from
/// the current package version, ensuring that updates are picked up after
/// `cargo install`.
///
/// Returns the root of the data directory (e.g. `~/.local/share/tpcpu-cc`).
pub(crate) fn ensure_data_dir() -> Result<PathBuf> {
    let data_dir = get_data_dir();
    let version = env!("CARGO_PKG_VERSION");
    let sentinel = data_dir.join("VERSION");

    let needs_extract = match std::fs::read_to_string(&sentinel) {
        Ok(stored) => stored.trim() != version,
        Err(_) => true,
    };

    if needs_extract {
        for (rel_path, bytes) in EMBEDDED_FILES {
            // Build the destination path from slash-separated components so
            // that it is correct on both Unix (/) and Windows (\).
            let dest = rel_path
                .split('/')
                .fold(data_dir.clone(), |acc, part| acc.join(part));
            if let Some(parent) = dest.parent() {
                std::fs::create_dir_all(parent)?;
            }
            std::fs::write(&dest, bytes)?;
        }
        std::fs::write(&sentinel, version)?;
    }

    Ok(data_dir)
}

/// Return the platform-appropriate data directory for tpcpu-cc.
///
/// Priority:
///   1. `TPCPU_CC_DATA_DIR` environment variable (any platform).
///   2. Windows:  `%LOCALAPPDATA%\tpcpu-cc`  (or `%APPDATA%\tpcpu-cc`).
///   3. macOS:    `~/Library/Application Support/tpcpu-cc` (or `$XDG_DATA_HOME/tpcpu-cc`).
///   4. Linux:    `$XDG_DATA_HOME/tpcpu-cc`  (or `~/.local/share/tpcpu-cc`).
///   5. Fallback: `.tpcpu-cc-data` relative to the current directory.
fn get_data_dir() -> PathBuf {
    if let Ok(dir) = std::env::var("TPCPU_CC_DATA_DIR") {
        return PathBuf::from(dir);
    }
    platform_data_dir()
}

#[cfg(target_os = "windows")]
fn platform_data_dir() -> PathBuf {
    if let Ok(dir) = std::env::var("LOCALAPPDATA") {
        return PathBuf::from(dir).join("tpcpu-cc");
    }
    if let Ok(dir) = std::env::var("APPDATA") {
        return PathBuf::from(dir).join("tpcpu-cc");
    }
    PathBuf::from(".tpcpu-cc-data")
}

#[cfg(target_os = "macos")]
fn platform_data_dir() -> PathBuf {
    if let Ok(dir) = std::env::var("XDG_DATA_HOME") {
        return PathBuf::from(dir).join("tpcpu-cc");
    }
    if let Ok(home) = std::env::var("HOME") {
        return PathBuf::from(home).join("Library/Application Support/tpcpu-cc");
    }
    PathBuf::from(".tpcpu-cc-data")
}

#[cfg(not(any(target_os = "windows", target_os = "macos")))]
fn platform_data_dir() -> PathBuf {
    if let Ok(dir) = std::env::var("XDG_DATA_HOME") {
        return PathBuf::from(dir).join("tpcpu-cc");
    }
    if let Ok(home) = std::env::var("HOME") {
        return PathBuf::from(home).join(".local/share/tpcpu-cc");
    }
    PathBuf::from(".tpcpu-cc-data")
}
