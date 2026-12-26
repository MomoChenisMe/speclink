//! What every verb's program uses: the caller's inputs, the engine call with
//! the checkout's context, and the facts git gives about the checkout.

use anyhow::Result;
use speclink_core as core;

use core::command::{CommandError, ErrorCode};
use core::store::Store;
use core::workspace::Workspace;
use speclink_fs::FsStore;
use speclink_host::worktree::{WorktreeFacts, WorktreeOverlay};
use speclink_remote::{FailureKind, RemoteError};
use speclink_verbs::render::{RenderOptions, Rendered};
use speclink_verbs::{CommandTarget, StdinPolicy, ToCommand, VerbInputs};

use crate::{Checkout, Io};

/// One verb's run in a checkout.
#[derive(Clone, Copy)]
pub(crate) struct Run<'r> {
    pub(crate) checkout: &'r Checkout<'r>,
    pub(crate) io: &'r Io<'r>,
}

impl<'r> Run<'r> {
    pub(crate) fn ws(&self) -> &'r Workspace {
        &self.checkout.ws
    }

    /// The checkout's own spec folder as a store.
    pub(crate) fn store(&self) -> FsStore {
        store_of(self.ws())
    }

    /// Run an engine command on `store` and convert the outcome into the
    /// payload type the caller binds — the engine owns the Command→outcome
    /// invariant, so a WrongOutcome is unreachable in practice.
    pub(crate) fn execute<T>(&self, store: &dyn Store, cmd: core::command::Command) -> Result<T>
    where
        T: TryFrom<core::command::CommandOutcome, Error = core::command::WrongOutcome>,
    {
        self.execute_in(self.ws(), store, cmd)
    }

    /// [`Self::execute`] with another copy of the project as the workspace:
    /// a worktree of this checkout.
    pub(crate) fn execute_in<T>(&self, ws: &Workspace, store: &dyn Store, cmd: core::command::Command) -> Result<T>
    where
        T: TryFrom<core::command::CommandOutcome, Error = core::command::WrongOutcome>,
    {
        let ctx = core::command::ExecutionContext {
            actor: self.actor_in(ws),
            // A checkout has no stable identifier of its operator: a claim
            // judges its holder by the name.
            actor_id: None,
            repo: Some(speclink_host::binding::local_default_binding().repo.as_str().to_string()),
            env: self.env_overrides(),
            workspace: Some(ws.clone()),
            user_config_dir: Some(self.checkout.user_config_dir.clone()),
            // Only a host kit's before-command hook gives fields to an archive.
            archive_fields: Default::default(),
        };
        let (outcome, _events) = core::command::execute(store, &ctx, cmd)?;
        Ok(T::try_from(outcome)?)
    }

    /// Who the verb acts for: the caller's identity, else the git identity.
    pub(crate) fn actor(&self) -> Option<String> {
        self.actor_in(self.ws())
    }

    fn actor_in(&self, ws: &Workspace) -> Option<String> {
        self.checkout.actor.clone().or_else(|| speclink_host::context::git_identity(&ws.root))
    }

    /// The `SPECLINK_*` settings of the caller's environment.
    pub(crate) fn env_overrides(&self) -> core::config::EnvOverrides {
        core::config::EnvOverrides::from_lookup(self.checkout.env)
    }

    pub(crate) fn stdin(&self, policy: StdinPolicy) -> Option<String> {
        (self.io.stdin)(policy)
    }

    pub(crate) fn options(&self, json: bool) -> RenderOptions {
        RenderOptions { json, color: self.io.color }
    }

    pub(crate) fn emit(&self, rendered: Rendered) {
        (self.io.out)(rendered);
    }

    /// One line of stderr text that is not part of a verb's own output.
    pub(crate) fn warn(&self, line: impl std::fmt::Display) {
        self.emit(Rendered { stderr: format!("{line}\n"), ..Rendered::default() });
    }

    /// For read/analysis commands: when no change name is given and no
    /// changes exist, give the informational message and return true.
    pub(crate) fn notice_if_no_changes(&self, store: &dyn Store, name: Option<&str>) -> bool {
        let none = name.is_none() && core::model::list_changes(store).is_empty();
        if none {
            self.emit(speclink_verbs::render::no_active_changes());
        }
        none
    }

    /// The change → worktree facts of this checkout. Only a local MAIN
    /// checkout with the policy on yields any — everywhere else the map is
    /// empty and git is never spawned.
    pub(crate) fn worktree_facts(&self, store: &FsStore) -> WorktreeFacts {
        speclink_host::worktree::observed_facts(self.ws(), store, self.checkout.env)
    }

    /// The worktree observation surface of a read (`list`, `show`, `plan`):
    /// the facts plus the overlay store built from them. With no facts,
    /// `list` and `plan` read `store` directly.
    pub(crate) fn worktree_overlay<'s>(&self, store: &'s FsStore) -> (WorktreeFacts, WorktreeOverlay<'s>) {
        let facts = self.worktree_facts(store);
        let copies = facts
            .iter()
            .map(|(name, e)| {
                let copy: Box<dyn Store> = Box::new(FsStore::new(&e.path, &self.ws().spec_dir_name));
                (name.clone(), copy)
            })
            .collect();
        (facts, WorktreeOverlay::new(store, copies))
    }
}

pub(crate) fn store_of(ws: &Workspace) -> FsStore {
    FsStore::new(&ws.root, &ws.spec_dir_name)
}

/// The engine command a verb converts to. Every verb without one (drift, the
/// two `scope`s, …) has its own arm; one that slips through is an error, not
/// a panic.
pub(crate) fn engine_command(target: Result<CommandTarget, CommandError>) -> Result<core::command::Command> {
    match target? {
        CommandTarget::Command(cmd) => Ok(cmd),
        CommandTarget::LocalOnly { verb, .. } => anyhow::bail!("'{verb}' has no engine command"),
    }
}

