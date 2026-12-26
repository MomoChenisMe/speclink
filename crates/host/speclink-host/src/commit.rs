//! What a commit carries besides its documents: the actor name and the
//! events. Every commit path of the Host uses these two mappings, so a store
//! sees the same actor string and the same event payload whichever store it
//! is. [`event_resource`] is the way back: the resource a stored event is
//! about, for a host that pushes events to its clients.

use crate::context::Actor;
use speclink_core::command::DomainEvent;
use speclink_protocol::events::InvalidationScope;

/// The actor string recorded in store history and event records. A store
/// needs a non-empty actor, so anonymity maps to the stable "anonymous"
/// placeholder instead of an unattributable empty string.
pub(crate) fn actor_name(actor: &Actor) -> String {
    actor.display().unwrap_or("anonymous").to_string()
}

/// The camelCase subject payload of a domain event. With the event's stable
/// kind string it is all a store keeps of the event; no store type is
/// involved, so every commit path shares this one mapping.
///
/// As audited, a payload carries no secret: names, keys and a recorded commit
/// — never a config value, a free field's value, a token or document content
/// (`workflow-config-changed` has the changed keys, a stamp event the commit
/// it recorded). The push to a client carries no payload at all: it names
/// only the resource that changed ([`event_resource`]).
pub fn event_payload(event: &DomainEvent) -> serde_json::Value {
    use serde_json::json;
    match event {
        DomainEvent::ChangeCreated { change, .. } => json!({ "change": change }),
        DomainEvent::ArtifactCreated { change, artifact, .. } => json!({ "change": change, "artifact": artifact }),
        DomainEvent::TaskCompleted { change, task_id, touched_files, .. } => {
            // Additive: consumers that never read touchedFiles keep working,
            // and an empty list is the honest answer when nothing was
            // attributable — never a guess.
            json!({ "change": change, "taskId": task_id, "touchedFiles": touched_files })
        }
        DomainEvent::TaskUncompleted { change, task_id, .. } => json!({ "change": change, "taskId": task_id }),
        DomainEvent::TaskMoved { change, .. } => json!({ "change": change }),
        DomainEvent::ChangeClaimed { change, .. } => json!({ "change": change }),
        DomainEvent::ChangeClaimReleased { change, .. } => json!({ "change": change }),
        DomainEvent::ChangeMarkedInProgress { change, .. } => json!({ "change": change }),
        DomainEvent::ChangeInProgressRemoved { change, .. } => json!({ "change": change }),
        DomainEvent::ChangeDependsChanged { change, depends_on, .. } => json!({ "change": change, "dependsOn": depends_on }),
        DomainEvent::ChangeSchemaChanged { change, schema, .. } => json!({ "change": change, "schema": schema }),
        DomainEvent::ChangeRanked { change, .. } => json!({ "change": change }),
        // The keys only. A field's value is the host's own data, and an event
        // goes to every subscriber.
        DomainEvent::ChangeFieldsChanged { change, keys, .. } => json!({ "change": change, "keys": keys }),
        DomainEvent::DiscussionFieldsChanged { slug, keys, .. } => json!({ "slug": slug, "keys": keys }),
        DomainEvent::ChangeLanded { change, commit, branch, .. } => {
            // `branch` is in the payload only when the report gave one.
            let mut payload = json!({ "change": change, "commit": commit });
            if let Some(branch) = branch {
                payload["branch"] = json!(branch);
            }
            payload
        }
        DomainEvent::ChangeArchived { change, dated_name, .. } => json!({ "change": change, "datedName": dated_name }),
        DomainEvent::ChangeDiscarded { change, .. } => json!({ "change": change }),
        DomainEvent::DiscussionCreated { slug, .. } => json!({ "slug": slug }),
        DomainEvent::DiscussionContextSet { slug, .. } => json!({ "slug": slug }),
        DomainEvent::DiscussionRoundAdded { slug, round, .. } => json!({ "slug": slug, "round": round }),
        DomainEvent::DiscussionConcluded { slug, .. } => json!({ "slug": slug }),
        DomainEvent::DiscussionPromoted { slug, change, .. } => json!({ "slug": slug, "change": change }),
        DomainEvent::DiscussionLinked { slug, change, .. } => json!({ "slug": slug, "change": change }),
        DomainEvent::DiscussionSealed { slug, change, .. } => json!({ "slug": slug, "change": change }),
        DomainEvent::DiscussionUnlinked { slug, change, .. } => json!({ "slug": slug, "change": change }),
        DomainEvent::ChangeProvenanceChanged { change, .. } => json!({ "change": change }),
        DomainEvent::DiscussionArchived { slug, .. } => json!({ "slug": slug }),
        DomainEvent::DiscussionRestored { slug, .. } => json!({ "slug": slug }),
        DomainEvent::DiscussionCutSet { slug, cut, .. } => json!({ "slug": slug, "cut": cut }),
        // No subject and no content: the project has one LANGUAGE document.
        DomainEvent::LanguageReplaced { .. } => json!({}),
        // The keys only, as the fields events: a value is the host's own data.
        DomainEvent::WorkflowConfigChanged { keys, .. } => json!({ "keys": keys }),
        DomainEvent::DiscussionDiscarded { slug, .. } => json!({ "slug": slug }),
        DomainEvent::ReviewRoundAdded { change, round, .. } => json!({ "change": change, "round": round }),
        DomainEvent::ReviewStamped { change, commit, .. } | DomainEvent::VerifyStamped { change, commit, .. } => {
            // `commit` is in the payload only when the stamp recorded one, so
            // a stamp without it keeps the `{change}` payload it always had.
            let mut payload = json!({ "change": change });
            if let Some(commit) = commit {
                payload["commit"] = json!(commit);
            }
            payload
        }
        DomainEvent::ReviewDiscarded { change, .. } => json!({ "change": change }),
        DomainEvent::VerifyRoundAdded { change, round, .. } => json!({ "change": change, "round": round }),
        DomainEvent::VerifyDiscarded { change, .. } => json!({ "change": change }),
        DomainEvent::StampsCarried { change, commit, stations, .. } => {
            json!({ "change": change, "commit": commit, "stations": stations })
        }
    }
}

