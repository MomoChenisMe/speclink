//! The `list --json` serialization path, shared by the CLI and the Node SDK so
//! the two surfaces cannot drift (their parity is additionally locked by the
//! SDK's fixture comparison tests).

use crate::command::{ClaimRecord, LandedRecord};
use crate::model::Change;
use crate::station::{self, StationStatus};
use crate::store::{DocRef, Store};
use serde::Serialize;
use std::collections::BTreeMap;

/// One change entry of `list --json` (frozen field order).
#[derive(Debug, Serialize)]
pub struct ListChangeJson {
    #[serde(rename = "completedTasks")]
    pub completed_tasks: usize,
    pub name: String,
    pub status: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub summary: String,
    #[serde(rename = "totalTasks")]
    pub total_tasks: usize,
    /// Discussions this change reflected then went stale against — re-concluded after
    /// seal, pending re-ingest (speclink extension). Omitted when empty so the common-case
    /// `list --json` output stays byte-identical to the frozen baseline.
    #[serde(rename = "restaleFrom", skip_serializing_if = "Vec::is_empty")]
    pub restale_from: Vec<String>,
    /// Parse-failure reason when the change's `.openspec.yaml` is corrupt
    /// (fail-closed diagnostic). Omitted when valid/absent so every existing
    /// consumer's payload shape is untouched.
    #[serde(rename = "metaError", skip_serializing_if = "Option::is_none")]
    pub meta_error: Option<String>,
    /// Capability names of the change's delta specs, ascending, from the store's
    /// `delta_capabilities`. Under the main-checkout worktree overlay that store
    /// reads a mapped change from its worktree copy (like every other value here),
    /// while `show --json`'s `deltaSpecs` reads the main copy. Omitted when the
    /// change has none, so a delta-less change's payload stays byte-identical.
    #[serde(rename = "deltaCapabilities", skip_serializing_if = "Vec::is_empty")]
    pub delta_capabilities: Vec<String>,
    /// The creation date of the change's metadata, `YYYY-MM-DD`. Absent when
    /// the metadata has none or does not parse.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created: Option<String>,
    /// When a document of the change was last modified, as an RFC 3339 UTC
    /// time in whole seconds — the store's `updated_at_secs`. Absent when the
    /// store cannot tell; never 0 or an empty string. On a local checkout it
    /// is a file time, which a checkout or a copy also moves: a hint for "how
    /// long has this been idle", not a fact to decide on.
    #[serde(rename = "modifiedAt", skip_serializing_if = "Option::is_none")]
    pub modified_at: Option<String>,
    /// The change's free fields (host-free-fields D5). Omitted when the change
    /// has none, so a project that uses no free field keeps its output byte
    /// for byte.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub fields: crate::fields::Fields,
    /// The detail keys (`list --json --detail`): what the change has on
    /// record, each in the shape `show --json` gives it. All of them stay
    /// unset, and out of the output, unless the list was asked for detail;
    /// with detail each one is there only when the change has that record.
    ///
    /// The two quality stations. A station with no ticket and no stamp has
    /// nothing recorded and is not serialized.
    #[serde(skip_serializing_if = "station_unrecorded", serialize_with = "station_json")]
    pub review: Option<StationStatus>,
    #[serde(skip_serializing_if = "station_unrecorded", serialize_with = "station_json")]
    pub verify: Option<StationStatus>,
    /// Who holds the change.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub claimed: Option<ClaimRecord>,
    /// The branch recorded when work started.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub branch: Option<String>,
    /// The landing record. The list carries the commit only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub landed: Option<ListLandedJson>,
    /// Who created the change, as its metadata records it.
    #[serde(rename = "createdBy", skip_serializing_if = "Option::is_none")]
    pub created_by: Option<String>,
    /// The discussions the change came from, in the order of its metadata
    /// (the order `show --json` gives them).
    #[serde(rename = "fromDiscussions", skip_serializing_if = "Vec::is_empty")]
    pub from_discussions: Vec<String>,
    /// The first line of the proposal's Why section ([`why_excerpt`]).
    #[serde(rename = "whyExcerpt", skip_serializing_if = "Option::is_none")]
    pub why_excerpt: Option<String>,
    /// The lifecycle stage ([`crate::model::stage_of`]): with detail, every
    /// change whose metadata reads has one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stage: Option<crate::model::Stage>,
    /// The date work started.
    #[serde(rename = "startedAt", skip_serializing_if = "Option::is_none")]
    pub started_at: Option<String>,
    /// The creator's identifier, as the metadata records it.
    #[serde(rename = "createdById", skip_serializing_if = "Option::is_none")]
    pub created_by_id: Option<String>,
    /// The date every task got checked ([`crate::model::shown_ready_at`]).
    #[serde(rename = "readyAt", skip_serializing_if = "Option::is_none")]
    pub ready_at: Option<String>,
    /// How many questions the design leaves open ([`open_question_count`]).
    /// Absent when there is no design or it has no Open Questions section.
    #[serde(rename = "openQuestions", skip_serializing_if = "Option::is_none")]
    pub open_questions: Option<usize>,
    /// The linked worktree this change is being implemented in (local main
    /// checkout only, worktree policy on). Last in the field order and omitted
    /// when absent, so every existing consumer's payload stays byte-identical.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub worktree: Option<ListWorktreeJson>,
}

/// The `worktree` object of a `list --json` entry: where the change is being
/// implemented and on which branch. Both field names are already camelCase.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ListWorktreeJson {
    /// Absolute path of the worktree directory, rendered by the assembly point
    /// (the engine never handles a storage path itself).
    pub path: String,
    /// Full branch name, e.g. `speclink/add-dark-mode`.
    pub branch: String,
}

/// The `landed` object of a `list --json --detail` entry: the commit alone.
/// The report time and the reporter are in `show --json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ListLandedJson {
    pub commit: String,
}

fn station_unrecorded(status: &Option<StationStatus>) -> bool {
    !status.as_ref().is_some_and(StationStatus::is_recorded)
}

fn station_json<S: serde::Serializer>(status: &Option<StationStatus>, serializer: S) -> Result<S::Ok, S::Error> {
    status.as_ref().map(StationStatus::to_list_json).serialize(serializer)
}

/// What the order of a change list is decided from: no store and no metadata
/// document, so a list a Server sent is ordered by the same rules.
pub struct ListEntry<'a> {
    pub name: &'a str,
    /// The creation date the change can be sorted by.
    pub created: Option<&'a str>,
    /// When it was last modified, in whole seconds since the Unix epoch; 0
    /// when nobody can tell.
    pub modified_secs: u64,
}

impl ListEntry<'_> {
    /// Where the change stands in a list under `sort`, for
    /// `sort_by_cached_key` (frozen ordering contract):
    /// - "name": alphabetical.
    /// - "created": the changes with a creation date come first, newest first,
    ///   mtime-then-name tiebreak; the others follow in modified order.
    /// - everything else (default "modified", unknown values): last modified
    ///   first, whole seconds, name-ascending ties.
    pub fn sort_key(&self, sort: &str) -> impl Ord {
        use std::cmp::Reverse;
        let (created, modified_secs) = match sort {
            "name" => (None, 0),
            "created" => (self.created, self.modified_secs),
            _ => (None, self.modified_secs),
        };
        // `None` is less than every date, so reversed it stands behind them.
        (Reverse(created.map(str::to_string)), Reverse(modified_secs), self.name.to_string())
    }
}

/// Order changes for listing by [`ListEntry::sort_key`]. A creation date counts
/// only as half of a VALID metadata pair (schema AND created both present); the
/// modified time is the newest file mtime inside the change.
pub fn sort_changes(store: &dyn Store, changes: &mut [Change], sort: &str) {
    changes.sort_by_cached_key(|c| {
        let created = c.meta.schema.as_ref().and(c.meta.created.as_deref());
        ListEntry { name: &c.name, created, modified_secs: store.updated_at_secs(&c.name) }.sort_key(sort)
    });
}

fn truncate_summary(text: &str, limit: usize) -> String {
    let first_line = text.trim();
    if first_line.chars().count() <= limit {
        return first_line.to_string();
    }
    // Take the first `limit` characters verbatim (no word-boundary, no trim) and append an ellipsis.
    let head: String = first_line.chars().take(limit).collect();
    format!("{head}…")
}

/// The one-line change summary of `list`: first prose line after "## Why"
/// (fallback: first prose line anywhere), truncated to 30 characters.
pub fn proposal_summary(proposal: &str) -> String {
    // First non-empty, non-header line after "## Why" (or first prose line).
    let mut after_why = false;
    for line in proposal.lines() {
        let t = line.trim();
        if t.starts_with("## Why") {
            after_why = true;
            continue;
        }
        if after_why && !t.is_empty() && !t.starts_with('#') {
            return truncate_summary(t, 30);
        }
    }
    // Fallback: first prose line.
    for line in proposal.lines() {
        let t = line.trim();
        if !t.is_empty() && !t.starts_with('#') && !t.starts_with("<!--") {
            return truncate_summary(t, 30);
        }
    }
    String::new()
}

/// The first line with content in the proposal's first `## Why` section,
/// trimmed and not cut — the `whyExcerpt` of every output (the verbs, the HTTP
/// responses, the desktop board). Empty lines, `#` lines (a `### sub-heading`)
/// and HTML comments (from a line that starts with `<!--` to the first line
/// that holds `-->`) are no content; a `## ` line ends the section. `None`
/// when there is no Why section or the first one has no content: a later
/// `## Why` does not stand in.
pub fn why_excerpt(proposal: &str) -> Option<String> {
    let mut in_why = false;
    let mut in_comment = false;
    for line in proposal.lines() {
        let trimmed = line.trim();
        if in_comment {
            in_comment = !trimmed.contains("-->");
            continue;
        }
        if let Some(heading) = trimmed.strip_prefix("## ") {
            if in_why {
                return None;
            }
            in_why = heading.trim() == "Why";
            continue;
        }
        if !in_why || trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if trimmed.starts_with("<!--") {
            in_comment = !trimmed.contains("-->");
            continue;
        }
        return Some(trimmed.to_string());
    }
    None
}

/// How many questions a design leaves open: the top-level list items of its
/// first `## Open Questions` section (the `openQuestions` of `show --json`,
/// `list --json --detail` and the change-list response). `None` when the
/// design has no such section — "not written" stays apart from "0 open".
///
/// The section starts at the first line that is `## Open Questions` with no
/// leading whitespace (trailing whitespace is ignored), and the next `## `
/// line ends it. A top-level item is a line with
/// no leading space or tab that starts with `- `, `* `, `+ `, or one to nine
/// digits then `.` or `)` then a space. Lines in a fenced block (a line that
/// starts with three backticks or tildes opens one, and the next line that
/// starts with the same three closes it) and in an HTML comment (from a line
/// that starts with `<!--` once its leading whitespace is gone, to the first
/// line that holds `-->`) do not count, start nothing and end nothing. The
/// text of an item is not read: a "- None." item counts as 1.
pub fn open_question_count(design: &str) -> Option<usize> {
    let mut count = None;
    let mut fence = None;
    let mut in_comment = false;
    for line in design.lines() {
        if in_comment {
            in_comment = !line.contains("-->");
            continue;
        }
        if let Some(marker) = crate::util::fence_marker(line) {
            match fence {
                None => fence = Some(marker),
                Some(open) if open == marker => fence = None,
                Some(_) => {}
            }
            continue;
        }
        if fence.is_some() {
            continue;
        }
        if line.trim_start().starts_with("<!--") {
            in_comment = !line.contains("-->");
            continue;
        }
        match &mut count {
            None if line.trim_end() == "## Open Questions" => count = Some(0),
            None => {}
            Some(_) if line.starts_with("## ") => break,
            Some(n) if is_top_level_item(line) => *n += 1,
            Some(_) => {}
        }
    }
    count
}

/// `- `, `* `, `+ `, or one to nine digits then `.` or `)` then a space, at
/// the very start of the line. Byte checks only: no slicing, so any text is safe.
fn is_top_level_item(line: &str) -> bool {
    let b = line.as_bytes();
    if matches!(b, [b'-' | b'*' | b'+', b' ', ..]) {
        return true;
    }
    let digits = b.iter().take_while(|c| c.is_ascii_digit()).count();
    (1..=9).contains(&digits) && matches!(b.get(digits..digits + 2), Some([b'.' | b')', b' ']))
}

