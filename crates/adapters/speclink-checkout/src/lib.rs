//! speclink-checkout: run a spec verb where a checkout exists.
//!
//! From a parsed verb to its output there is one program, and the CLI and the
//! Node SDK's `createEngine` both call it ([`run`]). It collects the facts of
//! the checkout (git, worktree copies, file fingerprints), runs the verb on
//! the project's own spec folder or on a Server, runs the verbs that have no
//! engine command (drift, `review prepare`, `review carry` and the two
//! `scope`s), and does what follows a write (clearing the stations'
//! snapshots, syncing the skill files).
//!
//! One process can hold several checkouts (a Node process with several
//! engines), so nothing here reads the current directory, an environment
//! variable or stdin, prints, or ends the process. All of it comes in from
//! the caller, and the output goes out through [`Io::out`]
//! (tests/no_process_state.rs scans for it).

mod facts;
mod remote;
pub mod skills;
mod verbs;

use std::path::PathBuf;

use speclink_core::command::{CommandError, ErrorCode};
use speclink_core::workspace::Workspace;
use speclink_remote::RemoteError;
use speclink_verbs::render::Rendered;
use speclink_verbs::tool::Place;
use speclink_verbs::{ParsedVerb, SpecVerb, StdinPolicy};

pub use remote::RemoteSpecs;

/// The checkout a verb runs in, and what the caller knows about it.
pub struct Checkout<'a> {
    /// The project folder and the name of its spec folder.
    pub ws: Workspace,
    /// Who the verb acts for. `None` takes the git identity of the checkout,
    /// never a blank one: a caller that has an identity must give it here.
    pub actor: Option<String>,
    /// The caller's environment: the `SPECLINK_*` settings are looked up here,
    /// at each verb.
    pub env: &'a dyn Fn(&str) -> Option<String>,
    /// The user-level settings folder, where a user's own schemas are.
    pub user_config_dir: PathBuf,
    /// The folder a relative path in the verb's argv starts from (`review
    /// prepare --from`). An empty path leaves it as it was typed, for a caller
    /// that is run in the folder the user is in (the CLI).
    pub relative_to: PathBuf,
}

/// Where the specs the verb works on are.
pub enum Specs<'a> {
    /// In the checkout's own spec folder.
    Local,
    /// On a Server the caller has connected to.
    Remote(&'a RemoteSpecs),
}

/// How a verb takes its stdin and gives its output.
pub struct Io<'a> {
    /// The stdin content under the verb's policy, or `None` when the policy
    /// says not to read. Asked for only when the verb needs it, so a caller
    /// that reads its process's stdin has not read it when the verb is
    /// refused before that.
    pub stdin: &'a dyn Fn(StdinPolicy) -> Option<String>,
    /// Color the human form.
    pub color: bool,
    /// Takes each piece of output as the verb produces it: a bulk archive
    /// gives one for each change it archived, before it starts the next.
    ///
    /// `Rendered::json` is the verb's structured value. A piece with stderr
    /// text and nothing else is a warning.
    pub out: &'a dyn Fn(Rendered),
}

/// Run `verb`.
///
/// The output given before a failure stands. Three results are a failure and
/// have a structured value too: a `validate` that found errors, a `discuss
/// conclude` whose closing step failed (`closingError` in the value), and a
/// `scope` or a `review carry` that needs the caller's decision (`failure` in
/// the value: the same text as the error). The value is given, then the
/// failure is returned; those two keys are never in the stdout text.
pub fn run(checkout: &Checkout, specs: &Specs, verb: &ParsedVerb, io: &Io) -> Result<(), CommandError> {
    let run = facts::Run { checkout, io };
    let arms = verbs::arms(verb);
    match (specs, refused_flag(verb)) {
        (Specs::Local, _) => arms.local.run(&run),
        (Specs::Remote(_), Some(text)) => Err(facts::coded(ErrorCode::Refused, text)),
        (Specs::Remote(specs), None) => arms.remote.run(&remote::RemoteRun { run, specs }),
    }
    .map_err(facts::failure)
}

/// Give the skill text that `instructions --skill` asks for to `out`; `None`
/// when `verb` is another one. The text is built into this program: a caller
/// asks here before it looks for a checkout or connects, and [`run`] never
/// gets this verb.
pub fn skill_text(verb: &ParsedVerb, out: &dyn Fn(Rendered)) -> Option<Result<(), CommandError>> {
    let SpecVerb::Instructions(args) = verb.spec() else { return None };
    let name = args.skill.as_deref()?;
    Some(match speclink_core::skills::skill_body(name) {
        Some(body) => {
            out(Rendered { stdout: body.to_string(), ..Rendered::default() });
            Ok(())
        }
        None => Err(CommandError::new(ErrorCode::NotFound, format!("Unknown skill: {name}"))),
    })
}

/// A failure of the Server before the verb ran (its handshake), as the verb's.
pub fn server_failure(e: RemoteError) -> CommandError {
    facts::failure(e.into())
}

/// The code of a failure as text, for a caller that hands it on: one of the
/// engine's five, or for a failure of the Server `permission_denied`,
/// `revision_conflict` or `unavailable`, which the engine itself never has.
pub fn code_of(error: &CommandError) -> &'static str {
    facts::code_of(error)
}

/// The text a flag of `verb` is refused with when the specs are on a Server;
/// `None` when it has no such flag. [`run`] refuses it too: a caller that
/// connects for each verb asks here first, and saves the connection.
pub fn refused_flag(verb: &ParsedVerb) -> Option<&'static str> {
    verbs::refused_flag(verb)
}

/// The text `verb` is refused with when the specs are on a Server (`remote`)
/// or in the checkout, whatever else holds; `None` when it runs there. A
/// caller asks before it connects: a verb that is refused needs no Server.
pub fn refusal(verb: &ParsedVerb, remote: bool) -> Option<&'static str> {
    let arms = verbs::arms(verb);
    if remote {
        arms.remote.refusal()
    } else {
        arms.local.refusal()
    }
}

/// The text `verb` is refused with there whatever the Server can do: what
/// [`refusal`] or [`refused_flag`] gives.
pub fn never_runs(verb: &ParsedVerb, remote: bool) -> Option<&'static str> {
    refusal(verb, remote).or_else(|| if remote { refused_flag(verb) } else { None })
}

/// The description of the `speclink` tool for an Agent whose calls go to
/// [`run`], with the specs on a Server (`remote`) or in the checkout: every
/// verb and flag but the ones that [`never_runs`]. `exclude` is
/// [`speclink_verbs::tool::tool_description_for`]'s.
pub fn tool_description(remote: bool, exclude: &[String]) -> Result<String, String> {
    let place = if remote { Place::RemoteCheckout } else { Place::Checkout };
    speclink_verbs::tool::tool_description_for(place, &|verb| never_runs(verb, remote).is_none(), exclude)
}