/// The resource a stored event is about: its category and its identity,
/// from the event's kind name and its payload. This is the one table of it;
/// the demo server's stream and a host with its own push both use it.
///
/// `change-archived` points at the specs the archive promoted; every other
/// change event, the two quality stations' events and the landing report
/// point at the change; every discussion event at the discussion. A name
/// this table does not have is `unknown` with no identity: the client then
/// reads everything again, and misses nothing. An import's `scope-imported`
/// is left out for that reason: it changes every resource of the scope. So is
/// `workflow-config-changed`: the workflow config is none of the categories.
pub fn event_resource(kind: &str, payload: &serde_json::Value) -> (InvalidationScope, String) {
    let field = |key: &str| payload.get(key).and_then(serde_json::Value::as_str).unwrap_or_default().to_string();
    match kind {
        "change-created"
        | "artifact-created"
        | "task-completed"
        | "task-uncompleted"
        | "task-moved"
        | "change-claimed"
        | "change-claim-released"
        | "change-marked-in-progress"
        | "change-in-progress-removed"
        | "change-depends-changed"
        | "change-schema-changed"
        | "change-ranked"
        | "change-fields-changed"
        | "change-landed"
        | "change-discarded"
        | "change-provenance-changed"
        | "review-round-added"
        | "review-stamped"
        | "review-discarded"
        | "verify-round-added"
        | "verify-stamped"
        | "verify-discarded"
        | "stamps-carried" => (InvalidationScope::Change, field("change")),
        "change-archived" => (InvalidationScope::Spec, field("change")),
        "discussion-created"
        | "discussion-context-set"
        | "discussion-round-added"
        | "discussion-concluded"
        | "discussion-promoted"
        | "discussion-linked"
        | "discussion-sealed"
        | "discussion-unlinked"
        | "discussion-archived"
        | "discussion-restored"
        | "discussion-cut-set"
        | "discussion-fields-changed"
        | "discussion-discarded" => (InvalidationScope::Discussion, field("slug")),
        _ => (InvalidationScope::Unknown("unknown".to_string()), String::new()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::context::ActorSource;
    use serde_json::json;

    fn at() -> chrono::DateTime<chrono::Utc> {
        chrono::DateTime::from_timestamp_millis(1_800_000_000_000).unwrap()
    }

    #[test]
    fn payloads_are_camel_case_and_leave_the_event_time_out() {
        let rows = [
            (
                DomainEvent::TaskCompleted {
                    change: "add-x".into(),
                    task_id: "tsk_1".into(),
                    touched_files: vec!["src/a.rs".into()],
                    occurred_at: at(),
                },
                json!({ "change": "add-x", "taskId": "tsk_1", "touchedFiles": ["src/a.rs"] }),
            ),
            (
                DomainEvent::ChangeDependsChanged {
                    change: "add-x".into(),
                    depends_on: vec!["add-w".into()],
                    occurred_at: at(),
                },
                json!({ "change": "add-x", "dependsOn": ["add-w"] }),
            ),
            (
                DomainEvent::ChangeArchived {
                    change: "add-x".into(),
                    dated_name: "2026-11-10-add-x".into(),
                    occurred_at: at(),
                },
                json!({ "change": "add-x", "datedName": "2026-11-10-add-x" }),
            ),
            (
                DomainEvent::DiscussionRoundAdded { slug: "talk".into(), round: 2, occurred_at: at() },
                json!({ "slug": "talk", "round": 2 }),
            ),
            (
                DomainEvent::ChangeLanded {
                    change: "add-x".into(),
                    commit: "0123456789ab".into(),
                    branch: Some("speclink/add-x".into()),
                    occurred_at: at(),
                },
                json!({ "change": "add-x", "commit": "0123456789ab", "branch": "speclink/add-x" }),
            ),
            (
                DomainEvent::ChangeLanded {
                    change: "add-x".into(),
                    commit: "0123456789ab".into(),
                    branch: None,
                    occurred_at: at(),
                },
                json!({ "change": "add-x", "commit": "0123456789ab" }),
            ),
            (
                DomainEvent::ChangeFieldsChanged {
                    change: "add-x".into(),
                    keys: vec!["source".into(), "ticket".into()],
                    occurred_at: at(),
                },
                json!({ "change": "add-x", "keys": ["source", "ticket"] }),
            ),
            (
                DomainEvent::DiscussionFieldsChanged { slug: "talk".into(), keys: vec!["owner".into()], occurred_at: at() },
                json!({ "slug": "talk", "keys": ["owner"] }),
            ),
            (
                DomainEvent::DiscussionUnlinked { slug: "talk".into(), change: "add-x".into(), occurred_at: at() },
                json!({ "slug": "talk", "change": "add-x" }),
            ),
            (
                DomainEvent::ChangeProvenanceChanged { change: "add-x".into(), occurred_at: at() },
                json!({ "change": "add-x" }),
            ),
        ];
        for (event, payload) in rows {
            assert_eq!(event_payload(&event), payload, "{}", event.kind());
        }
    }

    #[test]
    fn a_stamp_event_carries_the_commit_only_when_the_stamp_recorded_one() {
        let sha = "0123456789abcdef0123456789abcdef01234567";
        for (with, without) in [
            (
                DomainEvent::ReviewStamped { change: "add-x".into(), commit: Some(sha.into()), occurred_at: at() },
                DomainEvent::ReviewStamped { change: "add-x".into(), commit: None, occurred_at: at() },
            ),
            (
                DomainEvent::VerifyStamped { change: "add-x".into(), commit: Some(sha.into()), occurred_at: at() },
                DomainEvent::VerifyStamped { change: "add-x".into(), commit: None, occurred_at: at() },
            ),
        ] {
            assert_eq!(event_payload(&with), json!({ "change": "add-x", "commit": sha }), "{}", with.kind());
            // Byte for byte the payload a stamp had before it carried a commit.
            assert_eq!(event_payload(&without).to_string(), r#"{"change":"add-x"}"#, "{}", without.kind());
        }
    }

    #[test]
    fn a_fields_event_points_at_its_change_or_its_discussion() {
        assert_eq!(
            event_resource("change-fields-changed", &json!({ "change": "add-x", "keys": ["ticket"] })),
            (InvalidationScope::Change, "add-x".to_string())
        );
        assert_eq!(
            event_resource("discussion-fields-changed", &json!({ "slug": "talk", "keys": ["owner"] })),
            (InvalidationScope::Discussion, "talk".to_string())
        );
    }

    #[test]
    fn the_cross_resource_events_point_at_the_resource_they_name() {
        assert_eq!(
            event_resource("discussion-unlinked", &json!({ "slug": "two", "change": "add-two" })),
            (InvalidationScope::Discussion, "two".to_string())
        );
        assert_eq!(
            event_resource("change-provenance-changed", &json!({ "change": "add-two" })),
            (InvalidationScope::Change, "add-two".to_string())
        );
    }

    #[test]
    fn an_import_points_at_no_one_resource_so_the_client_reads_everything_again() {
        assert_eq!(
            event_resource("scope-imported", &json!({ "documents": 3 })),
            (InvalidationScope::Unknown("unknown".to_string()), String::new())
        );
    }

    #[test]
    fn an_anonymous_actor_has_the_stable_placeholder_name() {
        assert_eq!(actor_name(&Actor::Anonymous), "anonymous");
        let alice = Actor::Identified {
            display: "Alice <alice@example.com>".to_string(),
            source: ActorSource::GitConfig,
        };
        assert_eq!(actor_name(&alice), "Alice <alice@example.com>");
    }
}
