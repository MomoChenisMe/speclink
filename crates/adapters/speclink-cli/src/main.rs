use anyhow::{bail, Result};
use clap::{CommandFactory, FromArgMatches, Parser, Subcommand};
use speclink_core as core;

mod color;
mod common;
mod remote_base;
mod skill_notice;
mod terminal_report;
mod verbs;
use common::{emit, stdin_for, warn_leftover_remote_file, warn_spec_layout, NOT_INITIALIZED};
use core::workspace::{ModeResolution, StoreMode, Workspace};
use speclink_checkout::{Checkout, Io, Specs};
use speclink_verbs::{GlobalArgs, ParsedVerb, SpecVerb, StdinPolicy, ToCommand, VerbInputs};
use std::process::ExitCode;
use verbs::config::{cmd_config, ConfigArgs};
use verbs::connection::{cmd_auth, cmd_link, cmd_unlink, AuthArgs, LinkArgs};
use verbs::init::{cmd_init, cmd_update, InitArgs, UpdateArgs};
use verbs::toolchain::{
    cmd_completion, cmd_demo, cmd_feedback, cmd_schema, cmd_schemas, cmd_templates, CompletionArgs,
    FeedbackArgs, JsonFlag, SchemaArgs, TemplatesArgs,
};

/// The frozen architecture suffix, absent on architectures we do not ship.
const ARCH: Option<&str> = {
    #[cfg(target_arch = "x86_64")]
    {
        Some("x64")
    }
    #[cfg(target_arch = "aarch64")]
    {
        Some("arm64")
    }
    #[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
    {
        None
    }
};

/// Version string with the architecture suffix and the engine (artifact layer)
/// version, e.g. "2.3.1 (arm64, engine v1.14.0)". Built at runtime because
/// `ASSET_VERSION` lives in another crate and cannot be `concat!`ed here — it
/// is what makes "which engine is this binary" a one-command question.
static VERSION: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| {
    let pkg = env!("CARGO_PKG_VERSION");
    let engine = core::init::ASSET_VERSION;
    match ARCH {
        Some(arch) => format!("{pkg} ({arch}, engine {engine})"),
        None => format!("{pkg} (engine {engine})"),
    }
});

/// Speclink — spec management CLI
#[derive(Parser)]
#[command(name = "speclink", bin_name = "speclink", version = VERSION.as_str(), about = "Speclink — spec management CLI", disable_help_subcommand = false)]
struct Cli {
    #[command(flatten)]
    global: GlobalArgs,
    #[command(subcommand)]
    command: Commands,
}

/// The CLI's top-level commands: the shared spec verbs (`SpecVerb`, defined
/// in speclink-verbs) plus the CLI's own families. `HELP_ORDER` sets their
/// places in `--help`, because the flattened spec verbs sit between the
/// CLI's own commands there.
#[derive(Subcommand)]
enum Commands {
    /// Initialize Speclink in a project
    Init(InitArgs),
    /// Update instruction files
    Update(UpdateArgs),
    #[command(flatten)]
    Spec(SpecVerb),
    /// Connect this repo to a remote spec store
    Link(LinkArgs),
    /// Remove the remote store connection
    Unlink,
    /// Authentication against the remote store
    Auth(AuthArgs),
    /// List available workflow schemas
    Schemas(JsonFlag),
    /// Show template paths
    Templates(TemplatesArgs),
    /// Submit feedback
    Feedback(FeedbackArgs),
    /// Schema management commands
    Schema(SchemaArgs),
    /// Config management commands
    Config(ConfigArgs),
    /// Shell completion commands
    Completion(CompletionArgs),
    /// Generate a demo change with sample data
    Demo,
}

/// Every top-level command in its `--help` order.
const HELP_ORDER: [&str; 35] = [
    "init", "update", "list", "show", "validate", "analyze", "drift", "trace", "plan", "change",
    "archive", "discard", "claim", "link", "unlink", "auth", "artifact", "evidence", "language", "status",
    "instructions", "new", "schemas", "templates", "feedback", "schema", "config",
    "workflow-config", "completion", "task", "in-progress", "demo", "discuss", "review", "verify",
];

/// The CLI's command tree with each top-level command at its `HELP_ORDER`
/// place. `mut_subcommands` keeps the subcommand order.
pub(crate) fn cli_command() -> clap::Command {
    Cli::command().mut_subcommands(|c| match HELP_ORDER.iter().position(|n| *n == c.get_name()) {
        Some(place) => c.display_order(place),
        None => c,
    })
}

fn main() -> ExitCode {
    // What `Cli::parse()` does, on the ordered tree: clap prints and exits
    // on parse errors and help.
    let mut cmd = cli_command();
    let matches = cmd.get_matches_mut();
    let cli = Cli::from_arg_matches(&matches).unwrap_or_else(|e| e.format(&mut cmd).exit());
    color::init(cli.global.no_color);
    // In a Herdr terminal, a verb that worked on a change or a discussion
    // labels the terminal after it succeeds (spec terminal-activity-report).
    let labels = terminal_report::labels(&cli.command);
    match dispatch(cli) {
        Ok(()) => {
            terminal_report::report(labels, |key| std::env::var(key).ok());
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("Error: {e}");
            ExitCode::FAILURE
        }
    }
}

