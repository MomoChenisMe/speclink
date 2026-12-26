//! The CLI's connection to a Server: the credential, the binding handshake and
//! the notices that go with them. The verbs run on the finished connection
//! ([`remote_specs`]) in speclink-checkout.

use anyhow::{bail, Result};
use speclink_checkout::RemoteSpecs;
use speclink_core as core;
use speclink_protocol::binding::BindingResponse;
use speclink_remote::auth as remote_auth;
use speclink_remote::client::Client as RemoteClient;

use crate::color;
use speclink_protocol::query as protocol_query;

/// Connect the shared verb program to the Server `conn` names. `coexists` is
/// the mode resolution's: a local spec folder is there too.
pub(crate) fn remote_specs(
    ws: &core::workspace::Workspace,
    conn: &core::workspace::RemoteConnection,
    coexists: bool,
) -> Result<RemoteSpecs> {
    if coexists {
        eprintln!(
            "speclink: warning: the remote section in .speclink.yaml and {}/ both exist — remote mode takes effect",
            ws.spec_dir_name
        );
    }
    let connected = connect(conn).map_err(|line| anyhow::anyhow!(line))?;
    // Every remote verb comes through here, so this is the one place that tells a
    // CLI whose skill templates are older than the Server's.
    let declared = connected.binding.capabilities.skills.as_ref().map(|skills| skills.version.as_str());
    crate::skill_notice::after_handshake(&remote_auth::server_root_of(&conn.url), declared);
    Ok(RemoteSpecs::new(connected.client, &connected.binding))
}

/// What the binding handshake gave: the client for the requests after it, and
/// what the Server declared.
pub(crate) struct Connected {
    pub(crate) client: RemoteClient,
    pub(crate) binding: BindingResponse,
}

/// The binding handshake with the Server `conn` names. It precedes every verb
/// (fail closed): an incompatible API version or a missing/ambiguous binding
/// stops here — no verb request leaves the client. It doubles as the
/// credential's first use, so a cached access token the server has aged out
/// is caught here and rotated once, invisibly. A failure is the single line
/// the user sees.
pub(crate) fn connect(conn: &core::workspace::RemoteConnection) -> std::result::Result<Connected, String> {
    let origin = remote_auth::server_root_of(&conn.url);
    let authenticated = remote_auth::with_resolved_credential(&origin, |bearer| {
        RemoteClient::new(&conn.url, bearer, conn.repo.as_deref())
            .handshake()
            .map(|binding| (binding, bearer.to_string()))
    })
    .map_err(|e| e.message(&origin))?;
    let (binding, token) = authenticated.value;
    // The confirmed repo identity rides every subsequent request: a declared
    // `remote.repo` keeps its value; an undeclared one adopts the server's
    // unambiguous binding.
    let repo = if conn.repo.is_none() && !binding.repo.key.is_empty() {
        Some(binding.repo.key.as_str())
    } else {
        conn.repo.as_deref()
    };
    let client = RemoteClient::new(&conn.url, &token, repo);
    Ok(Connected { client, binding })
}

// --- repo 歸屬驗證：init 的 remote 初始化與 connection 的 link／auth 共用 ---

