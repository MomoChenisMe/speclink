//! Artifact DAG status.

use crate::model::{self, Change};
use crate::schema::Schema;
use crate::store::Store;
use serde::Serialize;

#[derive(Debug, Serialize, serde::Deserialize)]
pub struct ArtifactStatusJson {
    pub id: String,
    #[serde(rename = "outputPath")]
    pub output_path: String,
    pub status: String,
    /// Whether the schema needs this artifact before apply: it is in `applyRequires` or a
    /// prerequisite of one of them, however deep. The schema alone decides it. The engine
    /// always sets it; a report read back from an older server has none, and the key stays out.
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub required: Option<bool>,
    #[serde(rename = "missingDeps", skip_serializing_if = "Vec::is_empty", default)]
    pub blocked_by: Vec<String>,
}

#[derive(Debug, Serialize, serde::Deserialize)]
pub struct StatusReport {
    #[serde(rename = "changeName")]
    pub change_name: String,
    #[serde(rename = "schemaName")]
    pub schema_name: String,
    #[serde(rename = "isComplete")]
    pub is_complete: bool,
    #[serde(rename = "applyRequires")]
    pub apply_requires: Vec<String>,
    pub artifacts: Vec<ArtifactStatusJson>,
}

/// Dependency tier (longest chain to a root) for topological display ordering.
fn tier(schema: &Schema, id: &str, memo: &mut std::collections::HashMap<String, usize>) -> usize {
    if let Some(v) = memo.get(id) {
        return *v;
    }
    let t = match schema.artifact(id) {
        Some(a) if a.requires.is_empty() => 0,
        Some(a) => a.requires.iter().map(|r| tier(schema, r, memo) + 1).max().unwrap_or(0),
        None => 0,
    };
    memo.insert(id.to_string(), t);
    t
}

/// Artifacts in status display order (topological, alphabetical tiebreak).
pub fn display_order(schema: &Schema) -> Vec<&crate::schema::Artifact> {
    let mut memo = std::collections::HashMap::new();
    let mut arts: Vec<&crate::schema::Artifact> = schema.artifacts.iter().collect();
    arts.sort_by(|a, b| {
        let (ta, tb) = (tier(schema, &a.id, &mut memo), tier(schema, &b.id, &mut memo));
        ta.cmp(&tb).then_with(|| a.id.cmp(&b.id))
    });
    arts
}

/// First not-done artifact in display order (used as the default for `instructions` with no
/// artifact argument) — the next incomplete artifact is returned.
pub fn first_incomplete_artifact(store: &dyn Store, change: &Change, schema: &Schema) -> Option<String> {
    display_order(schema)
        .into_iter()
        .find(|a| !model::artifact_done(store, &change.name, a))
        .map(|a| a.id.to_string())
}

/// The ids of `applyRequires` and every artifact they need, followed back through `requires`.
fn required_ids(schema: &Schema) -> std::collections::HashSet<&str> {
    let mut required = std::collections::HashSet::new();
    let mut pending: Vec<&str> = schema.apply_requires.iter().map(String::as_str).collect();
    while let Some(id) = pending.pop() {
        if required.insert(id) {
            if let Some(a) = schema.artifact(id) {
                pending.extend(a.requires.iter().map(String::as_str));
            }
        }
    }
    required
}