/// (complete, total) checkbox counts of a change's tasks.md.
pub fn task_counts(store: &dyn Store, change: &Change) -> (usize, usize) {
    let c = crate::tasks::counts_for(store, &change.name);
    (c.complete, c.total)
}

/// The `changes` items of `list --json`, in the given (already sorted) order.
pub fn changes_json(store: &dyn Store, changes: &[Change]) -> Vec<ListChangeJson> {
    changes_json_detail(store, changes, &BTreeMap::new(), false)
}

/// `changes_json` plus the local worktree observation surface: entries named in
/// `worktrees` gain the `worktree` object. Callers without worktree facts use
/// [`changes_json`] — an empty map is byte-for-byte the frozen output, by
/// construction rather than by convention.
pub fn changes_json_with(
    store: &dyn Store,
    changes: &[Change],
    worktrees: &BTreeMap<String, ListWorktreeJson>,
) -> Vec<ListChangeJson> {
    changes_json_detail(store, changes, worktrees, false)
}

/// [`changes_json_with`], and with `detail` the detail keys of every change
/// whose metadata reads. Each comes from where `show` takes it: the
/// stations from [`station::recorded_status`], the claim and the landing from
/// the same two records. Without `detail` nothing here runs, so the output and
/// what the store is asked for are the ones of [`changes_json_with`].
pub fn changes_json_detail(
    store: &dyn Store,
    changes: &[Change],
    worktrees: &BTreeMap<String, ListWorktreeJson>,
    detail: bool,
) -> Vec<ListChangeJson> {
    if detail {
        // Every open ticket is read for its rounds, and every design for its
        // open questions: one batch for a store that pays per call. A change
        // whose metadata is broken reports neither.
        let docs: Vec<DocRef<'_>> = changes
            .iter()
            .filter(|c| c.meta_error.is_none())
            .flat_map(|c| {
                [station::REVIEW.doc, station::VERIFY.doc, "design.md"]
                    .map(|artifact| DocRef::Artifact { change: &c.name, artifact })
            })
            .collect();
        store.prefetch(&docs);
    }
    changes
        .iter()
        .map(|c| {
            let (complete, total) = task_counts(store, c);
            let proposal = store.read_artifact(&c.name, "proposal.md").unwrap_or_default();
            // A corrupt metadata document reads as the default one, which
            // holds no claim, branch or landing; `recorded_status` gives no
            // station for it, also when a ticket lies beside it.
            let meta = detail.then_some(&c.meta);
            // The keys derived from the metadata stay out for a corrupt one.
            let readable = meta.filter(|_| c.meta_error.is_none());
            let progress = readable.map(|m| {
                crate::model::Progress::of(m.started_at.as_deref(), m.ready_at.as_deref(), complete, total)
            });
            ListChangeJson {
                completed_tasks: complete,
                name: c.name.clone(),
                // "done" only when every task is checked (and there is at least one).
                status: if total > 0 && complete == total {
                    "done".to_string()
                } else {
                    "in-progress".to_string()
                },
                summary: proposal_summary(&proposal),
                total_tasks: total,
                restale_from: c.meta.restale_from(),
                meta_error: c.meta_error.clone(),
                delta_capabilities: store.delta_capabilities(&c.name),
                created: c.meta.created.clone(),
                modified_at: modified_at(store.updated_at_secs(&c.name)),
                fields: c.meta.fields.clone(),
                review: meta.and_then(|_| station::recorded_status(&station::REVIEW, store, c)),
                verify: meta.and_then(|_| station::recorded_status(&station::VERIFY, store, c)),
                claimed: meta.and_then(|m| {
                    ClaimRecord::new(m.claimed_by.clone(), m.claimed_by_id.clone(), m.claimed_at.clone())
                }),
                branch: meta.and_then(|m| m.branch.clone()),
                landed: meta
                    .and_then(|m| LandedRecord::new(m.landed_commit.clone(), m.landed_at.clone(), m.landed_by.clone()))
                    .map(|landed| ListLandedJson { commit: landed.commit }),
                created_by: meta.and_then(|m| m.created_by.clone()),
                from_discussions: meta.map(|m| m.from_discussions()).unwrap_or_default(),
                why_excerpt: readable.and_then(|_| why_excerpt(&proposal)),
                stage: progress.as_ref().map(|p| p.stage),
                started_at: readable.and_then(|m| m.started_at.clone()),
                created_by_id: readable.and_then(|m| m.created_by_id.clone()),
                ready_at: progress.and_then(|p| p.ready_at),
                open_questions: readable
                    .and_then(|_| store.read_artifact(&c.name, "design.md"))
                    .and_then(|design| open_question_count(&design)),
                worktree: worktrees.get(&c.name).cloned(),
            }
        })
        .collect()
}

/// Whole seconds since the Unix epoch as an RFC 3339 UTC time. 0 is a store
/// that cannot tell, so it gives nothing; a value past what RFC 3339 can
/// state (year 9999) gives nothing either.
pub(crate) fn modified_at(secs: u64) -> Option<String> {
    use chrono::Datelike;
    if secs == 0 {
        return None;
    }
    let at = chrono::DateTime::from_timestamp(i64::try_from(secs).ok()?, 0)?;
    (at.year() <= 9999).then(|| at.to_rfc3339_opts(chrono::SecondsFormat::Secs, true))
}

/// The whole seconds of a time [`modified_at`] gave, for the order of a list.
/// 0, "nobody can tell", when there is none or the text is no such time.
pub fn modified_secs(modified_at: Option<&str>) -> u64 {
    modified_at
        .and_then(|text| chrono::DateTime::parse_from_rfc3339(text).ok())
        .and_then(|at| u64::try_from(at.timestamp()).ok())
        .unwrap_or(0)
}

/// One item of `list --archived --json`: an archived change. The order of the
/// fields is the output order; every key past `verifyOutcome` is there only
/// when it has a value.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ListArchivedJson {
    pub dated_name: String,
    /// `YYYY-MM-DD` from the start of `dated_name`; empty when the name has
    /// no date.
    pub date: String,
    /// `dated_name` without its date; the whole name when it has none.
    pub name: String,
    pub review_outcome: ListArchivedOutcome,
    pub verify_outcome: ListArchivedOutcome,
    /// The two task counts, both or neither: there when the archived change
    /// has a task list.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tasks_total: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tasks_done: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_by: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub from_discussions: Vec<String>,
    /// The creator's identifier, as the archived metadata records it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_by_id: Option<String>,
    /// The capabilities of the archived change's delta specs, ascending.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub delta_capabilities: Vec<String>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub fields: crate::fields::Fields,
    /// The first line of the archived proposal's Why section ([`why_excerpt`]).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub why_excerpt: Option<String>,
}

/// A station's outcome on an archived change, as the archived list prints it:
/// `none`, `stamped` or `notPassed` for the outcomes this Engine names, and
/// the text as it came for one that only a newer server names.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(untagged)]
pub enum ListArchivedOutcome {
    Known(station::ArchivedOutcome),
    Other(String),
}

/// The items of `list --archived --json`, newest dated name first. One
/// implementation for every entry point: the CLI and the host kit run it as
/// the `list` command, and the remote door's archived list calls it on its
/// store view.
///
/// Each item is judged by the archived documents alone: the task counts from
/// the task list, the two outcomes by [`station::archived_outcome`] (the
/// station's ticket archived with the change, else a stamp in the metadata,
/// else nothing), the why line from the proposal. Metadata that does not parse
/// reads as having no stamp, creator, source discussion or field; the item is
/// still listed.
pub fn archived_json(store: &dyn Store) -> Vec<ListArchivedJson> {
    let mut names = store.list_archived_changes();
    names.sort_by(|a, b| b.cmp(a));
    // Every document an item reads, in one batch for a store that pays per call.
    let docs: Vec<DocRef<'_>> = names
        .iter()
        .flat_map(|dated_name| {
            [
                DocRef::ArchivedMeta { dated_name },
                DocRef::ArchivedArtifact { dated_name, artifact: "tasks.md" },
                DocRef::ArchivedArtifact { dated_name, artifact: station::REVIEW.doc },
                DocRef::ArchivedArtifact { dated_name, artifact: station::VERIFY.doc },
                DocRef::ArchivedArtifact { dated_name, artifact: "proposal.md" },
            ]
        })
        .collect();
    store.prefetch(&docs);
    names.iter().map(|dated_name| archived_item(store, dated_name)).collect()
}

fn archived_item(store: &dyn Store, dated_name: &str) -> ListArchivedJson {
    let (date, name) = split_dated_name(dated_name);
    let tasks = store.read_archived_artifact(dated_name, "tasks.md").map(|text| {
        let (total, done, _) = crate::tasks::progress(&crate::tasks::parse(&text));
        (total, done)
    });
    let meta = crate::model::ChangeMeta::from_text(store.read_archived_meta(dated_name).as_deref()).unwrap_or_default();
    let outcome = |st: &station::Station| {
        let ticket_archived = store.read_archived_artifact(dated_name, st.doc).is_some();
        ListArchivedOutcome::Known(station::archived_outcome(st, &meta, ticket_archived))
    };
    ListArchivedJson {
        dated_name: dated_name.to_string(),
        date: date.to_string(),
        name: name.to_string(),
        review_outcome: outcome(&station::REVIEW),
        verify_outcome: outcome(&station::VERIFY),
        tasks_total: tasks.map(|(total, _)| total),
        tasks_done: tasks.map(|(_, done)| done),
        from_discussions: meta.from_discussions(),
        created_by: meta.created_by,
        created_by_id: meta.created_by_id,
        delta_capabilities: store.archived_delta_capabilities(dated_name),
        fields: meta.fields,
        // From the proposal alone: unreadable metadata does not take it away.
        why_excerpt: store.read_archived_artifact(dated_name, "proposal.md").and_then(|text| why_excerpt(&text)),
    }
}

/// The date and the name of an archived change, by the rule the archived
/// list has always answered with: a `-` at bytes 4, 7 and 10, digits not
/// checked, and no date at all when the name does not fit. It is lenient on
/// purpose; changing it would change the `date` and `name` every archived
/// list returns.
pub fn split_dated_name(dated_name: &str) -> (&str, &str) {
    let bytes = dated_name.as_bytes();
    if bytes.len() > 11
        && bytes.get(4) == Some(&b'-')
        && bytes.get(7) == Some(&b'-')
        && bytes.get(10) == Some(&b'-')
        && dated_name.is_char_boundary(10)
        && dated_name.is_char_boundary(11)
    {
        (&dated_name[..10], &dated_name[11..])
    } else {
        ("", dated_name)
    }
}

/// What one canonical spec's text says about itself: the keys that
/// `list --specs --json --detail` adds to the item of that spec. It serializes
/// as those keys, so their names and the "no value, no key" rule are here once.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SpecDetail {
    /// How many [`requirement_names`] the text has.
    pub requirement_count: usize,
    /// The first non-empty line of a `## Purpose` section, trimmed and not cut.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub purpose_excerpt: Option<String>,
    /// The `@trace` block with the latest `updated`.
    #[serde(flatten)]
    pub last_change: Option<SpecLastChange>,
}

/// The change that last added or modified a requirement of a spec, and the
/// day it did. One value, so that the two keys are there together or not at all.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SpecLastChange {
    /// The `source` of the block.
    #[serde(rename = "lastChange")]
    pub change: String,
    /// The first 10 characters of its `updated`: `YYYY-MM-DD`, no time zone applied.
    #[serde(rename = "lastChangeDate")]
    pub date: String,
}

/// One `@trace` block of a spec's text: its first `source:` line and its first
/// `updated:` line that have a value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct TraceBlock<'a> {
    source: Option<&'a str>,
    updated: Option<&'a str>,
}

