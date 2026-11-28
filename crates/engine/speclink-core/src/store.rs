//! The storage seam: the engine reads and writes spec documents exclusively
//! through this interface. Implementations own the physical layout (paths,
//! directory structure, archive naming, timestamps); the engine speaks in
//! domain terms: changes, artifacts, delta/canonical specs, discussions, and
//! the workflow config.
//!
//! The trait is synchronous and object-safe on purpose — the engine carries a
//! `&dyn Store`, and the CLI (or a future SDK host) picks the implementation
//! at its assembly point. Method inventory strictly mirrors the engine's
//! current filesystem calls; nothing is added speculatively for future
//! backends.
//!
//! `PathBuf` return values are *display locations* (what payloads and human
//! output print), not an invitation to do filesystem work on them — all
//! content access goes through the trait.

use crate::model::Change;
use anyhow::Result;
use std::collections::BTreeMap;
use std::path::PathBuf;

/// A discussion document as stored: raw text plus its identity and location.
/// Parsing (frontmatter, rounds, sections) is engine logic and stays out of
/// the storage layer.
#[derive(Debug, Clone)]
pub struct DiscussionDoc {
    /// Slug identity. For archived documents this is derived from the stored
    /// name with the archive date prefix removed (a `-N` reuse suffix is kept,
    /// matching the listing behavior the CLI has always had).
    pub slug: String,
    pub text: String,
    /// Display location of the document.
    pub path: PathBuf,
    pub archived: bool,
    /// When the store last modified the document, in whole seconds since the
    /// Unix epoch: the file time, or the key's time behind a store port. 0 is
    /// a store that cannot tell.
    pub updated_at_secs: u64,
}