fn dispatch(cli: Cli) -> Result<()> {
    warn_leftover_remote_file();
    if !matches!(cli.command, Commands::Init(_) | Commands::Update(_)) {
        warn_spec_layout();
    }
    match cli.command {
        // --- CLI 自己的指令：不看規格在哪裡；link／unlink／auth 是連線管理，
        // 不消費模式而是改模式，連線解析自理 ---
        Commands::Init(a) => cmd_init(a),
        Commands::Update(a) => cmd_update(a),
        Commands::Link(a) => cmd_link(a),
        Commands::Unlink => cmd_unlink(),
        Commands::Auth(a) => cmd_auth(a),
        Commands::Schemas(a) => cmd_schemas(a),
        Commands::Templates(a) => cmd_templates(a),
        Commands::Feedback(a) => cmd_feedback(a),
        Commands::Schema(a) => cmd_schema(a),
        Commands::Config(a) => cmd_config(a),
        Commands::Completion(a) => cmd_completion(a),
        // --- 讀寫規格的動詞：本機與遠端怎麼執行由 speclink-checkout 宣告 ---
        Commands::Spec(verb) => spec_verb(verb),
        // --- 只解析模式、不握手，remote 明寫拒絕 ---
        Commands::Demo => match store_mode()? {
            Some((_, resolution)) if matches!(resolution.mode, StoreMode::Remote(_)) => bail!("{DEMO_REMOTE_REFUSAL}"),
            _ => cmd_demo(),
        },
    }
}

/// Run one spec verb. How it runs is speclink-checkout's; what is left here is
/// what belongs to this process: where the specs are, the connection, stdin,
/// and printing.
fn spec_verb(verb: SpecVerb) -> Result<()> {
    // `--skill` prints a constant skill text and reads no specs, so it comes
    // before the mode is resolved (frozen behavior).
    if let SpecVerb::Instructions(speclink_verbs::families::instructions::InstructionsArgs { skill: Some(skill), .. }) =
        &verb
    {
        let body = core::skills::skill_body(skill).ok_or_else(|| anyhow::anyhow!("Unknown skill: {skill}"))?;
        print!("{body}");
        return Ok(());
    }
    let verb = ParsedVerb::from(verb);
    // workflow-config checks its argv and reads its stdin before the mode is
    // resolved (frozen behavior); every other verb reads it when it runs.
    let read_before = match verb.spec() {
        SpecVerb::WorkflowConfig(a) => {
            a.to_command(VerbInputs::default())?;
            Some(stdin_for(a.stdin_policy()))
        }
        _ => None,
    };
    let stdin = |policy: StdinPolicy| match &read_before {
        Some(content) => content.clone(),
        None => stdin_for(policy),
    };

    let found = store_mode()?;
    let conn = found.as_ref().and_then(|(_, resolution)| match &resolution.mode {
        StoreMode::Remote(conn) => Some((conn, resolution.coexists)),
        StoreMode::Fs => None,
    });
    // Before the connection: a verb the mode does not have needs no Server.
    if let Some(refusal) = speclink_checkout::refusal(&verb, conn.is_some()) {
        bail!("{refusal}");
    }
    let Some((ws, _)) = &found else { bail!(NOT_INITIALIZED) };
    let connected = conn.map(|(conn, coexists)| remote_base::remote_specs(ws, conn, coexists)).transpose()?;

    let checkout = Checkout {
        ws: ws.clone(),
        actor: None,
        env: &|key| std::env::var(key).ok(),
        user_config_dir: speclink_host::context::global_config_dir(),
        relative_to: Default::default(),
    };
    let specs = connected.as_ref().map_or(Specs::Local, Specs::Remote);
    let io = Io { stdin: &stdin, color: color::paint().enabled, out: &emit };
    Ok(speclink_checkout::run(&checkout, &specs, &verb, &io)?)
}

/// The workspace the current directory is in and where its specs are; `None`
/// outside a project. A broken .speclink.yaml fails here, before any local
/// read and any request (fail-closed).
fn store_mode() -> Result<Option<(Workspace, ModeResolution)>> {
    let Some(ws) = Workspace::discover_cwd()? else {
        return Ok(None);
    };
    let resolution = speclink_host::context::resolve_store_mode(&ws)?;
    Ok(Some((ws, resolution)))
}

// 本質本機動詞：remote 模式明確拒絕（比照 claim 在本機的 fail-loud）——只判斷
// 連線設定、不走 handshake。
const DEMO_REMOTE_REFUSAL: &str =
    "demo is not available in remote mode — it seeds a demo change into the local spec directory";

#[cfg(test)]
mod tests {
    // `HELP_ORDER` is where every top-level command sits in `--help`; a
    // command missing from it would drop to the end of the list.
    #[test]
    fn help_order_names_every_top_level_command_once() {
        let cmd = <super::Cli as clap::CommandFactory>::command();
        let mut names: Vec<&str> = cmd.get_subcommands().map(|c| c.get_name()).collect();
        let mut order = super::HELP_ORDER.to_vec();
        names.sort_unstable();
        order.sort_unstable();
        assert_eq!(names, order);
    }

    // clap takes the program name from the file name by default, so Windows
    // printed `speclink.exe` in usage lines while the shared verb parsing (the
    // Node SDK's dispatch) says `speclink`. The two texts must be the same.
    #[test]
    fn usage_names_the_program_speclink_whatever_the_file_is_called() {
        let error = super::cli_command()
            .try_get_matches_from(["C:\\tools\\speclink.exe", "list", "--no-such-flag"])
            .expect_err("an unknown flag");
        let text = error.render().to_string();
        assert!(text.contains("Usage: speclink list [OPTIONS]"), "{text}");
    }
}