/// The `@trace` blocks of a text, in document order. A block runs from a line
/// that starts with `<!-- @trace` to the first line after it that holds `-->`.
/// A block that opens and closes on one line is not given, and neither is a
/// block that is not closed. A field line with no value is no field, and a
/// field on the closing line ends before the `-->`.
fn trace_blocks(text: &str) -> impl Iterator<Item = TraceBlock<'_>> {
    let mut lines = text.lines().map(str::trim);
    std::iter::from_fn(move || {
        lines.by_ref().find(|line| line.starts_with("<!-- @trace") && !line.contains("-->"))?;
        let mut block = TraceBlock { source: None, updated: None };
        for line in lines.by_ref() {
            let (fields, closed) = match line.split_once("-->") {
                Some((before, _)) => (before, true),
                None => (line, false),
            };
            let field = |key| fields.strip_prefix(key).map(str::trim).filter(|value| !value.is_empty());
            if let Some(value) = field("source:") {
                block.source.get_or_insert(value);
            } else if let Some(value) = field("updated:") {
                block.updated.get_or_insert(value);
            }
            if closed {
                return Some(block);
            }
        }
        None
    })
}

/// The name of the requirement that this line starts, if it does.
fn requirement_name(line: &str) -> Option<&str> {
    line.trim().strip_prefix("### Requirement:").map(str::trim)
}

/// The names of the requirements in a spec's text, in document order.
pub fn requirement_names(text: &str) -> impl Iterator<Item = &str> {
    text.lines().filter_map(requirement_name)
}

/// The summary of a canonical spec's full text. It reads lines only: no store,
/// no path, and any text gives a value.
///
/// Of the [`trace_blocks`], only one with a `source`, and an `updated` that
/// starts with `YYYY-MM-DD` (the shape, not the calendar), is a candidate. The
/// latest wins: the first 10 characters are compared first, then the full
/// string; an equal one does not replace the one before it.
pub fn spec_detail(text: &str) -> SpecDetail {
    let mut requirement_count = 0;
    let mut purpose_excerpt = None;
    let mut in_purpose = false;
    for line in text.lines() {
        let trimmed = line.trim();
        if requirement_name(trimmed).is_some() {
            requirement_count += 1;
        }
        if let Some(heading) = trimmed.strip_prefix("## ") {
            in_purpose = heading.trim() == "Purpose";
        } else if in_purpose && purpose_excerpt.is_none() && !trimmed.is_empty() {
            purpose_excerpt = Some(trimmed.to_string());
        }
    }
    // (source, updated) of the candidate that wins so far.
    let mut latest: Option<(&str, &str)> = None;
    for block in trace_blocks(text) {
        let (Some(source), Some(updated)) = (block.source, block.updated) else { continue };
        if crate::util::starts_with_date(updated)
            && latest.is_none_or(|(_, best)| (&updated[..10], updated) > (&best[..10], best))
        {
            latest = Some((source, updated));
        }
    }
    SpecDetail {
        requirement_count,
        purpose_excerpt,
        last_change: latest
            .map(|(source, updated)| SpecLastChange { change: source.to_string(), date: updated[..10].to_string() }),
    }
}

/// One item of the `specs` section. Without `detail` it is the `id` and the
/// `path` it always was.
#[derive(Serialize)]
struct SpecItemJson<'a> {
    id: &'a str,
    path: std::borrow::Cow<'a, str>,
    #[serde(flatten)]
    detail: Option<SpecDetail>,
}

/// The `specs` items of `list --specs --json`. With `detail` every item also
/// has the keys of [`SpecDetail`]: `requirementCount` always (0 for a spec
/// that does not read), the other three only when they have a value. Without
/// `detail` no spec text is read, and the output is the one it always was.
pub fn specs_json_items(store: &dyn Store, detail: bool) -> serde_json::Value {
    let mut specs = store.list_canonical_capabilities();
    specs.sort();
    if detail {
        // Every spec's text is read: one batch for a store that pays per call.
        let texts: Vec<DocRef<'_>> = specs.iter().map(|s| DocRef::CanonicalSpec { capability: s }).collect();
        store.prefetch(&texts);
    }
    let items: Vec<serde_json::Value> = specs
        .iter()
        .map(|s| {
            // The listed path is the capability's directory (its spec.md parent).
            let dir = store.canonical_spec_path(s).parent().map(|p| p.to_path_buf()).unwrap_or_default();
            let item = SpecItemJson {
                id: s,
                path: dir.to_string_lossy(),
                detail: detail.then(|| spec_detail(&store.read_canonical_spec(s).unwrap_or_default())),
            };
            serde_json::to_value(item).unwrap_or_default()
        })
        .collect();
    serde_json::Value::Array(items)
}

#[cfg(test)]
mod tests {
    use super::{
        changes_json, changes_json_detail, changes_json_with, modified_at, modified_secs, split_dated_name, ListEntry,
        ListWorktreeJson,
    };
    use crate::teststore::TestStore;
    use std::collections::BTreeMap;

    fn demo_store(tag: &str) -> TestStore {
        let store = TestStore::with_meta(tag, "schema: spec-driven\ncreated: 2026-07-01\n");
        store.put_artifact(tag, "proposal.md", "## Why\n\nDemo.\n");
        store.put_artifact(tag, "tasks.md", "## 1. Group\n\n- [ ] 1.1 First task\n- [x] 1.2 Second task\n");
        store
    }

    // --- the order of a list, from its values alone (remote-checkout-parity D4) ---