/// A document a caller is about to read, for [`Store::prefetch`]. Each kind
/// stands for one read method and takes that method's names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DocRef<'a> {
    /// A document of an active change: [`Store::read_artifact`].
    Artifact { change: &'a str, artifact: &'a str },
    /// The data file of an archived change: [`Store::read_archived_meta`].
    ArchivedMeta { dated_name: &'a str },
    /// A document of an archived change: [`Store::read_archived_artifact`].
    ArchivedArtifact { dated_name: &'a str, artifact: &'a str },
    /// The canonical spec of a capability: [`Store::read_canonical_spec`].
    CanonicalSpec { capability: &'a str },
}

/// `&self` as `&dyn Store`, for a default method that hands the store to an
/// engine function taking `&dyn Store`. Every sized [`Store`] has it.
pub trait AsDynStore {
    fn as_dyn_store(&self) -> &dyn Store;
}

impl<T: Store> AsDynStore for T {
    fn as_dyn_store(&self) -> &dyn Store {
        self
    }
}

/// Storage interface for spec documents.
///
/// Artifact identifiers (`artifact` parameters) are the schema-defined output
/// paths relative to a change — e.g. `proposal.md`, `specs/<cap>/spec.md`.
/// They are domain vocabulary (every schema names its artifacts this way),
/// not storage layout.
pub trait Store: AsDynStore {
    /// Workspace-relative name of the spec directory, for the paths messages
    /// render (`<spec dir>/changes/<name>/.meta.yaml`). Backends without a
    /// local spec directory keep the default folder name.
    fn spec_dir_display(&self) -> String {
        crate::workspace::DEFAULT_SPEC_DIR.to_string()
    }
    /// Workspace-relative display path of a change's data file, as messages
    /// render it. Backends that still read a legacy name override this so a
    /// message names the file that is actually there.
    fn change_meta_display(&self, name: &str) -> String {
        crate::model::change_meta_file(&self.spec_dir_display(), name, crate::model::META_FILE)
    }

    // --- changes ---

    /// Active changes with parsed metadata, sorted by name. Missing storage
    /// yields an empty list.
    fn list_changes(&self) -> Vec<Change>;
    /// A single active change by name.
    fn find_change(&self, name: &str) -> Option<Change>;
    /// Whether an active change exists.
    fn change_exists(&self, name: &str) -> bool;
    /// Create a change with the given raw metadata document. Returns the
    /// change's display location.
    fn create_change(&self, name: &str, meta_text: &str) -> Result<PathBuf>;
    /// Last-modified time of a change in whole seconds since the Unix epoch —
    /// the sort key for "most recently updated" orderings. Missing change → 0.
    fn updated_at_secs(&self, name: &str) -> u64;
    /// Raw metadata document of an active change, or None when the change does
    /// not exist (symmetric with `read_archived_meta`). Stamping flows read the
    /// raw text, append, and write back — never re-serialize.
    fn read_change_meta(&self, name: &str) -> Option<String>;
    /// Overwrite the metadata document of an active change (symmetric with
    /// `write_archived_meta`).
    fn write_change_meta(&self, name: &str, content: &str) -> Result<()>;
    /// Delete an active change outright — the storage side of `discard`.
    /// Removes the change's entire document tree; a removal failure (a locked
    /// directory, a permissions error) surfaces as an error. The engine guards
    /// existence before calling, so this is never a "not found" path.
    fn delete_change(&self, name: &str) -> Result<()>;

    /// Whether this backend adjudicates ownership — the `claim` verb's
    /// precondition. Ownership is a team-system concept: a single-writer
    /// local checkout has nobody to coordinate with, so the plain fs store
    /// keeps the default `false` and `claim` refuses there as it always has.
    fn supports_ownership(&self) -> bool {
        false
    }

    // --- artifacts ---

    /// Artifact content, or None when it does not exist.
    fn read_artifact(&self, change: &str, artifact: &str) -> Option<String>;
    /// Write (create or overwrite) an artifact. Returns its display location.
    fn write_artifact(&self, change: &str, artifact: &str, content: &str) -> Result<PathBuf>;
    /// Whether an artifact exists (an empty document counts).
    fn artifact_exists(&self, change: &str, artifact: &str) -> bool;
    /// Delete a document inside an active change — the storage side of the
    /// review ticket's discard/stamp (its only current caller). The engine
    /// guards existence before calling. Backends that cannot delete refuse
    /// loudly via this default instead of silently keeping the document.
    fn delete_artifact(&self, change: &str, artifact: &str) -> Result<()> {
        let _ = (change, artifact);
        anyhow::bail!("this store backend does not support deleting change documents")
    }

    // --- completion evidence ---

    /// The change's completion-evidence record text (the serialized
    /// [`crate::tasks::TouchedRecord`]), or None when the change carries no
    /// record. Absence is a normal state: a change whose tasks claimed no new
    /// file has nothing to record.
    fn read_evidence(&self, change: &str) -> Option<String>;
    /// Write (create or overwrite) the change's evidence record text. Every
    /// backend implements this: a store that silently dropped the write would
    /// lose the only durable answer to "which files did this task touch".
    fn write_evidence(&self, change: &str, content: &str) -> Result<()>;

    // --- delta specs ---

    /// Capability names that have a delta spec document in the change, sorted.
    fn delta_capabilities(&self, change: &str) -> Vec<String>;
    /// Whether the change has any capability container at all, even without a
    /// spec document inside (drives the "No delta specs found" warning).
    fn has_capability_dirs(&self, change: &str) -> bool;

    // --- canonical specs ---

    /// Capability names with a canonical spec, unsorted (callers sort).
    fn list_canonical_capabilities(&self) -> Vec<String>;
    /// Whether a canonical spec exists for the capability.
    fn canonical_spec_exists(&self, cap: &str) -> bool;
    /// Canonical spec content, or None when absent.
    fn read_canonical_spec(&self, cap: &str) -> Option<String>;
    /// Write (create or overwrite) a canonical spec.
    fn write_canonical_spec(&self, cap: &str, content: &str) -> Result<()>;
    /// Display location of a capability's canonical spec.
    fn canonical_spec_path(&self, cap: &str) -> PathBuf;

    // --- archive ---

    /// Archived change dated names, sorted descending. Backends that do not
    /// expose archive browsing may keep the empty default.
    fn list_archived_changes(&self) -> Vec<String> {
        Vec::new()
    }
    /// Whether an archived change with this dated name exists.
    fn archived_change_exists(&self, dated_name: &str) -> bool;
    /// Move an active change into the archive under its dated name.
    fn archive_change(&self, name: &str, dated_name: &str) -> Result<()>;
    /// Raw metadata document of an archived change.
    fn read_archived_meta(&self, dated_name: &str) -> Option<String>;
    /// Overwrite the metadata document of an archived change.
    fn write_archived_meta(&self, dated_name: &str, content: &str) -> Result<()>;
    /// Raw artifact content of an archived change, addressed by dated name +
    /// output path (e.g. `proposal.md`, `specs/<cap>/spec.md`) — the read-only
    /// counterpart of `read_artifact` for the archive. Default: no archived
    /// document browsing (backends opt in by overriding).
    fn read_archived_artifact(&self, dated_name: &str, artifact: &str) -> Option<String> {
        let _ = (dated_name, artifact);
        None
    }
    /// Capability names with a delta spec inside an archived change, sorted.
    /// Default: empty (same opt-in rule as `read_archived_artifact`).
    fn archived_delta_capabilities(&self, dated_name: &str) -> Vec<String> {
        let _ = dated_name;
        Vec::new()
    }

    // --- discussions ---

    /// Whether a live discussion exists for the slug.
    fn live_discussion_exists(&self, slug: &str) -> bool;
    /// Whether any archived discussion exists for the slug.
    fn archived_discussion_exists(&self, slug: &str) -> bool;
    /// Display location a live discussion has (or would have).
    fn live_discussion_path(&self, slug: &str) -> PathBuf;
    /// Live discussion content, or None when absent.
    fn read_live_discussion(&self, slug: &str) -> Option<String>;
    /// Write (create or overwrite) a live discussion. Returns its display
    /// location.
    fn write_live_discussion(&self, slug: &str, content: &str) -> Result<PathBuf>;
    /// Delete a live discussion document.
    fn delete_live_discussion(&self, slug: &str) -> Result<()>;
    /// Resolve a slug to its document: live first, then the newest archived
    /// candidate.
    fn read_discussion(&self, slug: &str) -> Option<DiscussionDoc>;
    /// All live discussions. Missing storage yields an empty list.
    fn list_live_discussions(&self) -> Vec<DiscussionDoc>;
    /// All archived discussions, ordered by stored name (archive date order).
    fn list_archived_discussions(&self) -> Vec<DiscussionDoc>;
    /// Move a live discussion into the archive, named by its creation date.
    /// Returns the stored archive name, or None when no live document exists.
    /// A name collision (same day, reused slug) must be resolved by the
    /// implementation, never an error.
    fn archive_discussion(&self, slug: &str, created: &str) -> Result<Option<String>>;
    /// Move the newest archived discussion of the slug back to the live set —
    /// the record a slug read resolves when no live one exists — with its
    /// content unchanged. Returns the name it had in the archive, or None when
    /// the slug has no archived record (nothing is written). The move is
    /// atomic: the record is live and gone from the archive, or nothing
    /// changed. The caller refuses first when a live record already exists.
    fn restore_discussion(&self, slug: &str) -> Result<Option<String>>;

    // --- read batching ---

    /// A hint: the caller is about to read `docs`. A backend that pays for
    /// every call reads them together here, so the reads that follow cost no
    /// more calls. It changes no answer, so the default does nothing; a name
    /// that cannot make a document is skipped, never an error.
    fn prefetch(&self, docs: &[DocRef<'_>]) {
        let _ = docs;
    }

    // --- workflow config ---

    /// Raw workflow configuration document, or None when absent.
    fn read_workflow_config(&self) -> Option<String>;
    /// Write (create or overwrite) the workflow configuration document. The
    /// workflow-config commands validate the content first; nothing else
    /// calls this. A backend that cannot write the document keeps this
    /// default, which refuses and names the backend.
    fn write_workflow_config(&self, content: &str) -> Result<()> {
        let _ = content;
        anyhow::bail!(
            "this store backend ({}) does not support writing the workflow config",
            std::any::type_name::<Self>()
        )
    }

    // --- shared vocabulary ---

    /// The project's LANGUAGE document (shared vocabulary), or None when the
    /// project has none — a missing vocabulary is a normal state, not an error.
    fn read_language(&self) -> Option<String>;
    /// Write (create or replace) the whole LANGUAGE document. The content
    /// lands as given: nothing is merged, added or trimmed.
    fn write_language(&self, content: &str) -> Result<()>;

    // --- board order ---

    /// The board ranks of `changes` (the active changes the caller just
    /// listed), keyed by change name; an unranked change and a name outside
    /// `changes` are absent. `plan` and `change rank` read the order here. The
    /// default is each change's own metadata. A backend that keeps the order in
    /// one document (the remote board resource) overrides this method and
    /// [`Store::write_board_ranks`] together.
    fn board_ranks(&self, changes: &[Change]) -> BTreeMap<String, String> {
        crate::plan::meta_ranks(changes)
    }

    /// Write a batch of board ranks — all the ranks one `change rank` writes.
    /// The default writes each into its change's metadata, in the given
    /// order, by the same text surgery as `change depends` (the other bytes
    /// kept, the key checked to be lowercase letters). It stops at the first
    /// failure and keeps what it already wrote.
    fn write_board_ranks(&self, ranks: &[(String, String)]) -> Result<()> {
        for (change, key) in ranks {
            crate::model::set_board_rank(self.as_dyn_store(), change, key)?;
        }
        Ok(())
    }
}
