//! The skill files of a checkout whose specs are on a Server (spec
//! workspace-tools「remote 專案的技能取自 Server」). `speclink update` and the
//! sync after a worktree policy switch both take them from here, so the two
//! leave the same files.

use std::path::Path;

use anyhow::{bail, Result};
use speclink_core as core;
use speclink_core::config::AppConfig;
use speclink_core::init::{ToolSelection, UpdateOutcome};
use speclink_protocol::skills::SkillsRequest;
use speclink_remote::skills::{install, targets_of, Installed};

use crate::remote::{RemoteRun, RemoteSpecs};

/// What asking the Server for a checkout's skills came to.
pub enum FromServer {
    /// The Server gives no skills this run, for this reason (one line). The
    /// caller's local templates stand in.
    NotGiven(String),
    /// The Server's skills are in the checkout.
    Installed(Installed),
}

/// The skills of this run are the CLI's own: `consequence` is what that means
/// for the caller (empty, or a clause with its comma), `reason` is why.
pub fn from_local_templates(consequence: &str, reason: &str) -> String {
    format!("speclink: skills generated from this CLI's templates{consequence} — {reason}")
}

/// "Skills …" or "skills …", as the caller's line begins: which version the
/// Server's skills replaced.
pub fn replaced_version(version: &str, had: &str) -> String {
    format!("replaced with the server's version {version} (this checkout had {had})")
}

/// "The …" or "the …", as the caller's line begins: which tools the Server has
/// no skills for.
pub fn unserved_tools(tools: &[String]) -> String {
    format!("server gives no skills for: {} — their skill files were left as they are", tools.join(", "))
}

/// The tools of the checkout at `root` to ask for skills, by its
/// `.speclink.yaml` (`app`); `None` when it has none, and then no Server is
/// asked. A tool descriptor that is not valid is an error, before any request
/// and any write: the rule of the local sync.
pub fn tools_of(root: &Path, app: &AppConfig) -> Result<Option<ToolSelection>> {
    let selection = ToolSelection::resolve(root, app);
    if let Some(message) = &selection.descriptor_error {
        bail!("{message}");
    }
    Ok((!targets_of(&selection).is_empty()).then_some(selection))
}

/// Install in `root` the skills the Server gives for `selection`. Once the
/// handshake declares skills there is no way back to the local templates: a
/// request that fails then is an error, and nothing is written — the Server
/// said it has the skills, and other text in their place could tell the agent
/// to use verbs this Server does not have.
pub fn install_from_server(specs: &RemoteSpecs, root: &Path, selection: ToolSelection) -> Result<FromServer> {
    if !specs.gives_skills {
        return Ok(FromServer::NotGiven("this server does not provide skills".to_string()));
    }
    let refused = |e: &dyn std::fmt::Display| anyhow::anyhow!("could not get the skills from the server: {e}");
    let request = SkillsRequest { targets: targets_of(&selection), contents: true };
    let response = specs.client.skills(&request).map_err(|e| refused(&e))?;
    install(root, selection, response).map(FromServer::Installed).map_err(|e| refused(&e))
}

/// The sync after the Server's worktree policy changed: this checkout's skill
/// files become what `speclink update` would make of them. What `update` tells
/// about it beyond the tools goes to stderr, one line each.
pub(crate) fn sync(run: &RemoteRun) -> Result<UpdateOutcome> {
    let root = &run.ws().root;
    let app = AppConfig::load(&run.ws().app_config())?;
    let Some(selection) = tools_of(root, &app)? else {
        return core::init::sync_skills(root);
    };
    let Installed { outcome, version, replaced } = match install_from_server(run.specs, root, selection)? {
        FromServer::Installed(installed) => installed,
        FromServer::NotGiven(reason) => {
            // The policy just changed on the Server, and these files do not
            // show it: the user has to know why.
            run.warn(from_local_templates(", which do not follow the server's worktree policy", &reason));
            return core::init::sync_skills(root);
        }
    };
    if let Some(had) = replaced {
        run.warn(format!("speclink: skills {}", replaced_version(&version, &had)));
    }
    if !outcome.unserved.is_empty() {
        run.warn(format!("speclink: the {}", unserved_tools(&outcome.unserved)));
    }
    Ok(outcome)
}