/// The engine command of a verb that needs no caller data (no stdin, no
/// worktree facts, no git facts).
pub(crate) fn plain_command(verb: &impl ToCommand) -> Result<core::command::Command> {
    engine_command(verb.to_command(VerbInputs::default()))
}

/// The branch the checkout at `root` is on. `None` on a detached HEAD and
/// outside a git checkout: there is then no branch to report. Guarded on
/// `.git` like `core::tasks::head_commit`: a project nested inside an ancestor
/// repo must not report the ancestor's branch. The user did not type this
/// value, so a name the engine would refuse (git allows some that the engine's
/// shape rule or the change's metadata does not) is left out instead of
/// failing the verb: `checked_branch` is the engine's whole test.
pub(crate) fn git_branch(root: &std::path::Path) -> Option<String> {
    if !root.join(".git").exists() {
        return None;
    }
    core::util::git(root, &["branch", "--show-current"])
        .filter(|branch| core::model::checked_branch(branch).is_ok())
}

/// An error whose code is not one the engine's own markers carry.
pub(crate) fn coded(code: ErrorCode, message: impl Into<String>) -> anyhow::Error {
    CommandError::new(code, message).into()
}

/// No such change, in the quality stations' words.
pub(crate) fn station_change_not_found(change: &str) -> anyhow::Error {
    coded(ErrorCode::NotFound, format!("change not found: {change}"))
}

/// No such change, in the words of the verbs that move or archive one.
pub(crate) fn lifecycle_change_not_found(change: &str) -> anyhow::Error {
    coded(ErrorCode::NotFound, format!("Change '{change}' not found."))
}

/// A failure of the host's git checks: the checkout is not in the state the
/// verb needs (not a git checkout, a commit that is not there, a file that is
/// not committed, a selection that no longer matches), which is a refusal. A
/// file that cannot be read or written, or a git that does not start, keeps
/// its own class. The message is the same either way.
pub(crate) fn git_precondition(e: anyhow::Error) -> anyhow::Error {
    if e.chain().any(|cause| cause.is::<std::io::Error>()) {
        return e;
    }
    coded(ErrorCode::Refused, e.to_string())
}

/// An arm's error as the verb's failure: a code already given is kept, a
/// Server's failure has the code of its kind, and the engine's markers decide
/// the rest.
pub(crate) fn failure(e: anyhow::Error) -> CommandError {
    let e = match e.downcast::<CommandError>() {
        Ok(given) => return given,
        Err(e) => e,
    };
    let Some(from_server) = e.downcast_ref::<RemoteError>() else { return core::command::classify(e) };
    let code = match from_server.kind() {
        FailureKind::InvalidArgument => ErrorCode::InvalidArgv,
        FailureKind::InvalidConfig => ErrorCode::InvalidConfig,
        FailureKind::NotFound => ErrorCode::NotFound,
        FailureKind::Refused => ErrorCode::Refused,
        // The engine has no code for the first three: `code_of` names them.
        FailureKind::RevisionConflict
        | FailureKind::PermissionDenied
        | FailureKind::Unavailable
        | FailureKind::Other => ErrorCode::Error,
    };
    CommandError { code, message: e.to_string(), source: Some(e) }
}

/// See [`crate::code_of`].
pub(crate) fn code_of(error: &CommandError) -> &'static str {
    let from_server = error.source.as_ref().and_then(|source| source.downcast_ref::<RemoteError>());
    match from_server.map(RemoteError::kind) {
        Some(FailureKind::PermissionDenied) => "permission_denied",
        Some(FailureKind::RevisionConflict) => "revision_conflict",
        Some(FailureKind::Unavailable) => "unavailable",
        _ => error.code.as_str(),
    }
}

/// A Server's failure in the verb's own words, still with the Server's kind.
pub(crate) fn reworded(e: RemoteError, message: String) -> anyhow::Error {
    anyhow::Error::new(e).context(message)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_verb_without_an_engine_command_is_an_error_not_a_panic() {
        let target =
            Ok(CommandTarget::LocalOnly { verb: "drift", reason: speclink_verbs::LocalOnlyReason::NeedsCheckout });
        let err = engine_command(target).expect_err("LocalOnly has no engine command");
        assert!(err.to_string().contains("drift"), "{err}");
    }

    #[test]
    fn a_failed_git_check_is_refused_and_a_failed_read_is_an_error() {
        let refused = failure(git_precondition(anyhow::anyhow!("'x' is not an ancestor of HEAD")));
        assert_eq!((refused.code, refused.message.as_str()), (ErrorCode::Refused, "'x' is not an ancestor of HEAD"));

        let denied = std::io::Error::new(std::io::ErrorKind::PermissionDenied, "denied");
        let failed = failure(git_precondition(anyhow::Error::new(denied).context("cannot write snapshot s")));
        assert_eq!((failed.code, failed.message.as_str()), (ErrorCode::Error, "cannot write snapshot s"));
    }

    #[test]
    fn a_failure_keeps_the_code_and_the_text_the_verb_gave() {
        let given = failure(station_change_not_found("ghost"));
        assert_eq!((given.code, given.message.as_str()), (ErrorCode::NotFound, "change not found: ghost"));
        let marked = failure(anyhow::Error::new(core::command::InvalidContent("bad round".into())));
        assert_eq!((marked.code, marked.message.as_str()), (ErrorCode::InvalidArgv, "bad round"));
        let plain = failure(anyhow::anyhow!("no server").context("could not read"));
        assert_eq!((plain.code, plain.message.as_str()), (ErrorCode::Error, "could not read"));
    }
}