    /// The names of `entries` (name, creation date, modified seconds) in the
    /// order of `sort`.
    fn order(sort: &str, entries: &[(&'static str, Option<&str>, u64)]) -> Vec<&'static str> {
        let mut entries = entries.to_vec();
        entries.sort_by_cached_key(|(name, created, modified_secs)| {
            ListEntry { name, created: *created, modified_secs: *modified_secs }.sort_key(sort)
        });
        entries.into_iter().map(|(name, ..)| name).collect()
    }

    #[test]
    fn the_order_needs_only_the_name_the_creation_date_and_the_modified_time() {
        // `a` is the newest change and `b` was touched last; `d` and `e` have
        // no creation date a list can sort by.
        let entries = [
            ("e", None, 300),
            ("d", None, 400),
            ("a", Some("2026-07-03"), 100),
            ("c", Some("2026-07-01"), 100),
            ("b", Some("2026-07-01"), 500),
        ];
        for (sort, want) in [
            ("name", ["a", "b", "c", "d", "e"]),
            ("created", ["a", "b", "c", "d", "e"]),
            ("modified", ["b", "d", "e", "a", "c"]),
            ("no-such-order", ["b", "d", "e", "a", "c"]),
            ("", ["b", "d", "e", "a", "c"]),
        ] {
            assert_eq!(order(sort, &entries), want, "--sort {sort:?}");
        }
    }

    #[test]
    fn equal_times_and_no_times_fall_back_to_the_name() {
        for secs in [0, 1_794_452_400] {
            for sort in ["modified", "created"] {
                assert_eq!(order(sort, &[("b", None, secs), ("a", None, secs)]), ["a", "b"], "{sort} at {secs}");
            }
        }
        let same_day = [("b", Some("2026-07-01"), 7), ("a", Some("2026-07-01"), 7)];
        assert_eq!(order("created", &same_day), ["a", "b"]);
    }

    #[test]
    fn a_reported_time_reads_back_as_the_seconds_it_came_from() {
        for secs in [1, 1_794_452_400] {
            assert_eq!(modified_secs(modified_at(secs).as_deref()), secs);
        }
        // The seconds decide, whatever offset or fraction the text has.
        assert_eq!(modified_secs(Some("2026-11-12T11:00:00.999+08:00")), 1_794_452_400);
        // No time, a text that is none, and a time before 1970 are "cannot tell".
        for unknown in [None, Some(""), Some("yesterday"), Some("1969-12-31T23:59:59Z")] {
            assert_eq!(modified_secs(unknown), 0, "{unknown:?}");
        }
    }

    // --- the first line of Why (change-and-discussion-list-fields D1) ---

    #[test]
    fn why_excerpt_is_the_first_non_empty_line_of_the_why_section_verbatim() {
        // spec verb-contract「清單的詳細輸出與 show 帶說明、階段與時間」：原文、去掉前後空白、不截斷。
        let line = "這個變更讓 Desktop Client Credentials 登入可以在沒有瀏覽器的機器上完成。";
        let proposal = format!("## Why\n\n   {line}  \n\n第二行。\n\n## What Changes\n\n- x\n");
        assert_eq!(super::why_excerpt(&proposal).as_deref(), Some(line));
        assert!(line.chars().count() > 30, "longer than the summary's limit, and not cut");
        // A Why section after other text is found too.
        assert_eq!(super::why_excerpt("# Title\n\nIntro.\n\n## Why\nReason.\n").as_deref(), Some("Reason."));
    }

    #[test]
    fn why_excerpt_skips_headings_and_html_comments() {
        // spec verb-contract Scenario「Why 段落開頭是子標題或註解」與「第一個 Why 段落沒有內容」
        // （change-and-discussion-list-fields D10）。
        let line = "這次要補上說明。";
        for (case, proposal) in [
            ("a sub-heading and a comment over two lines", format!("## Why\n\n### 背景\n<!-- 佔位\n還沒寫 -->\n{line}\n")),
            ("a one-line comment", format!("## Why\n<!-- TBD -->\n\n{line}\n")),
            ("a deeper heading", format!("## Why\n#### 細節\n{line}\n")),
            ("a plain first line", format!("## Why\n\n{line}\n\n### 背景\n")),
        ] {
            assert_eq!(super::why_excerpt(&proposal).as_deref(), Some(line), "{case}");
        }
        let later = "## Why\n\n<!-- 只有註解 -->\n\n## Impact\n\n## Why\n\n後面的說明。\n";
        assert_eq!(super::why_excerpt(later), None, "the second Why section does not stand in");
        let commented_out = "## Why\n\n<!--\n## Impact\n-->\n\n還在 Why 裡。\n";
        assert_eq!(super::why_excerpt(commented_out).as_deref(), Some("還在 Why 裡。"), "a heading inside a comment ends nothing");
    }

    #[test]
    fn why_excerpt_has_no_value_without_a_line_in_the_why_section() {
        for (case, proposal) in [
            ("no proposal text", ""),
            ("no Why section", "## What Changes\n\n- x\n"),
            ("an empty Why section", "## Why\n\n   \n"),
            ("the next line is under the next heading", "## Why\n\n## What Changes\n\n- x\n"),
            ("only the first Why section counts", "## Why\n\n## Impact\n\n## Why\n\nLater.\n"),
        ] {
            assert_eq!(super::why_excerpt(proposal), None, "{case}");
        }
    }

    // --- the open questions of a design (design-open-questions-count) ---

    /// A design whose Open Questions section holds `body`.
    fn design_with(body: &str) -> String {
        format!("## Context\n\n背景。\n\n## Risks / Trade-offs\n\n- [風險] → 對策\n\n## Open Questions\n\n{body}\n")
    }

    #[test]
    fn open_question_count_counts_the_top_level_list_items() {
        // spec verb-contract Example「段落內容與問題數」：一列一個案例。
        let note = "<!-- One \"- \" list item per question that is still open. When no question is open, write one sentence, not a list item. -->";
        for (case, body, want) in [
            ("一句話「無。」", "無。", 0),
            ("一句話「(none)」", "(none)", 0),
            ("只有範本的那一行 HTML 註解", note, 0),
            ("「- 無。」一個清單項目", "- 無。", 1),
            ("巢狀的子項目不算", "- 甲？\n  - 甲的補充\n- 乙？", 2),
            ("編號清單算", "1. 甲？\n2. 乙？\n3) 丙？", 3),
            ("三種項目符號都算", "* 甲？\n+ 乙？", 2),
            ("區塊裡的行不算，也不結束段落", "- 甲？\n\n```\n- 不是問題\n## 不是標題\n```\n\n- 乙？", 2),
            ("下一個二級標題結束段落", "- 甲？\n## Notes\n- 不屬於這一段", 1),
            ("另一種符號不結束區塊", "- 甲？\n~~~\n```\n- 不是問題\n- 也不是\n~~~\n- 乙？", 2),
            ("註解的起點不看行首空白", "- 甲？\n  <!-- 縮排的註解\n- 註解裡\n-->\n- 乙？", 2),
        ] {
            assert_eq!(super::open_question_count(&design_with(body)), Some(want), "{case}");
        }
        // spec verb-contract Scenario「清單的詳細輸出與 show 回報相同的問題數」。
        assert_eq!(super::open_question_count(&design_with("- 匯出要不要分頁？\n- 權限跟誰走？")), Some(2));
    }

    #[test]
    fn open_question_count_finds_only_the_first_english_section() {
        // spec verb-contract Scenario「沒有設計文件或沒有這個段落時鍵不出現」與「只認英文的標題，只算第一個段落」。
        assert_eq!(super::open_question_count(""), None, "no design text");
        assert_eq!(super::open_question_count("## Context\n\nx\n\n## Decisions\n\n- a\n"), None, "no section");
        assert_eq!(super::open_question_count("## Context\n\nx\n\n## 待決問題\n\n- 甲？\n- 乙？\n"), None, "a translated heading");
        let twice = "## Open Questions\n\n- 甲？\n\n## Notes\n\nx\n\n## Open Questions\n\n- 乙？\n- 丙？\n- 丁？\n";
        assert_eq!(super::open_question_count(twice), Some(1), "only the first section counts");
    }

    #[test]
    fn open_question_count_reads_the_heading_line_loosely_and_crlf_the_same() {
        let trailing = "## Context\n\nx\n\n## Open Questions   \n\n- 甲？\n- 乙？\n";
        assert_eq!(super::open_question_count(trailing), Some(2), "trailing spaces on the heading line");
        let body = "- 甲？\n  - 補充\n\n```\n- 不是問題\n```\n<!--\n- 註解\n-->\n1) 乙？\n## Notes\n- 不屬於這一段";
        let lf = design_with(body);
        let crlf = lf.replace('\n', "\r\n");
        assert_eq!(super::open_question_count(&lf), Some(2));
        assert_eq!(super::open_question_count(&crlf), super::open_question_count(&lf), "CRLF counts like LF");
    }

    #[test]
    fn open_question_count_skips_a_heading_in_a_fence_or_a_comment() {
        // spec verb-contract Scenario「圍欄與註解裡的標題不開始段落」。
        // A design that shows the template in a fenced block: the heading in the block starts nothing.
        let shown = "## Decisions\n\n```markdown\n## Open Questions\n\n- 範例\n```\n\n## Open Questions\n\n- 甲？\n- 乙？\n";
        assert_eq!(super::open_question_count(shown), Some(2), "a heading in a fence, then the section");
        let only_shown = "## Decisions\n\n```markdown\n## Open Questions\n\n- 範例\n```\n";
        assert_eq!(super::open_question_count(only_shown), None, "a heading in a fence only");
        let commented = "## Context\n\nx\n\n<!--\n## Open Questions\n\n- 範例\n-->\n";
        assert_eq!(super::open_question_count(commented), None, "a heading in a comment only");
        let then_real = format!("{commented}\n## Open Questions\n\n- 甲？\n");
        assert_eq!(super::open_question_count(&then_real), Some(1), "a heading in a comment, then the section");
    }

    #[test]
    fn open_question_count_needs_the_heading_at_the_line_start() {
        // spec verb-contract Scenario「縮排的標題不開始段落」。
        // An indented heading is the text of a list item or an indented code line: it starts nothing.
        let in_item = "## Decisions\n\n- 範本長這樣：\n\n  ```markdown\n  ## Open Questions\n\n  - 範例\n  ```\n\n## Open Questions\n\n- 甲？\n";
        assert_eq!(super::open_question_count(in_item), Some(1), "an indented heading in a list item, then the section");
        let only_indented = "## Context\n\n  ## Open Questions\n\n- 甲？\n";
        assert_eq!(super::open_question_count(only_indented), None, "an indented heading only");
        let code_line = "## Decisions\n\n    ## Open Questions\n\n## Open Questions\n\n- 甲？\n- 乙？\n";
        assert_eq!(super::open_question_count(code_line), Some(2), "an indented code line, then the section");
        assert_eq!(super::open_question_count("\t## Open Questions\n- 甲？\n"), None, "a tab before the heading");
    }

    #[test]
    fn open_question_count_closes_a_fence_with_its_own_marker() {
        // A fence that shows the other kind of fence: the lines of the other kind are text in the
        // block. The Example table has the tilde fence; this is the other way round.
        let backticks = "- 甲？\n```\n~~~\n- 不是問題\n- 也不是\n```\n- 乙？";
        assert_eq!(super::open_question_count(&design_with(backticks)), Some(2), "tilde lines in a backtick fence");
    }

    #[test]
    fn open_question_count_reads_an_indented_one_line_comment_as_a_comment() {
        let one_line = "  <!-- 一行的註解 -->\n- 甲？";
        assert_eq!(super::open_question_count(&design_with(one_line)), Some(1), "an indented one-line comment");
    }

    // --- open_question_count reads outside text: sharp edges (design-open-questions-count 2.3) ---

    #[test]
    fn open_question_count_with_a_fence_that_never_closes() {
        // The rest of the design is in the fence: nothing more counts and nothing ends the section.
        let body = "- 甲？\n```\n- 乙？\n## Notes\n- 丙？";
        assert_eq!(super::open_question_count(&design_with(body)), Some(1));
    }

    #[test]
    fn open_question_count_with_a_comment_that_never_closes() {
        let body = "- 甲？\n<!-- 沒有結尾\n- 乙？\n## Notes\n- 丙？";
        assert_eq!(super::open_question_count(&design_with(body)), Some(1));
    }

    #[test]
    fn open_question_count_with_a_heading_and_no_body() {
        assert_eq!(super::open_question_count("## Open Questions"), Some(0), "heading at the end, no newline");
        assert_eq!(super::open_question_count("## Context\n\nx\n\n## Open Questions\n"), Some(0));
        assert_eq!(super::open_question_count("## Open Questions\n## Notes\n- a\n"), Some(0), "the next heading right after");
    }

    #[test]
    fn open_question_count_with_long_or_cut_numbers() {
        for (case, body, want) in [
            ("nine digits count", "123456789. 甲？", 1),
            ("ten digits do not", "1234567890. 甲？", 0),
            ("no space after the dot", "1.甲？", 0),
            ("a number at the line end", "12.", 0),
            ("a bare number", "7", 0),
            ("a bare bullet", "-", 0),
            ("a bullet and a space only", "- ", 1),
            ("a tab after the bullet", "-\t甲？", 0),
        ] {
            assert_eq!(super::open_question_count(&design_with(body)), Some(want), "{case}");
        }
    }

    #[test]
    fn open_question_count_with_a_one_mib_design() {
        let item = "- 問題？\n";
        let n = (1 << 20) / item.len();
        let design = format!("## Open Questions\n\n{}", item.repeat(n));
        assert_eq!(super::open_question_count(&design), Some(n), "every line counts once");
        let one_line = format!("## Open Questions\n{}", "甲".repeat((1 << 20) / 3));
        assert_eq!(super::open_question_count(&one_line), Some(0), "one long line with no bullet");
    }

    #[test]
    fn open_question_count_with_multibyte_lines() {
        for (case, body, want) in [
            ("a full-width minus is no bullet", "－ 甲？", 0),
            ("full-width digits are no number", "１. 甲？", 0),
            ("a bullet glyph is no bullet", "• 甲？", 0),
            ("an emoji first", "😀 甲？", 0),
            ("a full-width space first is no top-level item", "\u{3000}- 甲？", 0),
            ("multibyte text after a bullet", "- 😀 甲？\n2) ｢乙｣？", 2),
        ] {
            assert_eq!(super::open_question_count(&design_with(body)), Some(want), "{case}");
        }
        assert_eq!(super::open_question_count("## 😀\n\n## Open Questions 😀\n- a\n"), None, "text after the heading is another heading");
    }

    // --- the summary of a canonical spec (spec-list-detail-fields D1, D2) ---

    fn trace(source: &str, updated: &str) -> String {
        format!("<!-- @trace\nsource: {source}\nupdated: {updated}\n-->\n")
    }

    fn last_change(text: &str) -> Option<(String, String)> {
        super::spec_detail(text).last_change.map(|c| (c.change, c.date))
    }

    fn pair(change: &str, date: &str) -> Option<(String, String)> {
        Some((change.to_string(), date.to_string()))
    }

    #[test]
    fn spec_detail_gives_the_purpose_the_requirement_count_and_the_last_change() {
        // spec verb-contract Scenario「每一項帶出目的、需求數與最後一個改到它的變更」。
        let text = format!(
            "# auth\n\n## Purpose\n\n登入與工作階段的行為契約。\n\n## Requirements\n\n### Requirement: 登入\n\nx\n\n{}\n---\n### Requirement: 單一登入\n\ny\n\n{}",
            trace("add-login", "2026-08-22"),
            trace("add-sso", "2026-11-20T10:00:00+08:00"),
        );
        let detail = super::spec_detail(&text);
        assert_eq!(detail.requirement_count, 2);
        assert_eq!(detail.purpose_excerpt.as_deref(), Some("登入與工作階段的行為契約。"));
        assert_eq!(detail.last_change.map(|c| (c.change, c.date)), pair("add-sso", "2026-11-20"));
    }

    #[test]
    fn requirement_names_are_the_titles_in_document_order() {
        let text = "## Requirements\n\n### Requirement: 登入\r\n\n#### Scenario: x\n\n  ### Requirement:單一登入  \n\n### Requirements\n";
        assert_eq!(super::requirement_names(text).collect::<Vec<_>>(), ["登入", "單一登入"]);
        assert_eq!(super::spec_detail(text).requirement_count, 2);
    }

    #[test]
    fn spec_detail_leaves_out_what_the_text_does_not_hold() {
        // spec verb-contract Example「各種規格內文對應的鍵」：一列一個案例。
        let placeholder = format!("{} a change. Update Purpose after archive.", crate::model::PURPOSE_TBD_PREFIX);
        let requirement = |n: usize| (0..n).map(|i| format!("### Requirement: r{i}\n\nx\n\n")).collect::<String>();
        for (case, text, count, purpose, change) in [
            (
                "a Purpose, three requirements, no @trace",
                format!("## Purpose\n\n搜尋的行為。\n\n## Requirements\n\n{}", requirement(3)),
                3,
                Some("搜尋的行為。".to_string()),
                None,
            ),
            (
                "no Purpose section, one requirement, one @trace",
                format!("## Requirements\n\n{}{}", requirement(1), trace("add-x", "2026-10-01")),
                1,
                None,
                pair("add-x", "2026-10-01"),
            ),
            ("a Purpose section of empty lines, no requirement", "## Purpose\n\n   \n\n## Requirements\n".to_string(), 0, None, None),
            (
                "the first Purpose line is the archive placeholder",
                format!("## Purpose\n\n{placeholder}\n\n## Requirements\n\n{}", requirement(1)),
                1,
                Some(placeholder.clone()),
                None,
            ),
        ] {
            let detail = super::spec_detail(&text);
            assert_eq!(detail.requirement_count, count, "{case}");
            assert_eq!(detail.purpose_excerpt, purpose, "{case}");
            assert_eq!(detail.last_change.map(|c| (c.change, c.date)), change, "{case}");
        }
    }

    #[test]
    fn spec_detail_takes_the_block_with_the_latest_calendar_day() {
        // spec verb-contract Example「取最新一段的規則」：一列一個案例。
        for (case, blocks, expected) in [
            (
                "a full time against a later plain date",
                trace("add-a", "2026-11-20T23:30:00+08:00") + &trace("add-b", "2026-11-21"),
                pair("add-b", "2026-11-21"),
            ),
            (
                "the same day: the longer string is later",
                trace("add-a", "2026-11-21") + &trace("add-b", "2026-11-21T09:00:00+08:00"),
                pair("add-b", "2026-11-21"),
            ),
            (
                "the same string: the first one stays",
                trace("add-a", "2026-11-21") + &trace("add-b", "2026-11-21"),
                pair("add-a", "2026-11-21"),
            ),
            (
                "a block with no updated line is not seen",
                trace("add-a", "2026-11-21") + "<!-- @trace\nsource: add-b\n-->\n",
                pair("add-a", "2026-11-21"),
            ),
            ("an updated value that is not a date", trace("add-a", "unknown"), None),
        ] {
            let text = format!("## Requirements\n\n### Requirement: r\n\n{blocks}");
            assert_eq!(last_change(&text), expected, "{case}");
        }
    }

    #[test]
    fn spec_detail_reads_crlf_text_as_it_reads_lf_text() {
        let lf = format!(
            "## Purpose\n\n登入。\n\n## Requirements\n\n### Requirement: r\n\nx\n\n{}",
            trace("add-a", "2026-11-21T09:00:00+08:00")
        );
        let detail = super::spec_detail(&lf.replace('\n', "\r\n"));
        assert_eq!(detail.requirement_count, 1);
        assert_eq!(detail.purpose_excerpt.as_deref(), Some("登入。"));
        assert_eq!(detail.last_change.map(|c| (c.change, c.date)), pair("add-a", "2026-11-21"));
    }

    #[test]
    fn spec_detail_does_not_count_a_trace_block_that_is_not_closed() {
        // The block ends on the line that holds `-->`; a cut file has no such line.
        assert_eq!(last_change("### Requirement: r\n\n<!-- @trace\nsource: add-a\nupdated: 2026-11-21\n"), None);
        // A closed block before it is still read.
        let text = trace("add-a", "2026-11-20") + "<!-- @trace\nsource: add-b\nupdated: 2026-11-21\n";
        assert_eq!(last_change(&text), pair("add-a", "2026-11-20"));
        // The real blocks hold a `code:` list; its lines are not fields.
        let with_code = "<!-- @trace\nsource: add-a\nupdated: 2026-07-05\ncode:\n  - src/updated: x\n  - Cargo.toml\n-->\n";
        assert_eq!(last_change(with_code), pair("add-a", "2026-07-05"));
    }

    #[test]
    fn spec_detail_refuses_an_updated_value_whose_first_ten_characters_are_not_a_date() {
        // The date is the first 10 bytes: a multi-byte character there must not be cut.
        for updated in ["２０２６-11-21", "2026-11-2１", "2026年11月21日", "2026-1-21", "2026/11/21", "20261121", "二〇二六", ""] {
            assert_eq!(last_change(&trace("add-a", updated)), None, "{updated:?}");
        }
        // The shape is all that is checked: a day that does not exist passes.
        assert_eq!(last_change(&trace("add-a", "2026-02-30")), pair("add-a", "2026-02-30"));
    }

    #[test]
    fn spec_detail_takes_the_first_field_line_with_a_value_in_a_block() {
        // Audit (spec-list-detail-fields 5.2): a field written two times in one block.
        let block = |lines: &str| format!("<!-- @trace\n{lines}-->\n");
        assert_eq!(
            last_change(&block("source: add-a\nsource: add-b\nupdated: 2026-11-21\nupdated: 2026-12-01\n")),
            pair("add-a", "2026-11-21"),
            "the first of each"
        );
        assert_eq!(
            last_change(&block("source:\nsource: add-b\nupdated:   \nupdated: 2026-11-21\n")),
            pair("add-b", "2026-11-21"),
            "a line with no value is no field"
        );
        assert_eq!(last_change(&block("source:\nupdated: 2026-11-21\n")), None, "no source at all");
        // A block that is not closed runs into the next one: its own fields stay.
        let run_on = "<!-- @trace\nsource: add-a\nupdated: 2026-11-20\n<!-- @trace\nsource: add-b\nupdated: 2026-11-21\n-->\n";
        assert_eq!(last_change(run_on), pair("add-a", "2026-11-20"));
    }

    #[test]
    fn a_field_on_the_line_that_closes_the_block_has_no_comment_end_in_its_value() {
        // Review round 1: `source: add-a -->` gave the change `add-a -->`.
        assert_eq!(
            last_change("<!-- @trace\nupdated: 2026-11-21\nsource: add-a -->\n"),
            pair("add-a", "2026-11-21")
        );
        // The same day: the full strings are compared, so the tail must not count.
        let text = "<!-- @trace\nsource: add-a\nupdated: 2026-11-21 -->\n".to_string() + &trace("add-b", "2026-11-21");
        assert_eq!(last_change(&text), pair("add-a", "2026-11-21"), "an equal value keeps the first block");
    }

    #[test]
    fn trace_blocks_gives_every_closed_block_with_its_first_fields() {
        // The block walk under `spec_detail`.
        let text = [
            "### Requirement: a",
            "<!-- @trace",
            "source: add-a",
            "updated: 2026-11-20",
            "code:",
            "  - src/a.rs",
            "-->",
            "<!-- @trace source: one-line updated: 2026-11-21 -->",
            "<!-- @trace",
            "source: add-b",
            "-->",
            "<!-- @trace",
            "updated: 2026-11-22",
            "-->",
            "<!-- @trace",
            "source: never-closed",
        ]
        .join("\n");
        let blocks: Vec<(Option<&str>, Option<&str>)> =
            super::trace_blocks(&text).map(|block| (block.source, block.updated)).collect();
        assert_eq!(
            blocks,
            [(Some("add-a"), Some("2026-11-20")), (Some("add-b"), None), (None, Some("2026-11-22"))],
            "a one-line block and a block that is not closed are not given"
        );
        assert_eq!(super::trace_blocks("").count(), 0);
    }

    #[test]
    fn spec_detail_does_not_cut_a_very_long_line_and_reads_a_very_large_text() {
        // Audit (spec-list-detail-fields 5.2): the excerpt is the whole line, by the spec.
        let line = "長".repeat(200_000);
        let text = format!("## Purpose\n\n{line}\n\n{}", "### Requirement: r\n\nx\n\n".repeat(50_000));
        let detail = super::spec_detail(&text);
        assert_eq!(detail.purpose_excerpt.as_deref(), Some(line.as_str()));
        assert_eq!(detail.requirement_count, 50_000);
    }

    #[test]
    fn spec_detail_of_any_text_gives_a_value() {
        for text in ["", "\n\n", "## Purpose", "<!-- @trace", "<!-- @trace -->", "-->", "### Requirement:", "\u{feff}## Purpose\n\nx"] {
            let _ = super::spec_detail(text);
        }
        assert_eq!(super::spec_detail("").requirement_count, 0);
        // A block that opens and closes on one line holds no field line.
        assert_eq!(last_change("<!-- @trace source: add-a updated: 2026-11-21 -->\n"), None);
    }

    #[test]
    fn a_dated_name_splits_into_its_date_and_its_name_and_other_names_have_no_date() {
        assert_eq!(split_dated_name("2026-07-20-demo"), ("2026-07-20", "demo"));
        assert_eq!(split_dated_name("demo"), ("", "demo"));
        // The digits are not checked; the three dashes and a name after them are.
        assert_eq!(split_dated_name("abcd-ef-gh-x"), ("abcd-ef-gh", "x"));
        assert_eq!(split_dated_name("2026-07-20-"), ("", "2026-07-20-"));
        assert_eq!(split_dated_name("2026-07-20"), ("", "2026-07-20"));
    }

    #[test]
    fn empty_worktree_facts_serialize_bit_identically_to_the_frozen_assembly() {
        // D5「加法、缺席即位元級不變」的釘子：沒有 facts 時新變體不得改動任何位元。
        let store = demo_store("demo");
        let changes = crate::model::list_changes(&store);
        assert_eq!(
            serde_json::to_string(&changes_json_with(&store, &changes, &BTreeMap::new())).unwrap(),
            serde_json::to_string(&changes_json(&store, &changes)).unwrap(),
        );
    }

    #[test]
    fn worktree_facts_add_a_camel_case_path_and_branch_object() {
        // Spec Example「計數與欄位形狀」的欄位面。
        let store = demo_store("add-dark-mode");
        let changes = crate::model::list_changes(&store);
        let facts = BTreeMap::from([(
            "add-dark-mode".to_string(),
            ListWorktreeJson {
                path: "/repos/speclink.worktrees/add-dark-mode".to_string(),
                branch: "speclink/add-dark-mode".to_string(),
            },
        )]);
        let json = serde_json::to_string(&changes_json_with(&store, &changes, &facts)).unwrap();
        assert!(
            json.contains(
                r#""worktree":{"path":"/repos/speclink.worktrees/add-dark-mode","branch":"speclink/add-dark-mode"}"#
            ),
            "got: {json}"
        );
    }

    #[test]
    fn an_unmapped_change_omits_the_worktree_key_entirely() {
        let store = demo_store("demo");
        let changes = crate::model::list_changes(&store);
        let facts = BTreeMap::from([(
            "other".to_string(),
            ListWorktreeJson { path: "/x".into(), branch: "speclink/other".into() },
        )]);
        let json = serde_json::to_string(&changes_json_with(&store, &changes, &facts)).unwrap();
        assert!(!json.contains("worktree"), "absent means not serialized: {json}");
    }

    #[test]
    fn list_json_payload_shape_is_unchanged_by_the_lifecycle_fields() {
        // Parity pin: the CLI `list --json` item must not gain started_*
        // fields (the desktop overlays them in its own layer), and a
        // pre-migration meta (no started_*) must serialize identically.
        let old_meta = TestStore::with_meta("demo", "schema: spec-driven\ncreated: 2026-07-01\n");
        old_meta.put_artifact("demo", "proposal.md", "## Why\n\nDemo.\n");
        old_meta.put_artifact("demo", "tasks.md", "## 1. Group\n\n- [ ] 1.1 First task\n- [x] 1.2 Second task\n");

        let stamped = TestStore::with_meta(
            "demo",
            "schema: spec-driven\ncreated: 2026-07-01\nstarted_at: 2026-07-06\nstarted_by: W <w@example.com>\nstarted_with: claude\n",
        );
        stamped.put_artifact("demo", "proposal.md", "## Why\n\nDemo.\n");
        stamped.put_artifact("demo", "tasks.md", "## 1. Group\n\n- [ ] 1.1 First task\n- [x] 1.2 Second task\n");

        let expected = r#"{"completedTasks":1,"name":"demo","status":"in-progress","summary":"Demo.","totalTasks":2,"created":"2026-07-01"}"#;
        for store in [old_meta, stamped] {
            let changes = crate::model::list_changes(&store);
            let items = changes_json(&store, &changes);
            assert_eq!(items.len(), 1);
            assert_eq!(serde_json::to_string(&items[0]).unwrap(), expected);
        }
    }

    #[test]
    fn list_json_payload_is_unchanged_by_board_rank() {
        // spec「board_rank 不進 CLI 輸出且既有輸出逐位元不變」：含 board_rank 的
        // meta 序列化結果與移除該欄位後逐位元一致，且不出現 rank 相關欄位。
        let ranked = TestStore::with_meta(
            "demo",
            "schema: spec-driven\ncreated: 2026-07-01\nboard_rank: n\n",
        );
        ranked.put_artifact("demo", "proposal.md", "## Why\n\nDemo.\n");
        ranked.put_artifact("demo", "tasks.md", "## 1. Group\n\n- [ ] 1.1 First task\n- [x] 1.2 Second task\n");

        let bare = TestStore::with_meta("demo", "schema: spec-driven\ncreated: 2026-07-01\n");
        bare.put_artifact("demo", "proposal.md", "## Why\n\nDemo.\n");
        bare.put_artifact("demo", "tasks.md", "## 1. Group\n\n- [ ] 1.1 First task\n- [x] 1.2 Second task\n");

        let json_of = |store: &TestStore| {
            let changes = crate::model::list_changes(store);
            serde_json::to_string(&changes_json(store, &changes)).unwrap()
        };
        let ranked_json = json_of(&ranked);
        assert_eq!(ranked_json, json_of(&bare), "board_rank must not affect list --json");
        assert!(!ranked_json.contains("board_rank") && !ranked_json.contains("boardRank"));
    }

    #[test]
    fn list_json_payload_is_unchanged_by_depends_on() {
        // spec change-lifecycle「depends_on 不影響既有輸出」：含 depends_on 的
        // meta 序列化結果與移除該行後逐位元一致，且不出現依賴相關欄位。
        let dependent = TestStore::with_meta(
            "demo",
            "schema: spec-driven\ncreated: 2026-07-01\ndepends_on: other\n",
        );
        dependent.put_artifact("demo", "proposal.md", "## Why\n\nDemo.\n");
        dependent.put_artifact("demo", "tasks.md", "## 1. Group\n\n- [ ] 1.1 First task\n- [x] 1.2 Second task\n");

        let bare = TestStore::with_meta("demo", "schema: spec-driven\ncreated: 2026-07-01\n");
        bare.put_artifact("demo", "proposal.md", "## Why\n\nDemo.\n");
        bare.put_artifact("demo", "tasks.md", "## 1. Group\n\n- [ ] 1.1 First task\n- [x] 1.2 Second task\n");

        let json_of = |store: &TestStore| {
            let changes = crate::model::list_changes(store);
            serde_json::to_string(&changes_json(store, &changes)).unwrap()
        };
        let dependent_json = json_of(&dependent);
        assert_eq!(dependent_json, json_of(&bare), "depends_on must not affect list --json");
        assert!(
            !dependent_json.contains("depends_on") && !dependent_json.contains("dependsOn"),
            "no dependency field may leak into the CLI item: {dependent_json}"
        );
    }

    #[test]
    fn list_json_payload_is_unchanged_by_reviewed_fields() {
        // spec review-station「CLI 清單輸出的相容性釘住」：帶全套 reviewed 欄位的
        // change 與不帶者序列化同形（審查狀態僅進 desktop 協定，不進 CLI 輸出）。
        let reviewed = TestStore::with_meta(
            "demo",
            "schema: spec-driven\ncreated: 2026-07-01\nreviewed_at: 2026-08-01\nreviewed_by: Rev <r@example.com>\nreviewed_with: claude\nreviewed_tasks_total: 2\nreviewed_scope:\n  - path: crates/a/src/lib.rs\n    hash: 0f9c\n",
        );
        reviewed.put_artifact("demo", "proposal.md", "## Why\n\nDemo.\n");
        reviewed.put_artifact("demo", "tasks.md", "## 1. Group\n\n- [ ] 1.1 First task\n- [x] 1.2 Second task\n");

        let bare = TestStore::with_meta("demo", "schema: spec-driven\ncreated: 2026-07-01\n");
        bare.put_artifact("demo", "proposal.md", "## Why\n\nDemo.\n");
        bare.put_artifact("demo", "tasks.md", "## 1. Group\n\n- [ ] 1.1 First task\n- [x] 1.2 Second task\n");

        let json_of = |store: &TestStore| {
            let changes = crate::model::list_changes(store);
            serde_json::to_string(&changes_json(store, &changes)).unwrap()
        };
        let reviewed_json = json_of(&reviewed);
        assert_eq!(reviewed_json, json_of(&bare), "reviewed_* must not affect list --json");
        assert!(
            !reviewed_json.contains("reviewed") && !reviewed_json.contains("reviewStatus"),
            "no review field may leak into the CLI item: {reviewed_json}"
        );
    }

    #[test]
    fn list_json_payload_is_unchanged_by_verified_fields() {
        // spec verify-station「CLI 清單輸出的驗證欄位釘住」：帶全套 verified 欄位
        // （單獨，以及與 reviewed 欄位並存）的 change 與不帶者序列化同形——驗證
        // 狀態同樣只進 desktop 協定，不進 CLI 輸出。
        const VERIFIED: &str = "verified_at: 2026-08-02\nverified_by: Ver <v@example.com>\nverified_with: claude\nverified_tasks_total: 2\nverified_scope:\n  - path: crates/a/src/lib.rs\n    hash: 0f9c\n";
        const REVIEWED: &str = "reviewed_at: 2026-08-01\nreviewed_by: Rev <r@example.com>\nreviewed_with: claude\nreviewed_tasks_total: 2\nreviewed_scope:\n  - path: crates/a/src/lib.rs\n    hash: 0f9c\n";
        let stamped = |extra: &str| {
            let store = TestStore::with_meta(
                "demo",
                &format!("schema: spec-driven\ncreated: 2026-07-01\n{extra}"),
            );
            store.put_artifact("demo", "proposal.md", "## Why\n\nDemo.\n");
            store.put_artifact(
                "demo",
                "tasks.md",
                "## 1. Group\n\n- [ ] 1.1 First task\n- [x] 1.2 Second task\n",
            );
            store
        };
        let json_of = |store: &TestStore| {
            let changes = crate::model::list_changes(store);
            serde_json::to_string(&changes_json(store, &changes)).unwrap()
        };
        let bare_json = json_of(&stamped(""));
        for extra in [VERIFIED, &format!("{REVIEWED}{VERIFIED}")] {
            let json = json_of(&stamped(extra));
            assert_eq!(json, bare_json, "verified_* must not affect list --json");
            assert!(
                !json.contains("verified") && !json.contains("verifyStatus"),
                "no verify field may leak into the CLI item: {json}"
            );
        }
    }

    // --- the two time fields (remote-read-verbs D5) ---

    /// 2026-11-12T03:00:00Z in whole seconds since the Unix epoch.
    const NOV_12_0300: u64 = 1_794_452_400;

    fn item_json(store: &TestStore) -> serde_json::Value {
        let changes = crate::model::list_changes(store);
        let items = changes_json(store, &changes);
        assert_eq!(items.len(), 1);
        serde_json::to_value(&items[0]).unwrap()
    }

    #[test]
    fn an_item_carries_the_creation_date_of_its_metadata() {
        let store = TestStore::with_meta("demo", "schema: spec-driven\ncreated: 2026-11-01\n");
        assert_eq!(item_json(&store)["created"], "2026-11-01");
        // A creation time stamp reads as its date.
        let stamped = TestStore::with_meta("demo", "schema: spec-driven\ncreated: 2026-11-01T08:30:00+08:00\n");
        assert_eq!(item_json(&stamped)["created"], "2026-11-01");
    }

    #[test]
    fn a_creation_value_that_is_no_date_goes_out_as_the_metadata_has_it() {
        // A hand-edited value is not corrected and not dropped: `show` prints
        // it the same way, and a reader that cannot parse it skips it.
        let store = TestStore::with_meta("demo", "schema: spec-driven\ncreated: someday\n");
        assert_eq!(item_json(&store)["created"], "someday");
    }

    #[test]
    fn an_item_carries_the_last_modified_time_as_rfc3339_utc() {
        let store = TestStore::with_meta("demo", "schema: spec-driven\ncreated: 2026-11-01\n");
        store.updated_at.borrow_mut().insert("demo".to_string(), NOV_12_0300);
        let item = item_json(&store);
        assert_eq!(item["modifiedAt"], "2026-11-12T03:00:00Z");
        assert!(item.get("modified_at").is_none(), "the key is camelCase: {item}");
    }

    #[test]
    fn a_store_that_reports_zero_gives_no_modified_at() {
        let store = TestStore::with_meta("demo", "schema: spec-driven\ncreated: 2026-11-01\n");
        let item = item_json(&store);
        assert!(item.get("modifiedAt").is_none(), "absent, never 0 or an empty string: {item}");
        assert_eq!(item["created"], "2026-11-01", "created does not depend on the store's clock");
    }

    #[test]
    fn a_change_with_no_usable_metadata_gives_no_created() {
        // Corrupt metadata, and metadata with no creation date.
        for meta in ["schema: [unclosed\n", "schema: spec-driven\n"] {
            let store = TestStore::with_meta("demo", meta);
            let item = item_json(&store);
            assert!(item.get("created").is_none(), "{meta:?}: {item}");
        }
    }

    #[test]
    fn the_time_fields_come_after_the_frozen_fields_and_before_worktree() {
        let store = demo_store("demo");
        store.updated_at.borrow_mut().insert("demo".to_string(), NOV_12_0300);
        let changes = crate::model::list_changes(&store);
        let facts = BTreeMap::from([(
            "demo".to_string(),
            ListWorktreeJson { path: "/x".into(), branch: "speclink/demo".into() },
        )]);
        assert_eq!(
            serde_json::to_string(&changes_json_with(&store, &changes, &facts)).unwrap(),
            r#"[{"completedTasks":1,"name":"demo","status":"in-progress","summary":"Demo.","totalTasks":2,"created":"2026-07-01","modifiedAt":"2026-11-12T03:00:00Z","worktree":{"path":"/x","branch":"speclink/demo"}}]"#
        );
    }

    #[test]
    fn a_time_no_rfc3339_text_can_state_gives_no_modified_at_and_no_panic() {
        // Year 9999 ends at 253402300799; a store can report anything in u64.
        for secs in [253_402_300_800_u64, i64::MAX as u64, i64::MAX as u64 + 1, u64::MAX] {
            let store = TestStore::with_meta("demo", "schema: spec-driven\ncreated: 2026-11-01\n");
            store.updated_at.borrow_mut().insert("demo".to_string(), secs);
            let item = item_json(&store);
            assert!(item.get("modifiedAt").is_none(), "{secs}: {item}");
        }
        let store = TestStore::with_meta("demo", "schema: spec-driven\ncreated: 2026-11-01\n");
        store.updated_at.borrow_mut().insert("demo".to_string(), 253_402_300_799);
        assert_eq!(item_json(&store)["modifiedAt"], "9999-12-31T23:59:59Z");
        store.updated_at.borrow_mut().insert("demo".to_string(), 1);
        assert_eq!(item_json(&store)["modifiedAt"], "1970-01-01T00:00:01Z");
    }

    // --- the detail keys (verb-output-for-embedded D1) ---

    const DETAIL_KEYS: [&str; 7] = ["review", "verify", "claimed", "branch", "landed", "createdBy", "fromDiscussions"];
    const REVIEW_STAMP: &str = "reviewed_at: 2026-08-01\nreviewed_by: Rev <r@example.com>\nreviewed_with: claude\nreviewed_tasks_total: 2\nreviewed_scope:\n  - path: crates/a/src/lib.rs\n    hash: 0f9c\n";
    const LANDED_COMMIT: &str = "0123456789abcdef0123456789abcdef01234567";

    /// `demo_store` with `extra` appended to the metadata.
    fn recorded_store(extra: &str) -> TestStore {
        let store = TestStore::with_meta("demo", &format!("schema: spec-driven\ncreated: 2026-07-01\n{extra}"));
        store.put_artifact("demo", "proposal.md", "## Why\n\nDemo.\n");
        store.put_artifact("demo", "tasks.md", "## 1. Group\n\n- [ ] 1.1 First task\n- [x] 1.2 Second task\n");
        store
    }

    fn detail_item(store: &TestStore, detail: bool) -> serde_json::Value {
        let changes = crate::model::list_changes(store);
        let items = changes_json_detail(store, &changes, &BTreeMap::new(), detail);
        assert_eq!(items.len(), 1);
        serde_json::to_value(&items[0]).unwrap()
    }

    fn detail_keys_of(item: &serde_json::Value) -> Vec<&'static str> {
        DETAIL_KEYS.into_iter().filter(|key| item.get(key).is_some()).collect()
    }

    #[test]
    fn detail_adds_the_records_a_change_has() {
        // spec verb-contract「清單的詳細輸出」Scenario「有記錄的變更帶出四類狀態」。
        let store = recorded_store(&format!(
            "{REVIEW_STAMP}claimed_by: Alice\nclaimed_by_id: u_1\nclaimed_at: 2026-11-18T10:00:00+00:00\nbranch: speclink/demo\nlanded_commit: {LANDED_COMMIT}\nlanded_at: 2026-11-18T11:00:00+00:00\nlanded_by: Bob\n"
        ));
        store.put_artifact("demo", crate::station::VERIFY_DOC, "## Round 1\n");
        let item = detail_item(&store, true);
        assert_eq!(
            item["review"],
            serde_json::json!({
                "state": "stamped",
                "stampedAt": "2026-08-01",
                "stampedBy": "Rev <r@example.com>",
                "stampedWith": "claude",
                "rounds": 0,
                "tasksTotal": 2,
            }),
            "the shape of `show --json`, without the scope"
        );
        assert_eq!(item["verify"], serde_json::json!({ "state": "inProgress" }));
        assert_eq!(
            item["claimed"],
            serde_json::json!({ "by": "Alice", "byId": "u_1", "at": "2026-11-18T10:00:00+00:00" })
        );
        assert_eq!(item["branch"], "speclink/demo");
        assert_eq!(item["landed"], serde_json::json!({ "commit": LANDED_COMMIT }), "the commit only");

        // The fields that were there before are the ones of a list without detail.
        let mut without = item.clone();
        for key in DETAIL_KEYS.into_iter().chain(LIST_FIELD_KEYS) {
            without.as_object_mut().unwrap().remove(key);
        }
        assert_eq!(without, detail_item(&store, false));
        assert_eq!(detail_keys_of(&detail_item(&store, false)), Vec::<&str>::new());
    }

    #[test]
    fn detail_gives_each_record_its_own_key() {
        // spec Example「各種記錄對應的鍵」，一列一個案例。
        let landed = format!("branch: speclink/demo\nlanded_commit: {LANDED_COMMIT}\nlanded_at: 2026-11-18T11:00:00+00:00\n");
        let unlanded_branchless = format!("landed_commit: {LANDED_COMMIT}\n");
        let two_rounds = "# Review — demo\n\n## Round 1\n\n**Scope**: src/a.rs\n\n## Round 2\n\n**Scope**: src/a.rs\n";
        let cases: [(&str, &str, bool, &[&str]); 9] = [
            ("no record", "", false, &[]),
            ("a review stamp only", REVIEW_STAMP, false, &["review"]),
            ("an open review ticket of two rounds, no stamp", "", true, &["review"]),
            ("a recorded creator", "created_by: Ann <ann@example.com>\n", false, &["createdBy"]),
            ("promoted from discussion two", "from_discussion: two\n", false, &["fromDiscussions"]),
            ("claimed, no identifier", "claimed_by: Alice\nclaimed_at: 2026-11-18T10:00:00+00:00\n", false, &["claimed"]),
            ("a branch, not landed", "branch: speclink/demo\n", false, &["branch"]),
            ("landed", &landed, false, &["branch", "landed"]),
            ("landed, no branch recorded", &unlanded_branchless, false, &["landed"]),
        ];
        for (case, extra, review_ticket, keys) in cases {
            let store = recorded_store(extra);
            if review_ticket {
                store.put_artifact("demo", crate::station::REVIEW_DOC, two_rounds);
            }
            let item = detail_item(&store, true);
            assert_eq!(detail_keys_of(&item), keys, "{case}: {item}");
        }
        // The values of the rows that say more than "the key is there".
        let ticket = recorded_store("");
        ticket.put_artifact("demo", crate::station::REVIEW_DOC, two_rounds);
        assert_eq!(detail_item(&ticket, true)["review"], serde_json::json!({ "state": "inProgress", "rounds": 2 }));
        // A ticket whose rounds cannot be counted is still an open one.
        ticket.put_artifact("demo", crate::station::REVIEW_DOC, "## Round 1\n");
        assert_eq!(detail_item(&ticket, true)["review"], serde_json::json!({ "state": "inProgress" }));
        let unkeyed = recorded_store("claimed_by: Alice\nclaimed_at: 2026-11-18T10:00:00+00:00\n");
        assert_eq!(
            detail_item(&unkeyed, true)["claimed"],
            serde_json::json!({ "by": "Alice", "at": "2026-11-18T10:00:00+00:00" })
        );
    }

    #[test]
    fn detail_adds_the_creator_and_the_source_discussions() {
        // spec verb-contract「清單的詳細輸出」Scenario「帶出建立的人與來源討論」。
        let store = recorded_store("created_by: Ann <ann@example.com>\nfrom_discussion: two, three\n");
        let item = detail_item(&store, true);
        assert_eq!(item["createdBy"], "Ann <ann@example.com>");
        assert_eq!(item["fromDiscussions"], serde_json::json!(["two", "three"]), "the order of the metadata");
        let plain = detail_item(&store, false);
        assert!(plain.get("createdBy").is_none() && plain.get("fromDiscussions").is_none(), "{plain}");
        // A change with neither record has neither key.
        let solo = detail_item(&recorded_store(""), true);
        assert!(solo.get("createdBy").is_none() && solo.get("fromDiscussions").is_none(), "{solo}");
        // The two keys come after the other detail keys and before worktree.
        let store = recorded_store("branch: speclink/demo\ncreated_by: Ann\nfrom_discussion: two\n");
        let changes = crate::model::list_changes(&store);
        let facts = BTreeMap::from([(
            "demo".to_string(),
            ListWorktreeJson { path: "/x".into(), branch: "speclink/demo".into() },
        )]);
        assert_eq!(
            serde_json::to_string(&changes_json_detail(&store, &changes, &facts, true)).unwrap(),
            r#"[{"completedTasks":1,"name":"demo","status":"in-progress","summary":"Demo.","totalTasks":2,"created":"2026-07-01","branch":"speclink/demo","createdBy":"Ann","fromDiscussions":["two"],"whyExcerpt":"Demo.","stage":"in-progress","worktree":{"path":"/x","branch":"speclink/demo"}}]"#
        );
    }

    #[test]
    fn a_change_with_corrupt_metadata_has_no_creator_or_source_discussion() {
        let store = TestStore::with_meta("demo", "created_by: Ann\nfrom_discussion: two\nschema: [unclosed\n");
        let item = detail_item(&store, true);
        assert!(item.get("metaError").is_some(), "{item}");
        assert!(item.get("createdBy").is_none() && item.get("fromDiscussions").is_none(), "{item}");
    }

    #[test]
    fn a_change_with_no_record_serializes_the_same_with_and_without_detail() {
        // Past the keys every readable change has with detail (its stage, and
        // here its Why line), a change with no record adds nothing.
        let store = recorded_store("");
        let changes = crate::model::list_changes(&store);
        let text = |detail| serde_json::to_string(&changes_json_detail(&store, &changes, &BTreeMap::new(), detail)).unwrap();
        let mut detailed = detail_item(&store, true);
        assert_eq!(list_field_keys_of(&detailed), ["whyExcerpt", "stage"]);
        for key in LIST_FIELD_KEYS {
            detailed.as_object_mut().unwrap().remove(key);
        }
        assert_eq!(detailed, detail_item(&store, false));
        assert_eq!(text(false), serde_json::to_string(&changes_json(&store, &changes)).unwrap());
    }

    #[test]
    fn a_change_with_corrupt_metadata_carries_no_detail_key() {
        // 損壞的 metadata 讀成預設值：不能從它報出「沒有記錄」以外的任何狀態，
        // 工單在也一樣。
        let store = TestStore::with_meta("demo", "schema: [unclosed\n");
        store.put_artifact("demo", crate::station::REVIEW_DOC, "## Round 1\n");
        store.put_artifact("demo", crate::station::VERIFY_DOC, "## Round 1\n");
        let item = detail_item(&store, true);
        assert!(item.get("metaError").is_some(), "{item}");
        assert_eq!(detail_keys_of(&item), Vec::<&str>::new(), "{item}");
        assert_eq!(item, detail_item(&store, false));
    }

    #[test]
    fn the_detail_keys_come_after_the_fields_and_before_worktree() {
        let store = recorded_store(&format!("branch: speclink/demo\nlanded_commit: {LANDED_COMMIT}\n"));
        let changes = crate::model::list_changes(&store);
        let facts = BTreeMap::from([(
            "demo".to_string(),
            ListWorktreeJson { path: "/x".into(), branch: "speclink/demo".into() },
        )]);
        assert_eq!(
            serde_json::to_string(&changes_json_detail(&store, &changes, &facts, true)).unwrap(),
            format!(
                r#"[{{"completedTasks":1,"name":"demo","status":"in-progress","summary":"Demo.","totalTasks":2,"created":"2026-07-01","branch":"speclink/demo","landed":{{"commit":"{LANDED_COMMIT}"}},"whyExcerpt":"Demo.","stage":"in-progress","worktree":{{"path":"/x","branch":"speclink/demo"}}}}]"#
            )
        );
    }

    // --- the open questions of the design (design-open-questions-count) ---

    const TWO_QUESTIONS: &str = "## Context\n\nx\n\n## Open Questions\n\n- 匯出要不要分頁？\n- 權限跟誰走？\n";

    #[test]
    fn detail_adds_the_open_questions_of_the_design_as_an_integer() {
        // spec verb-contract Scenario「清單的詳細輸出與 show 回報相同的問題數」。
        let store = recorded_store("");
        store.put_artifact("demo", "design.md", TWO_QUESTIONS);
        let item = detail_item(&store, true);
        assert_eq!(item["openQuestions"], 2, "{item}");
        assert!(item["openQuestions"].is_u64(), "{item}");
        assert!(item.get("open_questions").is_none(), "camelCase only: {item}");
        // A section with one sentence is 0, not absent.
        store.put_artifact("demo", "design.md", "## Context\n\nx\n\n## Open Questions\n\n無。\n");
        assert_eq!(detail_item(&store, true)["openQuestions"], 0);
    }

    #[test]
    fn a_list_without_detail_has_no_open_questions_and_keeps_its_bytes() {
        // spec verb-contract Scenario「不帶 detail 的清單與人眼輸出不變」：和加入之前逐位元相同。
        let store = recorded_store("");
        store.put_artifact("demo", "design.md", TWO_QUESTIONS);
        let changes = crate::model::list_changes(&store);
        assert_eq!(
            serde_json::to_string(&changes_json_detail(&store, &changes, &BTreeMap::new(), false)).unwrap(),
            r#"[{"completedTasks":1,"name":"demo","status":"in-progress","summary":"Demo.","totalTasks":2,"created":"2026-07-01"}]"#
        );
        assert!(store.prefetches.borrow().is_empty(), "no batch read without detail");
    }

    #[test]
    fn open_questions_are_left_out_without_a_section_or_readable_metadata() {
        // spec verb-contract Scenario「沒有設計文件或沒有這個段落時鍵不出現」與「metadata 無法解析時鍵不出現」。
        let no_design = recorded_store("");
        assert!(detail_item(&no_design, true).get("openQuestions").is_none());
        let plain = recorded_store("");
        plain.put_artifact("demo", "design.md", "## Context\n\nx\n\n## Decisions\n\n- a\n");
        assert!(detail_item(&plain, true).get("openQuestions").is_none());
        let broken = TestStore::with_meta("demo", "schema: [unclosed\n");
        broken.put_artifact("demo", "design.md", TWO_QUESTIONS);
        let item = detail_item(&broken, true);
        assert!(item.get("metaError").is_some(), "{item}");
        assert!(item.get("openQuestions").is_none(), "{item}");
    }

    #[test]
    fn the_design_rides_in_the_one_batch_read_of_the_detail() {
        // design「清單的詳細輸出在 detail 時才讀設計文件」：設計文件和兩張工單同一次預讀。
        use crate::store::DocRef;
        let store = recorded_store("");
        store.put_artifact("demo", "design.md", TWO_QUESTIONS);
        detail_item(&store, true);
        let hint = |artifact| format!("{:?}", DocRef::Artifact { change: "demo", artifact });
        let prefetches = store.prefetches.borrow();
        assert_eq!(prefetches.len(), 1, "one batch: {prefetches:?}");
        assert!(prefetches[0].contains(&hint("design.md")), "{prefetches:?}");
        assert!(prefetches[0].contains(&hint(crate::station::REVIEW_DOC)), "{prefetches:?}");
    }

    // --- the stage, the Why line and the times (change-and-discussion-list-fields D2) ---

    const LIST_FIELD_KEYS: [&str; 5] = ["whyExcerpt", "stage", "startedAt", "createdById", "readyAt"];
    const WHY_LINE: &str = "這個變更讓 Desktop Client Credentials 登入可以在沒有瀏覽器的機器上完成。";

    fn list_field_keys_of(item: &serde_json::Value) -> Vec<&'static str> {
        LIST_FIELD_KEYS.into_iter().filter(|key| item.get(key).is_some()).collect()
    }

    fn ready_store() -> TestStore {
        let store = TestStore::with_meta(
            "demo",
            "schema: spec-driven\ncreated: 2026-11-24\ncreated_by: Ann <ann@example.com>\ncreated_by_id: u_1\nstarted_at: 2026-11-24T17:03:18+08:00\nready_at: 2026-11-25T09:00:00+08:00\n",
        );
        store.put_artifact("demo", "proposal.md", &format!("## Why\n\n{WHY_LINE}\n\n## What Changes\n\n- x\n"));
        store.put_artifact("demo", "tasks.md", "- [x] 1.1 a\n- [x] 1.2 b\n- [x] 1.3 c\n");
        store
    }

    #[test]
    fn detail_adds_the_stage_the_why_line_and_the_times() {
        // spec verb-contract「清單的詳細輸出與 show 帶說明、階段與時間」Scenario
        // 「清單的詳細輸出帶出新的鍵」，與「建立者識別的輸出」。
        let item = detail_item(&ready_store(), true);
        assert_eq!(item["stage"], "ready");
        assert_eq!(item["whyExcerpt"], WHY_LINE, "the whole line, not cut");
        assert_eq!(item["startedAt"], "2026-11-24");
        assert_eq!(item["readyAt"], "2026-11-25");
        assert_eq!(item["createdById"], "u_1");
        assert_eq!(item["summary"], "這個變更讓 Desktop Client Credentia…", "the summary keeps its limit");
        assert_eq!(item["status"], "done");
        for key in LIST_FIELD_KEYS {
            assert!(item[key].is_string(), "{key} is a string: {item}");
        }
        // Without detail the list has none of them.
        assert_eq!(list_field_keys_of(&detail_item(&ready_store(), false)), Vec::<&str>::new());
    }

    #[test]
    fn the_stage_and_the_status_follow_the_task_counts_and_the_started_stamp() {
        // spec Example「階段與任務數、開工標記的對應」，一列一個案例。
        for (tasks, started, stage, status) in [
            ("- [ ] a\n- [ ] b\n- [ ] c\n", false, "proposed", "in-progress"),
            ("- [ ] a\n- [ ] b\n- [ ] c\n", true, "in-progress", "in-progress"),
            ("- [x] a\n- [ ] b\n- [ ] c\n", false, "in-progress", "in-progress"),
            ("- [x] a\n- [x] b\n- [x] c\n", false, "ready", "done"),
            ("", false, "proposed", "in-progress"),
        ] {
            let stamp = if started { "started_at: 2026-11-24\n" } else { "" };
            let store = recorded_store(stamp);
            store.put_artifact("demo", "tasks.md", tasks);
            let item = detail_item(&store, true);
            assert_eq!((item["stage"].as_str(), item["status"].as_str()), (Some(stage), Some(status)), "{tasks:?} {started}");
        }
    }

    #[test]
    fn a_key_with_no_value_is_left_out() {
        // No Why section, no stamp, no identifier, no ready time: only the stage.
        let store = TestStore::with_meta("demo", "schema: spec-driven\ncreated: 2026-11-24\n");
        store.put_artifact("demo", "proposal.md", "## What Changes\n\n- x\n");
        store.put_artifact("demo", "tasks.md", "- [ ] 1.1 a\n");
        let item = detail_item(&store, true);
        assert_eq!(list_field_keys_of(&item), ["stage"], "{item}");
    }

    #[test]
    fn the_ready_date_is_left_out_once_a_task_is_unchecked() {
        // spec Scenario「取消勾選後就緒日不出現」：metadata 的記錄還在。
        let store = ready_store();
        store.put_artifact("demo", "tasks.md", "- [x] 1.1 a\n- [x] 1.2 b\n- [ ] 1.3 c\n");
        let item = detail_item(&store, true);
        assert!(item.get("readyAt").is_none(), "{item}");
        assert_eq!(item["stage"], "in-progress");
    }

    #[test]
    fn a_change_with_corrupt_metadata_has_none_of_the_list_field_keys() {
        let store = TestStore::with_meta("demo", "created_by_id: u_1\nready_at: 2026-11-25\nschema: [unclosed\n");
        store.put_artifact("demo", "proposal.md", "## Why\n\nDemo.\n");
        store.put_artifact("demo", "tasks.md", "- [x] 1.1 a\n");
        let item = detail_item(&store, true);
        assert!(item.get("metaError").is_some(), "{item}");
        assert_eq!(list_field_keys_of(&item), Vec::<&str>::new(), "{item}");
    }

    #[test]
    fn changes_that_depend_on_each_other_still_have_a_stage() {
        // spec Scenario「依賴成環時清單照樣有階段」：清單不經 plan。
        let store = TestStore::with_meta("a", "schema: spec-driven\ndepends_on: b\n");
        store.metas.borrow_mut().insert("b".to_string(), "schema: spec-driven\ndepends_on: a\n".to_string());
        let changes = crate::model::list_changes(&store);
        let items = serde_json::to_value(changes_json_detail(&store, &changes, &BTreeMap::new(), true)).unwrap();
        for item in items.as_array().unwrap() {
            assert_eq!(item["stage"], "proposed", "{item}");
        }
    }

    #[test]
    fn the_why_line_and_the_summary_come_from_one_read_of_the_proposal() {
        let store = ready_store();
        let changes = crate::model::list_changes(&store);
        store.artifact_reads.borrow_mut().clear();
        changes_json_detail(&store, &changes, &BTreeMap::new(), true);
        let reads = store.artifact_reads.borrow().iter().filter(|(_, artifact)| artifact == "proposal.md").count();
        assert_eq!(reads, 1);
    }

    #[test]
    fn an_archived_item_carries_the_creator_identifier() {
        let store = TestStore::default();
        store.archived_metas.borrow_mut().insert("2026-11-20-old".to_string(), "schema: spec-driven\ncreated_by_id: u_1\n".to_string());
        store.archived_metas.borrow_mut().insert("2026-11-21-plain".to_string(), "schema: spec-driven\n".to_string());
        let items = serde_json::to_value(super::archived_json(&store)).unwrap();
        assert_eq!(items[1]["createdById"], "u_1", "{items}");
        assert!(items[0].get("createdById").is_none(), "{items}");
    }

    // --- the why line of an archived change (archived-list-why-excerpt) ---

    const DATED_NAME: &str = "2026-11-22-add-two";

    /// A store with one archived change, with the given proposal or with none.
    fn archived_with_proposal(proposal: Option<&str>) -> TestStore {
        let store = TestStore::default();
        store.archived_metas.borrow_mut().insert(DATED_NAME.to_string(), "schema: spec-driven\n".to_string());
        if let Some(text) = proposal {
            store.put_archived_artifact(DATED_NAME, "proposal.md", text);
        }
        store
    }

    #[test]
    fn an_archived_item_carries_the_why_line_of_its_proposal() {
        // spec verb-contract「已封存變更清單的說明那一行」Example「提案內文與輸出」，一列一個案例。
        let long = "長".repeat(200);
        let long_proposal = format!("## Why\n\n{long}\n\n## What Changes\n");
        let cases: [(&str, Option<&str>, Option<&str>); 8] = [
            ("plain text", Some("## Why\n\n登入需要第二道規則。\n\n## What Changes\n"), Some("登入需要第二道規則。")),
            ("a sub-heading first", Some("## Why\n\n### 背景\n\n舊的清單太慢。\n"), Some("舊的清單太慢。")),
            ("an HTML comment first", Some("## Why\n\n<!--\n說明這個變更的動機。\n-->\n\n匯出會漏檔。\n"), Some("匯出會漏檔。")),
            ("200 characters", Some(&long_proposal), Some(&long)),
            ("white space around the line", Some("## Why\n\n  修正排序。  \n"), Some("修正排序。")),
            ("no Why section", Some("## What Changes\n\n- 一件事。\n"), None),
            ("an empty first Why and a later one", Some("## Why\n\n## What Changes\n\n- 一件事。\n\n## Why\n\n後面的理由。\n"), None),
            ("no proposal", None, None),
        ];
        for (case, proposal, expected) in cases {
            let items = serde_json::to_value(super::archived_json(&archived_with_proposal(proposal))).unwrap();
            match expected {
                Some(line) => assert_eq!(items[0]["whyExcerpt"], serde_json::json!(line), "{case}"),
                None => assert!(items[0].get("whyExcerpt").is_none(), "{case}: {items}"),
            }
        }
        assert_eq!(long.chars().count(), 200);
    }

    #[test]
    fn the_why_line_of_an_archived_item_is_its_last_key() {
        // design「說明那一行由 archived_item 呼叫既有的 why_excerpt 算出」：放在結構的最後。
        let store = archived_with_proposal(Some("## Why\n\n登入需要第二道規則。\n"));
        store
            .archived_metas
            .borrow_mut()
            .insert(DATED_NAME.to_string(), "schema: spec-driven\nfields:\n  ticket: \"PROJ-1\"\n".to_string());
        let text = serde_json::to_string(&super::archived_json(&store)).unwrap();
        assert!(text.ends_with(r#""fields":{"ticket":"PROJ-1"},"whyExcerpt":"登入需要第二道規則。"}]"#), "{text}");
    }

    #[test]
    fn the_archived_list_hints_five_documents_of_every_archived_change_in_one_prefetch() {
        // design Implementation Contract「資料形狀」：metadata、tasks.md、兩張工單、proposal.md，一次提示。
        use crate::store::DocRef;
        let store = TestStore::default();
        for dated in ["2026-11-20-old", "2026-11-21-new"] {
            store.archived_metas.borrow_mut().insert(dated.to_string(), "schema: spec-driven\n".to_string());
        }
        super::archived_json(&store);
        let hint = |dated_name: &str| {
            [
                DocRef::ArchivedMeta { dated_name },
                DocRef::ArchivedArtifact { dated_name, artifact: "tasks.md" },
                DocRef::ArchivedArtifact { dated_name, artifact: crate::station::REVIEW.doc },
                DocRef::ArchivedArtifact { dated_name, artifact: crate::station::VERIFY.doc },
                DocRef::ArchivedArtifact { dated_name, artifact: "proposal.md" },
            ]
            .map(|doc| format!("{doc:?}"))
            .to_vec()
        };
        assert_eq!(*store.prefetches.borrow(), [[hint("2026-11-21-new"), hint("2026-11-20-old")].concat()]);
    }

    // --- sharp edges of the archived why line (archived-list-why-excerpt, design「Audit」) ---

    #[test]
    fn an_archived_why_line_of_two_megabytes_comes_back_whole() {
        let line = "長".repeat(700_000);
        assert!(line.len() > 2_000_000);
        let items = super::archived_json(&archived_with_proposal(Some(&format!("## Why\n\n{line}\n"))));
        assert_eq!(items[0].why_excerpt.as_deref(), Some(line.as_str()));
    }

    #[test]
    fn the_archived_list_of_1500_changes_hints_one_time() {
        let store = TestStore::default();
        for n in 0..1500 {
            let dated = format!("2026-01-01-c{n:04}");
            store.archived_metas.borrow_mut().insert(dated.clone(), "schema: spec-driven\n".to_string());
            store.put_archived_artifact(&dated, "proposal.md", &format!("## Why\n\n第 {n} 個。\n"));
        }
        let items = super::archived_json(&store);
        assert_eq!(items.len(), 1500);
        assert!(items.iter().all(|item| item.why_excerpt.is_some()));
        let prefetches = store.prefetches.borrow();
        assert_eq!((prefetches.len(), prefetches[0].len()), (1, 7500));
    }

    #[test]
    fn an_archived_why_line_with_quotes_backslashes_and_control_characters_is_escaped_in_the_json() {
        let line = "他說 \"好\"，路徑是 C:\\temp\\a，\u{1b}[31m紅字\u{1b}[0m 與\ttab\u{1}";
        let store = archived_with_proposal(Some(&format!("## Why\n\n{line}\n")));
        let text = serde_json::to_string(&super::archived_json(&store)).unwrap();
        // No raw control character goes out: a terminal that prints the JSON gets no escape sequence.
        assert!(!text.chars().any(char::is_control), "{text:?}");
        let back: serde_json::Value = serde_json::from_str(&text).unwrap();
        assert_eq!(back[0]["whyExcerpt"], serde_json::json!(line));
    }

    #[test]
    fn an_archived_proposal_with_crlf_line_ends_gives_a_why_line_with_no_carriage_return() {
        let store = archived_with_proposal(Some("## Why\r\n\r\n修正排序。\r\n\r\n## What Changes\r\n"));
        assert_eq!(super::archived_json(&store)[0].why_excerpt.as_deref(), Some("修正排序。"));
    }

    #[test]
    fn an_archived_proposal_that_is_not_markdown_gives_no_why_line_and_no_panic() {
        let hashes = "#".repeat(100_000);
        for text in [
            "",
            "\0\0\0",
            "## Why",
            "## Why\n<!-- 沒有關閉的註解\n內容\n",
            "{\"json\": true}",
            "## Why\r\r只有 CR 的換行\r",
            "##Why\n沒有空格\n",
            hashes.as_str(),
        ] {
            let items = super::archived_json(&archived_with_proposal(Some(text)));
            assert_eq!(items[0].why_excerpt, None, "{:?}", &text[..text.len().min(40)]);
        }
    }
}