/// Check the repo a checkout declares (`repo`, or none) against the project's
/// registry (`whoami.repos[]`). It fails in two cases, each with a message
/// that lists the registered names: a declared repo that is not registered,
/// and no declared repo in a project that registers several — the server
/// never chooses one. `url` is the project url the message's `speclink link`
/// command repeats. `link`, `init --store remote` and `auth status` share it.
pub(crate) fn check_repo(whoami: &protocol_query::WhoamiResponse, url: &str, repo: Option<&str>) -> Result<()> {
    let names: Vec<&str> = whoami.repos.iter().map(|r| r.name.as_str()).collect();
    match repo {
        Some(repo) if !names.contains(&repo) => bail!(
            "repo '{repo}' is not registered in this project (available: {})",
            names.join(", ")
        ),
        None if names.len() > 1 => bail!(
            "this project registers multiple repos — run `speclink link {url} --repo <key>` with one of: {}",
            names.join(", ")
        ),
        _ => Ok(()),
    }
}
/// Post-init/link validation: immediate when credentials exist, deferred with
/// a login hint otherwise.
pub(crate) fn validate_or_defer(root: &std::path::Path, url: &str, repo: Option<&str>) -> Result<()> {
    let origin = remote_auth::server_root_of(url);
    // The full ladder, not just the file: a desktop login already covers this
    // origin, and reporting "no credentials yet" at it would be a lie.
    match remote_auth::resolve_credential(&origin).ok().flatten() {
        Some(resolved) => {
            let token = resolved.token;
            let whoami = RemoteClient::new(url, &token, None).whoami()?;
            check_repo(&whoami, url, repo)?;
            if let Some(repo) = repo {
                println!("{} Repo '{repo}' is registered in this project", color::green("✓"));
            }
            git_reference_warning(root, repo, &whoami);
            Ok(())
        }
        None => {
            println!("  No credentials yet — run `speclink auth login` to connect");
            Ok(())
        }
    }
}
/// Advisory fork/mirror hint: compare the local `git remote origin` URL with
/// the server's reference value for this repo. One stderr line on mismatch;
/// silence when either side has no value; never affects results or exit code.
pub(crate) fn git_reference_warning(
    root: &std::path::Path,
    repo: Option<&str>,
    whoami: &protocol_query::WhoamiResponse,
) {
    let Some(repo) = repo else { return };
    let reference = whoami
        .repos
        .iter()
        .find(|r| r.name == repo)
        .map(|r| r.git_url.clone())
        .unwrap_or_default();
    if reference.is_empty() {
        return;
    }
    let local = std::process::Command::new("git")
        .args(["remote", "get-url", "origin"])
        .current_dir(root)
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_default();
    if local.is_empty() {
        return; // not a git dir / no origin — silently skip
    }
    let norm = |u: &str| u.trim().trim_end_matches('/').trim_end_matches(".git").to_string();
    if norm(&local) != norm(&reference) {
        eprintln!(
            "speclink: warning: local git remote ({local}) differs from the project's reference ({reference}) — you may be working on a fork or mirror"
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const URL: &str = "https://team.example.com/api/speclink/v1/projects/demo";

    fn whoami(repos: &[&str]) -> protocol_query::WhoamiResponse {
        let repos: Vec<_> = repos.iter().map(|name| serde_json::json!({ "name": name, "gitUrl": "" })).collect();
        serde_json::from_value(serde_json::json!({ "user": { "name": "Dev", "handle": "dev" }, "repos": repos }))
            .unwrap()
    }

    fn refusal(repos: &[&str], repo: Option<&str>) -> Option<String> {
        check_repo(&whoami(repos), URL, repo).err().map(|e| e.to_string())
    }

    #[test]
    fn no_declared_repo_passes_unless_the_project_registers_several() {
        assert_eq!(refusal(&[], None), None);
        assert_eq!(refusal(&["erp"], None), None);
        assert_eq!(
            refusal(&["erp", "crm"], None).as_deref(),
            Some(
                "this project registers multiple repos — run `speclink link https://team.example.com/api/speclink/v1/projects/demo --repo <key>` with one of: erp, crm"
            )
        );
    }

    /// A declared repo is compared to the letter: an empty name, a blank
    /// around it or another case is not the registered one, and the refusal
    /// shows the name in quotes with the registered names beside it.
    #[test]
    fn a_declared_repo_must_be_a_registered_name_to_the_letter() {
        assert_eq!(refusal(&["erp", "crm"], Some("crm")), None);
        for (declared, shown) in [("", "''"), (" crm", "' crm'"), ("crm ", "'crm '"), ("CRM", "'CRM'"), ("nope", "'nope'")] {
            assert_eq!(
                refusal(&["erp", "crm"], Some(declared)),
                Some(format!("repo {shown} is not registered in this project (available: erp, crm)")),
                "{declared:?}"
            );
        }
        assert_eq!(
            refusal(&[], Some("crm")).as_deref(),
            Some("repo 'crm' is not registered in this project (available: )")
        );
    }
}
