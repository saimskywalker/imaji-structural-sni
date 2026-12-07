//! The layout rules in AGENTS.md, checked against the source tree.
//!
//! - `units` and `error` are the foundation and import nothing from the crate.
//! - Each check module (`loads`, `seismic`, `deflection`, `steel`, `concrete`)
//!   imports only the foundation and its own submodules, never another check.
//! - Library code does no I/O, prints nothing, reads no environment variable,
//!   and has no `unwrap`, `expect` or `panic!`.
//! - The crate has no dependencies.
//!
//! Comment lines and the `#[cfg(test)]` module at the end of each file are
//! skipped, so doc examples and unit tests may do what library code may not.

use std::fs;
use std::path::{Path, PathBuf};

const FOUNDATION: &[&str] = &["units", "error"];
const CHECKS: &[&str] = &["loads", "seismic", "deflection", "steel", "concrete"];

/// Tokens that mean I/O, output, the environment or a panic in library code.
const FORBIDDEN: &[&str] = &[
    "std::fs",
    "std::io",
    "std::net",
    "std::env",
    "std::process",
    "std::thread",
    "std::{",
    "extern crate",
    "print!",
    "println!",
    "eprint!",
    "eprintln!",
    "dbg!",
    "env!(",
    "option_env!(",
    ".unwrap()",
    ".expect(",
    "panic!",
    "unreachable!",
    "todo!",
    "unimplemented!",
];

struct Source {
    /// Path relative to `src/`, with `/` separators.
    path: String,
    /// The library code: no comment lines, nothing from `#[cfg(test)]` on.
    code: String,
}

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).expect("read src/") {
        let path = entry.expect("dir entry").path();
        if path.is_dir() {
            rust_files(&path, out);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            out.push(path);
        }
    }
}

fn sources() -> Vec<Source> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    rust_files(&root, &mut files);
    files.sort();
    files
        .into_iter()
        .map(|file| {
            let text = fs::read_to_string(&file).expect("read source file");
            let library = text.split("#[cfg(test)]").next().unwrap_or_default();
            let code = library
                .lines()
                .filter(|line| !line.trim_start().starts_with("//"))
                .collect::<Vec<_>>()
                .join("\n");
            let path = file
                .strip_prefix(&root)
                .expect("under src/")
                .to_string_lossy()
                .replace('\\', "/");
            Source { path, code }
        })
        .collect()
}

/// `units.rs` -> `units`, `steel/flexure.rs` -> `steel`, `lib.rs` -> `lib`.
fn module_of(path: &str) -> &str {
    path.split('/')
        .next()
        .unwrap_or(path)
        .trim_end_matches(".rs")
}

/// Every `crate::<module>` the code names, in order.
fn crate_imports(code: &str) -> Vec<String> {
    code.match_indices("crate::")
        .map(|(at, _)| {
            code[at + "crate::".len()..]
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_' || *c == '{')
                .collect()
        })
        .collect()
}

#[test]
fn every_module_has_a_layer() {
    let unknown: Vec<String> = sources()
        .into_iter()
        .map(|s| s.path)
        .filter(|path| {
            let module = module_of(path);
            module != "lib" && !FOUNDATION.contains(&module) && !CHECKS.contains(&module)
        })
        .collect();
    assert!(
        unknown.is_empty(),
        "add these to FOUNDATION or CHECKS here and to the layer table in AGENTS.md: {unknown:?}"
    );
}

#[test]
fn imports_point_down_and_checks_stay_apart() {
    let mut violations = Vec::new();
    for source in sources() {
        let from = module_of(&source.path);
        if from == "lib" {
            continue;
        }
        for target in crate_imports(&source.code) {
            let allowed = if target.starts_with('{') {
                false
            } else if FOUNDATION.contains(&from) {
                target == from
            } else {
                target == from || FOUNDATION.contains(&target.as_str())
            };
            if !allowed {
                violations.push(format!("{} uses crate::{target}", source.path));
            }
        }
    }
    assert!(
        violations.is_empty(),
        "units and error import nothing from the crate; a check imports only units, \
         error and itself (write crate::a::b, not crate::{{..}}): {violations:#?}"
    );
}

#[test]
fn library_code_does_no_io_and_never_panics() {
    let mut violations = Vec::new();
    for source in sources() {
        for line in source.code.lines() {
            for token in FORBIDDEN {
                if line.contains(token) {
                    violations.push(format!("{}: `{token}` in `{}`", source.path, line.trim()));
                }
            }
        }
    }
    assert!(violations.is_empty(), "{violations:#?}");
}

#[test]
fn the_crate_has_no_dependencies() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let lock = fs::read_to_string(root.join("Cargo.lock")).expect("read Cargo.lock");
    assert_eq!(
        lock.matches("[[package]]").count(),
        1,
        "Cargo.lock lists a package other than this crate"
    );
    let manifest = fs::read_to_string(root.join("Cargo.toml")).expect("read Cargo.toml");
    for table in ["[dependencies", "[build-dependencies", "[dev-dependencies"] {
        assert!(!manifest.contains(table), "Cargo.toml has {table}]");
    }
}
