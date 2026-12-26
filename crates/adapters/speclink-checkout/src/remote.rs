//! The remote side: a Server connection the caller has made, and what the
//! remote arms of several families share.

use anyhow::Result;
use speclink_core as core;
use speclink_core::command::ErrorCode;
use speclink_protocol::binding::BindingResponse;
use speclink_protocol::query::ChangeSummary;
use speclink_remote::client::Client;

use speclink_verbs::families::fields::FieldArgs;
use speclink_verbs::render::fields::{edited, FieldKind};

use crate::facts::{coded, Run};

/// Specs on a Server: the connection after its binding handshake, and what
/// the Server declared in it.
pub struct RemoteSpecs {
    pub(crate) client: Client,
    /// The handshake's `capabilities.fields`: the Server keeps free fields.
    keeps_fields: bool,
    /// The handshake's `capabilities.archiveFlags`: the Server does the flags
    /// that skip an archive check.
    pub(crate) does_archive_flags: bool,
    /// The handshake's `capabilities.stampCarry`: the Server gives the stamps
    /// to a checkout and takes its verdicts on them.
    pub(crate) carries_stamps: bool,
    /// The handshake's `capabilities.skills`: the Server gives a checkout its
    /// skill files.
    pub(crate) gives_skills: bool,
    /// Which Server and scope this is, by its address and the ids of the
    /// handshake: an address can be given to another Server, and two Servers
    /// can use the same ids. `None` when the caller cannot tell it
    /// ([`RemoteSpecs::without_source`]).
    pub(crate) source: Option<String>,
}

impl RemoteSpecs {
    /// `client` carries the credential and the repo the handshake confirmed
    /// ([`Client::with_confirmed_repo`]);
    /// `binding` is that handshake's answer.
    pub fn new(client: Client, binding: &BindingResponse) -> RemoteSpecs {
        RemoteSpecs {
            source: Some(format!("{} {}/{}", client.base_url(), binding.project.id, binding.repo.id)),
            client,
            keeps_fields: binding.capabilities.fields,
            does_archive_flags: binding.capabilities.archive_flags,
            carries_stamps: binding.capabilities.stamp_carry,
            gives_skills: binding.capabilities.skills.is_some(),
        }
    }

    /// For a client whose requests a function of the caller's sends: there is
    /// no address, and the ids of the handshake alone can be another Server's.
    /// The specs synced into the checkout are then downloaded at every sync,
    /// never taken for this Server's because they are there.
    pub fn without_source(self) -> RemoteSpecs {
        RemoteSpecs { source: None, ..self }
    }
}

/// One verb's run on a Server's specs, from a checkout.
pub(crate) struct RemoteRun<'r> {
    pub(crate) run: Run<'r>,
    pub(crate) specs: &'r RemoteSpecs,
}

impl<'r> std::ops::Deref for RemoteRun<'r> {
    type Target = Run<'r>;

    fn deref(&self) -> &Run<'r> {
        &self.run
    }
}

impl<'r> RemoteRun<'r> {
    pub(crate) fn client(&self) -> &'r Client {
        &self.specs.client
    }

    /// The remote arm of the four field verbs: the Server runs the edit, and
    /// its answer goes to the output function the local arm uses.
    pub(crate) fn edit_fields(&self, kind: FieldKind, field: &FieldArgs) -> Result<()> {
        let edit = field.edit()?;
        let written = match kind {
            FieldKind::Change => self.client().set_change_fields(&edit.subject, &edit.set, &edit.unset),
            FieldKind::Discussion => self.client().set_discussion_fields(&edit.subject, &edit.set, &edit.unset),
        }?;
        let outcome =
            core::command::FieldsOutcome { subject: edit.subject, fields: written.fields, changed: written.changed };
        self.emit(edited(kind, &outcome, self.options(field.json())));
        Ok(())
    }

    /// After a create that sent free fields: a Server from before free fields
    /// took the create and dropped them without a word, so the user is told
    /// (host-free-fields D7). One stderr line, with no value in it; the
    /// create stands and the verb still succeeds.
    pub(crate) fn warn_if_fields_were_not_kept(&self, sent: &speclink_protocol::command::FreeFields) {
        if !sent.is_empty() && !self.specs.keeps_fields {
            let keys: Vec<&str> = sent.keys().map(String::as_str).collect();
            self.warn(format!(
                "speclink: warning: this server did not keep the fields ({}) — it does not support free fields",
                keys.join(", ")
            ));
        }
    }

    /// Explicit name passes through; otherwise a single active change
    /// auto-selects, several is an error, and none gives the informational
    /// line and returns `Ok(None)` (a success, matching the local arms'
    /// `notice_if_no_changes`). For a verb that only looks.
    pub(crate) fn resolve_change(&self, name: Option<&str>, specify: &str) -> Result<Option<String>> {
        let picked = self.pick_change(name, specify)?;
        if picked.is_none() {
            self.emit(speclink_verbs::render::no_active_changes());
        }
        Ok(picked)
    }

    /// The change of a verb that does nothing without one (it gives a document,
    /// or writes): having none is its failure, as in a local project, and never
    /// the informational line, which a caller would take for the result.
    pub(crate) fn needed_change(&self, name: Option<&str>) -> Result<String> {
        self.pick_change(name, "Use --change to specify one:")?
            .ok_or_else(|| coded(ErrorCode::NotFound, core::command::NO_ACTIVE_CHANGES))
    }

    /// `None` when there is no active change.
    fn pick_change(&self, name: Option<&str>, specify: &str) -> Result<Option<String>> {
        if let Some(n) = name {
            return Ok(Some(n.to_string()));
        }
        let mut changes = self.changes("modified")?;
        if changes.len() > 1 {
            let names: Vec<&str> = changes.iter().map(|c| c.name.as_str()).collect();
            let message = format!("Multiple changes found. {specify} {}", names.join(", "));
            return Err(coded(ErrorCode::InvalidArgv, message));
        }
        Ok(changes.pop().map(|c| c.name))
    }

    /// The Server's active changes in the order of `sort`: the engine's rules
    /// on the name, the creation date and the modified time the Server gives.
    /// A Server that gives no modified time leaves the names in order.
    pub(crate) fn changes(&self, sort: &str) -> Result<Vec<ChangeSummary>> {
        let mut changes = self.client().list_changes()?.changes;
        changes.sort_by_cached_key(|c| {
            core::listing::ListEntry {
                name: &c.name,
                created: c.created.as_deref(),
                modified_secs: core::listing::modified_secs(c.modified_at.as_deref()),
            }
            .sort_key(sort)
        });
        Ok(changes)
    }
}