pub fn build(store: &dyn Store, change: &Change, schema: &Schema) -> StatusReport {
    let statuses = model::artifact_statuses(schema, store, &change.name);
    let required = required_ids(schema);
    let mut artifacts = Vec::new();
    for a in display_order(schema) {
        let status = statuses
            .iter()
            .find(|(id, _)| *id == a.id)
            .map(|(_, s)| s.as_str())
            .unwrap_or("blocked");
        let blocked_by = if status == "blocked" {
            model::blocked_by(schema, store, &change.name, &a.id)
        } else {
            Vec::new()
        };
        artifacts.push(ArtifactStatusJson {
            id: a.id.to_string(),
            output_path: a.output_path.to_string(),
            status: status.to_string(),
            required: Some(required.contains(a.id.as_str())),
            blocked_by,
        });
    }
    StatusReport {
        change_name: change.name.clone(),
        schema_name: schema.display_name.clone(),
        is_complete: model::is_complete(schema, store, &change.name),
        apply_requires: schema.apply_requires.iter().map(|s| s.to_string()).collect(),
        artifacts,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::schema::{builtin, Artifact};
    use crate::teststore::TestStore;

    const META: &str = "schema: spec-driven\ncreated: 2026-11-30\n";

    fn required_of(report: &StatusReport) -> Vec<(String, Option<bool>)> {
        report.artifacts.iter().map(|a| (a.id.clone(), a.required)).collect()
    }

    fn report_for(schema: &Schema, store: &TestStore) -> StatusReport {
        let change = store.find_change("add-demo").expect("the test change exists");
        build(store, &change, schema)
    }

    #[test]
    fn spec_driven_marks_design_as_the_only_optional_artifact() {
        // spec verb-contract「status 標示必要的文件」的 Example：內建流程的 required。
        let store = TestStore::with_meta("add-demo", META);
        let report = report_for(&builtin("spec-driven").unwrap(), &store);
        assert_eq!(
            required_of(&report),
            [("proposal", true), ("design", false), ("specs", true), ("tasks", true)]
                .map(|(id, r)| (id.to_string(), Some(r)))
        );
    }

    #[test]
    fn no_spec_change_marks_proposal_and_tasks_and_not_design() {
        let store = TestStore::with_meta("add-demo", "schema: no-spec-change\ncreated: 2026-11-30\n");
        let report = report_for(&builtin("no-spec-change").unwrap(), &store);
        assert_eq!(
            required_of(&report),
            [("proposal", true), ("design", false), ("tasks", true)].map(|(id, r)| (id.to_string(), Some(r)))
        );
    }

    #[test]
    fn a_custom_schema_marks_every_prerequisite_of_apply_requires_however_deep() {
        let art = |id: &str, requires: &[&str]| Artifact {
            id: id.to_string(),
            output_path: format!("{id}.md"),
            template_name: format!("{id}.md"),
            description: String::new(),
            requires: requires.iter().map(|r| r.to_string()).collect(),
            instruction: None,
            template: None,
        };
        // root ← middle ← leaf（apply 需要 leaf）；side 只靠 root，不在 apply 的前置裡。
        let schema = Schema {
            name: "deep".to_string(),
            display_name: "deep".to_string(),
            description: None,
            source: "project".to_string(),
            artifacts: vec![art("root", &[]), art("middle", &["root"]), art("leaf", &["middle"]), art("side", &["root"])],
            apply_requires: vec!["leaf".to_string()],
            apply_tracks: None,
            apply_instruction: None,
        };
        let store = TestStore::with_meta("add-demo", "schema: deep\ncreated: 2026-11-30\n");
        let report = report_for(&schema, &store);
        assert_eq!(
            required_of(&report),
            [("root", true), ("middle", true), ("side", false), ("leaf", true)]
                .map(|(id, r)| (id.to_string(), Some(r)))
        );
    }

    #[test]
    fn required_does_not_follow_whether_the_document_is_written() {
        // spec verb-contract Scenario「required 不隨文件狀態改變」。
        let schema = builtin("spec-driven").unwrap();
        let store = TestStore::with_meta("add-demo", META);
        store.put_artifact("add-demo", "proposal.md", "## Why\n\nx\n");
        let design = |report: &StatusReport| {
            let d = report.artifacts.iter().find(|a| a.id == "design").unwrap();
            (d.status.clone(), d.required)
        };
        let before = report_for(&schema, &store);
        store.put_artifact("add-demo", "design.md", "## Context\n\nx\n");
        let after = report_for(&schema, &store);
        assert_eq!(design(&before), ("ready".to_string(), Some(false)));
        assert_eq!(design(&after), ("done".to_string(), Some(false)));
    }
}
