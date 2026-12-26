//! Cross-family plumbing: the pieces two or more verb families share, plus
//! the dispatch-level preamble main.rs runs before any family is entered
//! (warn_leftover_remote_file, warn_spec_layout).
//!
//! Admission rule (design D3): a symbol lands here when two or more families
//! use it, or when dispatch itself does. Single-family helpers stay private
//! to their family file.

use anyhow::Result;
use speclink_core as core;
use std::io::{IsTerminal, Read};

use core::workspace::Workspace;

/// Migration signal for the abolished connection file: exactly one fixed-prefix stderr
/// line per invocation while `.speclink.remote.yaml` lingers in the project root. The
/// file is never parsed and never affects the store mode — an unmigrated project runs
/// in fs mode until the fields move. stdout and exit codes stay untouched.
pub(crate) fn warn_leftover_remote_file() {
    let Ok(Some(ws)) = Workspace::discover_cwd() else {
        return;
    };
    if !ws.has_leftover_remote_file() {
        return;
    }
    eprintln!(
        "speclink: warning: .speclink.remote.yaml is no longer read and does not affect the store mode — move its url/repo into the `remote:` section of .speclink.yaml and delete the old file"
    );
}

/// Layout signal for a project whose spec directory is not settled yet: one
/// fixed-prefix stderr line per invocation (spec-dir-migration D3). An explicit
/// `spec_dir`, the default layout and remote mode stay silent; `init` and
/// `update` skip it because they act on the layout themselves. stdout and exit
/// codes stay untouched.
pub(crate) fn warn_spec_layout() {
    use core::workspace::SpecLayout;
    let Ok(Some(ws)) = Workspace::discover_cwd() else {
        return;
    };
    let remote = core::config::AppConfig::load(&ws.app_config()).map(|c| c.remote.is_some());
    if remote.unwrap_or(true) {
        return;
    }
    let line = match ws.spec_layout() {
        SpecLayout::Legacy => {
            "this project keeps its specs in openspec/ — run `speclink update` to move them to speclink/"
        }
        SpecLayout::OpenSpec => {
            "openspec/ is an OpenSpec project — run `speclink init` to import it into speclink/"
        }
        SpecLayout::Both => {
            "openspec/ is not read because speclink/ exists — an older speclink may have created it; upgrade speclink, then move its contents into speclink/"
        }
        SpecLayout::Explicit | SpecLayout::Default => return,
    };
    eprintln!("speclink: warning: {line}");
}

/// Read stdin when a shared verb's policy says so; "piped" here means stdin is
/// not an interactive terminal — so a forgotten `--stdin` with piped content
/// still lands where the policy allows it, instead of silently becoming empty.
pub(crate) fn stdin_for(policy: speclink_verbs::StdinPolicy) -> Option<String> {
    policy.reads(!std::io::stdin().is_terminal()).then(|| {
        let mut buf = String::new();
        let _ = std::io::stdin().read_to_string(&mut buf);
        buf
    })
}

pub(crate) fn print_json<T: serde::Serialize>(v: &T) -> Result<()> {
    println!("{}", serde_json::to_string_pretty(v)?);
    Ok(())
}

/// Print a shared verb's output: its stdout text, then its stderr text.
pub(crate) fn emit(rendered: speclink_verbs::render::Rendered) {
    print!("{}", rendered.stdout);
    eprint!("{}", rendered.stderr);
}

pub(crate) const NOT_INITIALIZED: &str = "Not initialized. Run 'speclink init' to initialize.";

/// Discover the host workspace, or fail with the standard not-initialized error.
/// A `.speclink.yaml` that exists but cannot parse is its own (fail-closed) error.
pub(crate) fn require_workspace() -> Result<core::workspace::Workspace> {
    core::workspace::Workspace::discover_cwd()?
        .ok_or_else(|| anyhow::anyhow!(NOT_INITIALIZED))
}

/// The CLI assembly point: discover the workspace and build the filesystem
/// storage adapter for it. Core flows receive the store as `&dyn Store`.
pub(crate) fn open_project() -> Result<(core::workspace::Workspace, speclink_fs::FsStore)> {
    let ws = require_workspace()?;
    let store = speclink_fs::FsStore::new(&ws.root, &ws.spec_dir_name);
    Ok((ws, store))
}
