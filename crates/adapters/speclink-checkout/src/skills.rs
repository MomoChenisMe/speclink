//! The skills of a checkout. Installed: the skill files of a checkout whose
//! specs are on a Server (spec workspace-tools「remote 專案的技能取自 Server」).
//! `speclink update` and the sync after a worktree policy switch both take
//! them from here, so the two leave the same files. Handed on: the same skills
//! for one tool, with no file written ([`skills_for`]).

use std::path::Path;

use anyhow::{bail, Result};
use speclink_core as core;
use speclink_core::command::CommandError;
use speclink_core::config::AppConfig;
use speclink_core::init::{managed_skills, worktree_skills_on, RenderedSkill, ToolSelection, UpdateOutcome, ASSET_VERSION};
use speclink_core::skills::{description_in, RenderTarget, SpecLocation};
use speclink_core::workspace::Workspace;
use speclink_protocol::skills::{SkillTarget, SkillsRequest, SkillsResponse};
use speclink_remote::skills::{install, skills_of, target_of, targets_of, Installed};

use crate::facts::failure;
use crate::remote::{RemoteRun, RemoteSpecs};
use crate::Specs;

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
    match given_for(specs, targets_of(&selection))? {
        None => Ok(FromServer::NotGiven("this server does not provide skills".to_string())),
        Some(response) => install(root, selection, response).map(FromServer::Installed).map_err(not_got),
    }
}

/// The Server's answer for `targets`, with the texts; `None` when its
/// handshake declares no skills, and then it is not asked.
fn given_for(specs: &RemoteSpecs, targets: Vec<SkillTarget>) -> Result<Option<SkillsResponse>> {
    if !specs.gives_skills {
        return Ok(None);
    }
    specs.client.skills(&SkillsRequest { targets, contents: true }).map(Some).map_err(|e| not_got(e.into()))
}

/// `e` in the words of both callers, still with the Server's kind of failure.
fn not_got(e: anyhow::Error) -> anyhow::Error {
    let message = format!("could not get the skills from the server: {e}");
    e.context(message)
}

/// The skills of one tool.
pub struct SkillSet {
    /// The version of the skills.
    pub version: String,
    /// The Server gave them; else they are this program's own.
    pub from_server: bool,
    /// In the order of the names.
    pub skills: Vec<Skill>,
}

pub struct Skill {
    /// `apply`, without the `speclink-` of its folder.
    pub name: String,
    /// The `description` in the content.
    pub description: String,
    /// The whole SKILL.md.
    pub content: String,
}

/// The skills `speclink update` installs for `tool` in the checkout `ws`. It
/// writes nothing. A Server that gives skills is the only source of them, as
/// for [`install_from_server`]. For one that does not, they are this program's
/// own, without the worktree skills: a spec folder that is still in the
/// checkout says nothing about the Server's policy.
pub fn skills_for(ws: &Workspace, specs: &Specs, tool: RenderTarget) -> Result<SkillSet, CommandError> {
    let given = match specs {
        Specs::Local => None,
        Specs::Remote(specs) => given_for(specs, vec![target_of(tool)]).map_err(failure)?,
    };
    if let Some(response) = given {
        let version = response.version.clone();
        let skills = skills_of(&target_of(tool).tool, response).and_then(described);
        return Ok(SkillSet { version, from_server: true, skills: skills.map_err(not_got).map_err(failure)? });
    }
    let (worktree_on, location) = match specs {
        Specs::Local => {
            let config = core::util::read_opt(&ws.spec_dir().join("config.yaml"));
            (worktree_skills_on(config.as_deref()), SpecLocation::InCheckout)
        }
        Specs::Remote(_) => (false, SpecLocation::Elsewhere),
    };
    let own = managed_skills(tool, worktree_on, &ws.spec_dir_name, location)
        .into_iter()
        .map(|(folder, content)| {
            let name = folder.strip_prefix("speclink-").unwrap_or(&folder).to_string();
            RenderedSkill { name, content }
        })
        .collect();
    Ok(SkillSet { version: ASSET_VERSION.to_string(), from_server: false, skills: described(own).map_err(failure)? })
}

/// Each skill with its description, in the order of the names.
fn described(skills: Vec<RenderedSkill>) -> Result<Vec<Skill>> {
    let mut skills = skills
        .into_iter()
        .map(|RenderedSkill { name, content }| match description_in(&content) {
            Some(description) => Ok(Skill { name, description, content }),
            None => bail!("skill '{name}' came without a description"),
        })
        .collect::<Result<Vec<_>>>()?;
    skills.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(skills)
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
