//! The render API: a direct pass-through of the core render matrix
//! (target × invocation × spec-in-checkout) — the same code paths `speclink init`/`update`
//! use, so SDK-rendered content and CLI-generated files cannot drift.

use napi::bindgen_prelude::*;
use napi_derive::napi;
use speclink_core::config::{CustomTool, Invocation, ToolDescriptor};
use speclink_core::skills::{self, CodeAccess, HarnessLimits, RenderTarget, SpecLocation, Tool};

/// One entry of `skills.list()`.
#[napi(object)]
pub struct SkillInfo {
    pub name: String,
    pub description: String,
}

/// Options of `skills.render` — the render matrix: target (claude | codex |
/// copilot | pi | cursor | neutral), invocation (cli | tool-call, default
/// cli) and `specInCheckout` (whether the spec folder is in the checkout the
/// skill is used in; default true — a host that embeds the engine and has no
/// local spec files passes false), plus the spec directory name and the neutral
/// target's tool name ({{TOOL}} substitution, default "speclink"), and the
/// host's limits: the skills it provides, whether it has a checkout of the
/// code (default true), and whether it can use git and its history (default:
/// the value of checkout).
#[napi(object)]
pub struct RenderOptions {
    pub target: String,
    pub invocation: Option<String>,
    pub spec_in_checkout: Option<bool>,
    pub spec_dir: Option<String>,
    pub tool_name: Option<String>,
    pub skills: Option<Vec<String>>,
    pub checkout: Option<bool>,
    pub git_history: Option<bool>,
}

/// Options of `engine.skills`: which tool the skills are for.
#[napi(object)]
pub struct EngineSkillsOptions {
    pub target: Option<String>,
    pub invocation: Option<String>,
    pub tool_name: Option<String>,
}

/// The name of the neutral target's tool when the options have none.
const TOOL_NAME: &str = "speclink";

fn not_a_target(given: &str) -> String {
    format!("target '{given}' must be 'claude', 'codex', 'copilot', 'pi', 'cursor', or 'neutral'")
}

fn not_an_invocation(given: &str) -> String {
    format!("invocation '{given}' must be 'cli' or 'tool-call'")
}

/// The resolved matrix point.
struct Matrix {
    target: TargetKind,
    spec_dir: String,
    location: SpecLocation,
    limits: HarnessLimits,
}

pub(crate) enum TargetKind {
    Builtin(Tool),
    Neutral(CustomTool),
}

impl TargetKind {
    pub(crate) fn target(&self) -> RenderTarget<'_> {
        match self {
            TargetKind::Builtin(tool) => RenderTarget::Builtin(*tool),
            TargetKind::Neutral(custom) => RenderTarget::Custom(custom),
        }
    }
}

/// The tool that the options of `engine.skills` name. The Agent of a host that
/// has an engine calls `dispatch`, so it calls speclink as a tool where the
/// options do not say. The name is one that a Server takes, whatever the
/// engine's specs are on.
pub(crate) fn engine_tool(options: EngineSkillsOptions) -> std::result::Result<TargetKind, String> {
    let EngineSkillsOptions { target, invocation, tool_name } = options;
    let target = target.as_deref().unwrap_or("neutral");
    if target != "neutral" {
        let tool = Tool::ALL.into_iter().find(|tool| tool.name() == target).ok_or_else(|| not_a_target(target))?;
        for (key, given) in [("invocation", invocation.is_some()), ("toolName", tool_name.is_some())] {
            if given {
                return Err(format!("{key} goes with target 'neutral' only"));
            }
        }
        return Ok(TargetKind::Builtin(tool));
    }
    let invocation = invocation.unwrap_or_else(|| "tool-call".to_string());
    if !["cli", "tool-call"].contains(&invocation.as_str()) {
        return Err(not_an_invocation(&invocation));
    }
    let name = tool_name.unwrap_or_else(|| TOOL_NAME.to_string());
    let descriptor = ToolDescriptor {
        name: Some(name.clone()),
        // Nothing is installed: this folder is a stand-in.
        skills_dir: Some("skills".to_string()),
        instructions_file: None,
        invocation: Some(invocation),
    };
    descriptor.validate().map(TargetKind::Neutral).map_err(|_| {
        format!(
            "toolName '{name}' must be 2 to 50 lower-case letters, digits and single hyphens, and no name of a built-in tool ({}, or agents, another name for codex)",
            Tool::supported_names()
        )
    })
}

fn resolve_matrix(opts: &RenderOptions) -> Result<Matrix> {
    let invocation = match opts.invocation.as_deref() {
        None | Some("cli") => Invocation::Cli,
        Some("tool-call") => Invocation::ToolCall,
        Some(other) => return Err(Error::from_reason(not_an_invocation(other))),
    };
    let target = match opts.target.as_str() {
        "neutral" => TargetKind::Neutral(CustomTool {
            name: opts.tool_name.clone().unwrap_or_else(|| TOOL_NAME.to_string()),
            // Render never touches this location; it exists because the
            // descriptor type also drives generation in the CLI.
            skills_dir: ".skills".to_string(),
            instructions_file: None,
            invocation,
        }),
        other => match Tool::parse(other) {
            Some(t) => TargetKind::Builtin(t),
            None => return Err(Error::from_reason(not_a_target(other))),
        },
    };
    let checkout = opts.checkout != Some(false);
    // An omitted gitHistory follows checkout; git history comes with a checkout.
    let code_access = match (checkout, opts.git_history) {
        (true, None | Some(true)) => CodeAccess::WithGit,
        (true, Some(false)) => CodeAccess::WithoutGit,
        (false, None | Some(false)) => CodeAccess::NoCheckout,
        (false, Some(true)) => {
            return Err(Error::from_reason(
                "checkout: false contradicts gitHistory: true — without a checkout of the code, there is no git history either",
            ))
        }
    };
    // Without a checkout of the code, the spec folder is not in one either.
    let location = match (opts.spec_in_checkout, checkout) {
        (Some(true), false) => {
            return Err(Error::from_reason(
                "checkout: false contradicts specInCheckout: true — without a checkout of the code, the spec folder is not in one either",
            ))
        }
        (Some(false), _) | (None, false) => SpecLocation::Elsewhere,
        (Some(true) | None, true) => SpecLocation::InCheckout,
    };
    Ok(Matrix {
        target,
        spec_dir: opts
            .spec_dir
            .clone()
            .unwrap_or_else(|| speclink_core::workspace::DEFAULT_SPEC_DIR.to_string()),
        location,
        limits: HarnessLimits { skills: opts.skills.clone(), code_access },
    })
}

/// The skills that generate SKILL.md files, with their descriptions.
#[napi(js_name = "skillsList")]
pub fn skills_list() -> Vec<SkillInfo> {
    skills::registry()
        .into_iter()
        .map(|s| SkillInfo {
            name: s.name.to_string(),
            description: skills::description_for(&s, speclink_core::workspace::DEFAULT_SPEC_DIR),
        })
        .collect()
}

/// Render one skill's SKILL.md content for a matrix point.
#[napi(js_name = "skillsRender")]
pub fn skills_render(name: String, opts: RenderOptions) -> Result<String> {
    let matrix = resolve_matrix(&opts)?;
    let skill = skills::registry()
        .into_iter()
        .find(|s| s.name == name)
        .ok_or_else(|| Error::from_reason(format!("Unknown skill: {name}")))?;
    skills::render_skill_file_with_limits(matrix.target.target(), &skill, &matrix.spec_dir, matrix.location, &matrix.limits)
        .map_err(Error::from_reason)
}
