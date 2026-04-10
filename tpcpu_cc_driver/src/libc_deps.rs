
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use c32_libc_tpcpu::Target;

/// Header-to-implementation mapping.
fn impls_for_header(header: &str) -> &'static [&'static str] {
    match header {
        "stdio.h" => &["stdio.c", "printf.c"],
        "stdlib.h" => &["stdlib.c", "malloc.c"],
        "string.h" => &["string.c"],
        "math.h" => &["math.c", "math_float.c", "math_lua.c", "softfloat.c"],
        "ctype.h" => &["ctype.c"],
        "signal.h" => &["signal.c"],
        "errno.h" => &["errno.c"],
        "locale.h" => &["locale.c"],
        "time.h" | "tpcpu_time.h" => &["time.c"],
        "tpcpu_process.h" | "tpcpu_fs.h" | "tpcpu_fg.h" | "tpcpu_term.h" => {
            &["tpcpu_syscalls.c"]
        }
        "phobos.h" => &["phobos_handshake.c"],
        "setjmp.h" | "stdarg.h" | "stddef.h" | "float.h" | "limits.h" | "assert.h"
        | "tpcpu.h" => &[],
        _ => &[],
    }
}

/// Transitive dependencies between libc .c files.
fn transitive_deps(file: &str) -> &'static [&'static str] {
    match file {
        "stdlib.c" => &["malloc.c"],
        "string.c" => &["malloc.c"],
        "printf.c" => &["softfloat.c"],
        "stdio.c" => &["malloc.c"],
        "math_float.c" => &["softfloat.c"],
        "strtof.c" => &["softfloat.c"],
        "math_lua.c" => &["softfloat.c", "math_float.c"],
        "phobos_handshake.c" => &["malloc.c", "stdlib.c", "string.c"],
        "atof.c" => &[],
        _ => &[],
    }
}

fn extract_includes(content: &str) -> Vec<String> {
    let mut headers = Vec::new();
    for line in content.lines() {
        let trimmed = line.trim();
        if !trimmed.starts_with("#include") {
            continue;
        }
        let rest = trimmed["#include".len()..].trim();
        let header = if rest.starts_with('"') {
            rest.trim_start_matches('"')
                .split('"')
                .next()
                .unwrap_or("")
        } else if rest.starts_with('<') {
            rest.trim_start_matches('<')
                .split('>')
                .next()
                .unwrap_or("")
        } else {
            continue;
        };
        if !header.is_empty() {
            headers.push(header.to_string());
        }
    }
    headers
}

