//! Guard: this crate takes nothing from the process it runs in and gives
//! nothing to it but return values. One Node process holds several engines,
//! each on its own folder, so a verb that reads the current directory, an
//! environment variable or stdin by itself would answer for the wrong folder,
//! and one that prints would write into its host's output.
//!
//! The scan is recursive and reads every line under `src/` as text, test
//! modules and comments included: the rule is "the source does not contain
//! them", so it does not depend on where a file sits or how a call is written.

use std::path::{Path, PathBuf};

const FORBIDDEN: [&str; 21] = [
    // Prints.
    "print!",
    "println!",
    "eprint!",
    "eprintln!",
    "dbg!",
    "stdout()",
    "stderr()",
    // Reads stdin or the terminal.
    "stdin()",
    "IsTerminal",
    // Reads or changes the environment and the current directory.
    "env::var",
    "env::vars",
    "env::set_var",
    "env::args",
    "current_dir()",
    "set_current_dir",
    // Ends the process.
    "process::exit",
    "process::abort",
    // Functions of other crates that read the environment or the current
    // directory: their answers come in from the caller.
    "discover_cwd",
    "process_env_overrides",
    "resolve_store_mode",
    "global_config_dir",
];

/// Whether `line` has `token` as a whole name: `run.stdin(` is this crate's
/// own function, and `print!` inside `eprint!` is counted once.
fn has(line: &str, token: &str) -> bool {
    line.match_indices(token)
        .any(|(at, _)| !line[..at].chars().next_back().is_some_and(|c| c.is_alphanumeric() || c == '_'))
}

/// Every `<file>:<line>: <token>` under `dir`, at any depth, and how many
/// source files were read.
fn violations(dir: &Path) -> (Vec<String>, usize) {
    let (mut found, mut files) = (Vec::new(), 0);
    let mut pending: Vec<PathBuf> = vec![dir.to_path_buf()];
    while let Some(dir) = pending.pop() {
        for entry in std::fs::read_dir(&dir).expect("read the source directory") {
            let path = entry.expect("read a directory entry").path();
            if path.is_dir() {
                pending.push(path);
            } else if path.extension().is_some_and(|e| e == "rs") {
                files += 1;
                let text = std::fs::read_to_string(&path).expect("read a source file");
                for (index, line) in text.lines().enumerate() {
                    for token in FORBIDDEN.iter().filter(|token| has(line, token)) {
                        found.push(format!("{}:{}: {token}", path.display(), index + 1));
                    }
                }
            }
        }
    }
    found.sort();
    (found, files)
}

#[test]
fn the_source_neither_prints_nor_reads_process_state() {
    let (found, files) = violations(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src"));
    assert!(files > 1, "the scan reached no verb file");
    assert!(found.is_empty(), "speclink-checkout takes process state from its caller:\n{}", found.join("\n"));
}

#[test]
fn every_forbidden_name_is_found_at_any_depth() {
    let base = std::env::temp_dir().join(format!("speclink-checkout-guard-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let deep = base.join("verbs").join("inner");
    std::fs::create_dir_all(&deep).unwrap();
    let lines: Vec<String> = FORBIDDEN.iter().map(|token| format!("    std::x::{token};")).collect();
    std::fs::write(deep.join("leaky.rs"), lines.join("\n")).unwrap();
    std::fs::write(base.join("clean.rs"), "let a = run.stdin(policy); my_print!(a); git.current_dir(&root);\n").unwrap();
    let (found, files) = violations(&base);
    std::fs::remove_dir_all(&base).unwrap();
    assert_eq!(files, 2);
    for (index, token) in FORBIDDEN.iter().enumerate() {
        assert!(found.iter().any(|f| f.ends_with(&format!("leaky.rs:{}: {token}", index + 1))), "{token}: {found:?}");
    }
    assert!(!found.iter().any(|f| f.contains("clean.rs")), "{found:?}");
}