fn detect_from_content(content: &str, needed: &mut BTreeSet<&'static str>) {
    // printf family
    if content.contains("printf") || content.contains("sprintf")
        || content.contains("fprintf") || content.contains("snprintf")
    {
        needed.insert("printf.c");
    }
    // stdio
    if content.contains("fopen") || content.contains("fclose") || content.contains("fgets")
        || content.contains("fread") || content.contains("fwrite") || content.contains("FILE")
        || content.contains("stdin") || content.contains("stdout") || content.contains("stderr")
        || content.contains("EOF")
    {
        needed.insert("stdio.c");
    }
    // stdlib
    if content.contains("realloc") || content.contains("calloc") || content.contains("atoi")
        || content.contains("strtol") || content.contains("strtoul") || content.contains("rand(")
        || content.contains("srand") || content.contains("itoa") || content.contains("utoa")
        || content.contains("abs(") || content.contains("exit(") || content.contains("getenv")
    {
        needed.insert("stdlib.c");
    }
    // malloc/free (direct usage)
    if content.contains("malloc") || content.contains("free(") {
        needed.insert("malloc.c");
    }
    // string
    if content.contains("memmove") || content.contains("strdup") || content.contains("strcpy")
        || content.contains("strcat") || content.contains("strstr") || content.contains("strchr")
        || content.contains("strncmp") || content.contains("strnlen") || content.contains("strncpy")
        || content.contains("strrchr") || content.contains("strncat")
    {
        needed.insert("string.c");
    }
    // softfloat
    if content.contains("(float)") || content.contains("float ")
        || content.contains("float\t") || content.contains("__sf_")
    {
        needed.insert("softfloat.c");
    }
    // math_float
    if content.contains("fabsf") || content.contains("floorf") || content.contains("sqrtf")
        || content.contains("ceilf") || content.contains("roundf") || content.contains("fmodf")
    {
        needed.insert("softfloat.c");
        needed.insert("math_float.c");
    }
    // math_lua (extended float math: trig, exp, log, ldexp, frexp, pow)
    if content.contains("ldexpf") || content.contains("frexpf") || content.contains("sinf")
        || content.contains("cosf") || content.contains("tanf") || content.contains("asinf")
        || content.contains("acosf") || content.contains("atan2f") || content.contains("atanf")
        || content.contains("expf") || content.contains("logf") || content.contains("log10f")
        || content.contains("log2f") || content.contains("powf") || content.contains("exp2f")
    {
        needed.insert("math_lua.c");
    }
    // math (fixed-point)
    if content.contains("tpcpu_sin") || content.contains("tpcpu_cos")
        || content.contains("tpcpu_tan") || content.contains("tpcpu_sqrt")
        || content.contains("tpcpu_abs_f")
    {
        needed.insert("math.c");
    }
    // atof
    if content.contains("atof") || content.contains("ftoa") {
        needed.insert("atof.c");
    }
    // strtof
    if content.contains("strtof") || content.contains("strtod") {
        needed.insert("strtof.c");
    }
    // ctype
    if content.contains("isdigit") || content.contains("isalpha") || content.contains("isupper")
        || content.contains("islower") || content.contains("isspace") || content.contains("tolower")
        || content.contains("toupper") || content.contains("isalnum") || content.contains("isprint")
        || content.contains("iscntrl") || content.contains("ispunct") || content.contains("isxdigit")
    {
        needed.insert("ctype.c");
    }
    // signal
    if content.contains("signal(") || content.contains("raise(") {
        needed.insert("signal.c");
    }
    // setjmp/longjmp (ASM-only, but detect for completeness)
    if content.contains("setjmp") || content.contains("longjmp") {
        // No .c file needed, but runtime bundle handles these
    }
    // errno
    if content.contains("errno") {
        needed.insert("errno.c");
    }
    // locale
    if content.contains("setlocale") || content.contains("localeconv") {
        needed.insert("locale.c");
    }
    // time
    if content.contains("clock(") || content.contains("time(") || content.contains("difftime") {
        needed.insert("time.c");
    }
}

pub fn libc_deps_for_sources(
    user_sources: &[String],
    libc_dir: &Path,
    _target: Target,
) -> Vec<PathBuf> {
    let mut needed: BTreeSet<&'static str> = BTreeSet::new();

    needed.insert("malloc.c");
    needed.insert("phobos_handshake.c");

    for src in user_sources {
        let content = match std::fs::read_to_string(src) {
            Ok(c) => c,
            Err(_) => continue,
        };

        for header in extract_includes(&content) {
            let basename = Path::new(&header)
                .file_name()
                .and_then(|f| f.to_str())
                .unwrap_or(&header);
            for &impl_file in impls_for_header(basename) {
                needed.insert(impl_file);
            }
        }

        detect_from_content(&content, &mut needed);
    }

    loop {
        let mut added = Vec::new();
        for &file in &needed {
            for &dep in transitive_deps(file) {
                if !needed.contains(dep) {
                    added.push(dep);
                }
            }
        }
        if added.is_empty() {
            break;
        }
        for dep in added {
            needed.insert(dep);
        }
    }

    needed
        .iter()
        .map(|f| libc_dir.join(f))
        .filter(|p| p.exists())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_includes() {
        let src = r#"
#include "stdio.h"
#include <stdlib.h>
// #include "not_this.h"
#include "string.h"
int main() {}
"#;
        let includes = extract_includes(src);
        assert_eq!(includes, vec!["stdio.h", "stdlib.h", "string.h"]);
    }

    #[test]
    fn test_impls_stdio() {
        let impls = impls_for_header("stdio.h");
        assert!(impls.contains(&"stdio.c"));
        assert!(impls.contains(&"printf.c"));
    }

    #[test]
    fn test_header_only_no_impls() {
        assert!(impls_for_header("stdarg.h").is_empty());
        assert!(impls_for_header("limits.h").is_empty());
    }

    #[test]
    fn test_content_based_printf() {
        let mut needed = BTreeSet::new();
        detect_from_content("void foo() { printf(\"hello\"); }", &mut needed);
        assert!(needed.contains("printf.c"));
    }

    #[test]
    fn test_content_based_malloc() {
        let mut needed = BTreeSet::new();
        detect_from_content("void *p = malloc(42); free(p);", &mut needed);
        assert!(needed.contains("malloc.c"));
    }
}
