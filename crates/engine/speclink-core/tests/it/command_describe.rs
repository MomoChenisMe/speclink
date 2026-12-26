//! The engine commands' stable names and serializable params (spec command-runtime:
//! 引擎命令有穩定的名稱與可序列化的參數). One sample per `Command` variant; the
//! name/params pairs are pinned by `golden/command-describe.json`, so renaming a
//! command or one of its param keys turns this suite red.
//!
//! Regenerate the golden deliberately with:
//! UPDATE_GOLDEN=1 cargo test -p speclink-core --test it command_describe::

use speclink_core::command::{Command, DomainEvent, FileVerdict, StampVerdicts, COMMAND_NAMES, EVENT_NAMES};
use speclink_core::config::{ReviewList, SubagentStation, ToolName, WorkflowConfigEdit};
use speclink_core::listing::ListWorktreeJson;
use speclink_core::model::ReviewedScopeEntry;
use speclink_core::station::{CarryStatus, StationId};
use std::collections::BTreeMap;

/// Every variant's position, matched with no wildcard arm: a new `Command`
/// variant does not compile here until it has a sample below.
fn variant_index(cmd: &Command) -> usize {
    match cmd {
        Command::List { .. } => 0,
        Command::Show { .. } => 1,
        Command::Status { .. } => 2,
        Command::Instructions { .. } => 3,
        Command::Validate { .. } => 4,
        Command::Analyze { .. } => 5,
        Command::Trace { .. } => 6,
        Command::Plan { .. } => 7,
        Command::PlanStrict => 8,
        Command::ArtifactCat { .. } => 9,
        Command::EvidenceShow { .. } => 10,
        Command::LanguageShow => 11,
        Command::DiscussList { .. } => 12,
        Command::DiscussShow { .. } => 13,
        Command::DiscussSearch { .. } => 14,
        Command::NewChange { .. } => 15,
        Command::NewArtifact { .. } => 16,
        Command::TaskDone { .. } => 17,
        Command::TaskUndone { .. } => 18,
        Command::TaskMove { .. } => 19,
        Command::Claim { .. } => 20,
        Command::InProgressAdd { .. } => 21,
        Command::InProgressRemove { .. } => 22,
        Command::ChangeDepends { .. } => 23,
        Command::ChangeSchema { .. } => 24,
        Command::ChangeRank { .. } => 25,
        Command::Archive { .. } => 26,
        Command::Discard { .. } => 27,
        Command::DiscussNew { .. } => 28,
        Command::DiscussContext { .. } => 29,
        Command::DiscussAddRound { .. } => 30,
        Command::DiscussConclude { .. } => 31,
        Command::DiscussPromote { .. } => 32,
        Command::DiscussLink { .. } => 33,
        Command::DiscussSeal { .. } => 34,
        Command::DiscussArchive { .. } => 35,
        Command::DiscussDiscard { .. } => 36,
        Command::ReviewAddRound { .. } => 37,
        Command::ReviewShow { .. } => 38,
        Command::ReviewStamp { .. } => 39,
        Command::ReviewDiscard { .. } => 40,
        Command::VerifyAddRound { .. } => 41,
        Command::VerifyShow { .. } => 42,
        Command::VerifyStamp { .. } => 43,
        Command::VerifyDiscard { .. } => 44,
        Command::WorkflowConfigShow => 45,
        Command::WorkflowConfigEdit { .. } => 46,
        Command::WorkflowConfigReplace { .. } => 47,
        Command::ChangeLanded { .. } => 48,
        Command::ChangeFieldsEdit { .. } => 49,
        Command::DiscussFieldsEdit { .. } => 50,
        Command::ClaimRelease { .. } => 51,
        Command::LanguageReplace { .. } => 52,
        Command::DiscussRestore { .. } => 53,
        Command::DiscussSetCut { .. } => 54,
        Command::StampCarry { .. } => 55,
    }
}

const VARIANT_COUNT: usize = 56;

fn s(v: &str) -> String {
    v.to_string()
}

/// One command per variant, with representative params.
fn samples() -> Vec<Command> {
    let scope = vec![ReviewedScopeEntry { path: s("src/lib.rs"), hash: s("ab12") }];
    vec![
        Command::List {
            sort: s("name"),
            specs: false,
            changes: true,
            worktrees: BTreeMap::from([(
                s("demo"),
                ListWorktreeJson { path: s("/work/repo.worktrees/demo"), branch: s("speclink/demo") },
            )]),
            detail: true,
            archived: false,
        },
        Command::Show { item: Some(s("demo")), item_type: Some(s("change")) },
        Command::Status { change: Some(s("demo")), schema: None },
        Command::Instructions { artifact: Some(s("apply")), change: Some(s("demo")), schema: None },
        Command::Validate { item: Some(s("demo")), all: false, changes: false, specs: false, strict: true },
        Command::Analyze { change: Some(s("demo")) },
        Command::Trace { capability: s("host-kit") },
        Command::Plan { ranks: Some(BTreeMap::from([(s("demo"), s("a0"))])) },
        Command::PlanStrict,
        Command::ArtifactCat { artifact: s("proposal"), change: Some(s("demo")) },
        Command::EvidenceShow { change: s("demo") },
        Command::LanguageShow,
        Command::DiscussList { archived: true },
        Command::DiscussShow { slug: s("topic") },
        Command::DiscussSearch { terms: vec![s("host"), s("kit")] },
        Command::NewChange {
            name: s("demo"),
            description: Some(s("A demo change")),
            schema: Some(s("spec-driven")),
            agent: Some(s("claude")),
            from_discussion: Some(s("topic")),
            last: true,
            fields: BTreeMap::from([(s("source"), s("portal"))]),
        },
        Command::NewArtifact {
            kind: s("specs"),
            capability: Some(s("host-kit")),
            change: Some(s("demo")),
            content: Some(s("## ADDED Requirements\n")),
            force: false,
            new_capability: true,
        },
        Command::TaskDone {
            task_id: s("1.1"),
            change: Some(s("demo")),
            touched_files: Some(vec![s("src/lib.rs")]),
            head_commit: Some(s("abc123")),
        },
        Command::TaskUndone { task_id: s("1.1"), change: Some(s("demo")) },
        Command::TaskMove { change: s("demo"), from: 1, to: 3, before: Some(true) },
        Command::Claim { name: s("demo") },
        Command::InProgressAdd { name: s("demo"), branch: Some(s("feature/x")) },
        Command::InProgressRemove { name: s("demo") },
        Command::ChangeDepends { name: s("demo"), on: vec![s("base")], remove: false },
        Command::ChangeSchema { name: s("demo"), schema: s("spec-driven") },
        Command::ChangeRank {
            name: s("demo"),
            anchor: s("base"),
            position: speclink_core::plan::Side::After,
            force: false,
        },
        Command::Archive {
            change: Some(s("demo")),
            skip_specs: false,
            no_validate: false,
            mark_tasks_complete: false,
            carry_review: true,
            carry_verify: false,
        },
        Command::Discard { change: s("demo"), force: true },
        Command::DiscussNew { topic: s("Host kit"), slug: Some(s("host-kit")), kind: Some(s("feature")), fields: Default::default() },
        Command::DiscussContext { slug: s("topic"), content: s("context text") },
        Command::DiscussAddRound { slug: s("topic"), mode: s("explore"), content: s("round text") },
        Command::DiscussConclude { slug: s("topic"), content: s("conclusion"), hold: false },
        Command::DiscussPromote { slug: s("topic"), name: Some(s("demo")), last: false, fields: Default::default() },
        Command::DiscussLink { slug: s("topic"), change: s("demo") },
        Command::DiscussSeal { slug: s("topic"), change: s("demo"), last: true },
        Command::DiscussArchive { slug: s("topic") },
        Command::DiscussDiscard { slug: s("topic"), force: false },
        Command::ReviewAddRound { change: s("demo"), content: s("{\"findings\":[]}") },
        Command::ReviewShow { change: s("demo") },
        Command::ReviewStamp {
            change: s("demo"),
            accept: false,
            tool: Some(s("claude")),
            head_commit: Some(s("0123456789ab")),
            scope: scope.clone(),
            missing: vec![s("src/gone.rs")],
        },
        Command::ReviewDiscard { change: s("demo") },
        Command::VerifyAddRound { change: s("demo"), content: s("{\"findings\":[]}") },
        Command::VerifyShow { change: s("demo") },
        Command::VerifyStamp {
            change: s("demo"),
            accept: true,
            tool: None,
            head_commit: None,
            scope,
            missing: vec![],
        },
        Command::VerifyDiscard { change: s("demo") },
        Command::WorkflowConfigShow,
        Command::WorkflowConfigEdit {
            edit: WorkflowConfigEdit::Policy { key: s("tdd"), value: s("true") },
            dry_run: false,
        },
        Command::WorkflowConfigReplace { content: s("schema: spec-driven\n") },
        Command::ChangeLanded {
            name: s("demo"),
            commit: s("0123456789abcdef0123456789abcdef01234567"),
            branch: Some(s("speclink/demo")),
        },
        Command::ChangeFieldsEdit {
            name: s("demo"),
            set: BTreeMap::from([(s("ticket"), s("PROJ-1"))]),
            unset: vec![s("source")],
        },
        Command::DiscussFieldsEdit {
            slug: s("board-search"),
            set: BTreeMap::from([(s("owner"), s("alice"))]),
            unset: vec![],
        },
        Command::ClaimRelease { name: s("demo") },
        Command::LanguageReplace { content: s("# Language\n") },
        Command::DiscussRestore { slug: s("topic") },
        Command::DiscussSetCut { slug: s("topic"), cut: s("cut 3"), changes: vec![s("add-b"), s("add-c")] },
        Command::StampCarry {
            change: s("demo"),
            head_commit: s("0123456789ab"),
            stations: vec![
                StampVerdicts {
                    station: StationId::Review,
                    ticket_rounds: Some(1),
                    files: vec![
                        FileVerdict {
                            path: s("src/a.rs"),
                            status: CarryStatus::SameEdit,
                            hash: Some(s("cd34")),
                            recorded: Some(s("ab12")),
                        },
                        FileVerdict { path: s("src/gone.rs"), status: CarryStatus::Rechecked, hash: None, recorded: None },
                    ],
                },
                StampVerdicts { station: StationId::Verify, ticket_rounds: None, files: vec![] },
            ],
        },
    ]
}

/// The variant name as `Debug` prints it (`NewChange { .. }` → `NewChange`).
fn variant_name(cmd: &Command) -> String {
    format!("{cmd:?}").chars().take_while(|c| c.is_ascii_alphanumeric()).collect()
}

fn kebab(camel: &str) -> String {
    let mut out = String::new();
    for (i, c) in camel.chars().enumerate() {
        if c.is_ascii_uppercase() {
            if i > 0 {
                out.push('-');
            }
            out.push(c.to_ascii_lowercase());
        } else {
            out.push(c);
        }
    }
    out
}

fn is_camel_case(key: &str) -> bool {
    key.chars().next().is_some_and(|c| c.is_ascii_lowercase())
        && key.chars().all(|c| c.is_ascii_alphanumeric())
}

#[test]
fn every_variant_has_exactly_one_sample() {
    let mut seen: Vec<usize> = samples().iter().map(variant_index).collect();
    seen.sort_unstable();
    assert_eq!(seen, (0..VARIANT_COUNT).collect::<Vec<_>>());
}

#[test]
fn names_are_unique_kebab_case_of_the_variant() {
    let samples = samples();
    let mut names: Vec<&str> = samples.iter().map(Command::name).collect();
    for cmd in &samples {
        assert_eq!(cmd.name(), kebab(&variant_name(cmd)), "{cmd:?}");
    }
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), VARIANT_COUNT, "two commands share a name");
}

/// spec command-runtime「引擎提供全部命令名稱的清單」: the list holds each
/// command's name once and nothing else. A new command with no entry in the
/// list (or an entry with no command) fails here, naming the difference.
#[test]
fn the_name_list_is_every_command_name_once() {
    let samples = samples();
    let mut from_commands: Vec<&str> = samples.iter().map(Command::name).collect();
    from_commands.sort_unstable();
    let mut listed: Vec<&str> = COMMAND_NAMES.to_vec();
    listed.sort_unstable();

    let missing: Vec<&str> = from_commands.iter().filter(|name| !listed.contains(name)).copied().collect();
    let extra: Vec<&str> = listed.iter().filter(|name| !from_commands.contains(name)).copied().collect();
    assert!(missing.is_empty() && extra.is_empty(), "COMMAND_NAMES is missing {missing:?} and has extra {extra:?}");

    let mut unique = listed.clone();
    unique.dedup();
    assert_eq!(unique.len(), listed.len(), "COMMAND_NAMES holds a name twice: {listed:?}");
    assert_eq!(listed, from_commands);
    assert_eq!(COMMAND_NAMES.len(), VARIANT_COUNT);
}

#[test]
fn the_name_depends_only_on_the_kind() {
    let plain = Command::NewChange {
        name: s("a"),
        description: None,
        schema: None,
        agent: None,
        from_discussion: None,
        last: false,
        fields: Default::default(),
    };
    let with_schema = Command::NewChange {
        name: s("b"),
        description: None,
        schema: Some(s("spec-driven")),
        agent: None,
        from_discussion: None,
        last: false,
        fields: Default::default(),
    };
    assert_eq!(plain.name(), "new-change");
    assert_eq!(with_schema.name(), "new-change");
}

#[test]
fn params_are_objects_with_camel_case_keys() {
    for cmd in samples() {
        let params = cmd.params();
        let object = params.as_object().unwrap_or_else(|| panic!("{} params not an object", cmd.name()));
        for key in object.keys() {
            assert!(is_camel_case(key), "{}: key '{key}' is not camelCase", cmd.name());
        }
    }
}

#[test]
fn a_command_without_fields_is_an_empty_object() {
    for cmd in [Command::LanguageShow, Command::PlanStrict, Command::WorkflowConfigShow] {
        assert_eq!(cmd.params(), serde_json::json!({}), "{}", cmd.name());
    }
}

#[test]
fn archive_params_carry_the_carry_review_flag() {
    let cmd = Command::Archive {
        change: Some(s("demo")),
        skip_specs: false,
        no_validate: false,
        mark_tasks_complete: false,
        carry_review: true,
        carry_verify: false,
    };
    let params = cmd.params();
    assert_eq!(params["change"], "demo");
    assert_eq!(params["carryReview"], true);
}

#[test]
fn names_and_params_match_the_golden() {
    let entries: Vec<serde_json::Value> = samples()
        .iter()
        .map(|cmd| serde_json::json!({ "name": cmd.name(), "params": cmd.params() }))
        .collect();
    let actual = serde_json::to_string_pretty(&entries).unwrap() + "\n";
    crate::render_golden::assert_matches_golden("command-describe.json", &actual);
}

/// The params that carry free fields to write or remove. A host refuses the
/// keys it reserves by [`Command::written_field_keys`] (spec host-kit: 宿主保留的
/// 自由欄位鍵), so every kind with such a param answers there: a new command
/// that writes fields is checked once it is named in that method.
const FIELD_PARAMS: [&str; 3] = ["fields", "set", "unset"];

#[test]
fn every_command_that_carries_free_fields_names_their_keys() {
    for mut cmd in samples() {
        if let Some(fields) = cmd.creation_fields_mut() {
            fields.insert(s("walk"), s("1"));
        }
        let params = cmd.params();
        let carried: Vec<&serde_json::Value> = FIELD_PARAMS.iter().filter_map(|key| params.get(*key)).collect();
        let keys: std::collections::BTreeSet<String> = carried
            .iter()
            .flat_map(|value| match value {
                serde_json::Value::Object(set) => set.keys().cloned().collect::<Vec<_>>(),
                serde_json::Value::Array(unset) => unset.iter().map(|key| key.as_str().expect("a key").to_string()).collect(),
                other => panic!("{}: a field param is {other}", cmd.name()),
            })
            .collect();
        assert!(carried.is_empty() || !keys.is_empty(), "{}: give the sample a free field", cmd.name());
        let named: std::collections::BTreeSet<String> = cmd.written_field_keys().into_iter().map(s).collect();
        assert_eq!(named, keys, "{}", cmd.name());
    }
}

/// The nested workflow-config edit keeps camelCase keys too.
#[test]
fn workflow_config_edit_params_use_camel_case_inside() {
    let cmd = Command::WorkflowConfigEdit {
        edit: WorkflowConfigEdit::SubagentCell {
            station: SubagentStation::Review,
            tool: ToolName::parse("claude").unwrap(),
            model: s("opus"),
        },
        dry_run: true,
    };
    let params = cmd.params();
    assert_eq!(params["dryRun"], true);
    assert_eq!(
        params["edit"],
        serde_json::json!({ "subagentCell": { "station": "review", "tool": "claude", "model": "opus" } })
    );
    let list = Command::WorkflowConfigEdit {
        edit: WorkflowConfigEdit::ReviewList { list: ReviewList::Critical, body: s("rule") },
        dry_run: false,
    };
    assert_eq!(
        list.params()["edit"],
        serde_json::json!({ "reviewList": { "list": "critical", "body": "rule" } })
    );
}

// --- 引擎提供全部事件名稱的清單（cross-resource-events-and-event-names）---

/// Every event kind's position, matched with no wildcard arm: a new
/// `DomainEvent` kind does not compile here until it has a sample below.
fn event_index(event: &DomainEvent) -> usize {
    match event {
        DomainEvent::ChangeCreated { .. } => 0,
        DomainEvent::ArtifactCreated { .. } => 1,
        DomainEvent::TaskCompleted { .. } => 2,
        DomainEvent::TaskUncompleted { .. } => 3,
        DomainEvent::TaskMoved { .. } => 4,
        DomainEvent::ChangeClaimed { .. } => 5,
        DomainEvent::ChangeClaimReleased { .. } => 6,
        DomainEvent::ChangeMarkedInProgress { .. } => 7,
        DomainEvent::ChangeInProgressRemoved { .. } => 8,
        DomainEvent::ChangeDependsChanged { .. } => 9,
        DomainEvent::ChangeSchemaChanged { .. } => 10,
        DomainEvent::ChangeRanked { .. } => 11,
        DomainEvent::ChangeLanded { .. } => 12,
        DomainEvent::ChangeFieldsChanged { .. } => 13,
        DomainEvent::ChangeArchived { .. } => 14,
        DomainEvent::ChangeDiscarded { .. } => 15,
        DomainEvent::ReviewRoundAdded { .. } => 16,
        DomainEvent::ReviewStamped { .. } => 17,
        DomainEvent::ReviewDiscarded { .. } => 18,
        DomainEvent::VerifyRoundAdded { .. } => 19,
        DomainEvent::VerifyStamped { .. } => 20,
        DomainEvent::VerifyDiscarded { .. } => 21,
        DomainEvent::DiscussionCreated { .. } => 22,
        DomainEvent::DiscussionContextSet { .. } => 23,
        DomainEvent::DiscussionRoundAdded { .. } => 24,
        DomainEvent::DiscussionConcluded { .. } => 25,
        DomainEvent::DiscussionPromoted { .. } => 26,
        DomainEvent::DiscussionLinked { .. } => 27,
        DomainEvent::DiscussionSealed { .. } => 28,
        DomainEvent::DiscussionUnlinked { .. } => 29,
        DomainEvent::ChangeProvenanceChanged { .. } => 30,
        DomainEvent::DiscussionFieldsChanged { .. } => 31,
        DomainEvent::DiscussionArchived { .. } => 32,
        DomainEvent::DiscussionRestored { .. } => 33,
        DomainEvent::LanguageReplaced { .. } => 34,
        DomainEvent::WorkflowConfigChanged { .. } => 35,
        DomainEvent::DiscussionDiscarded { .. } => 36,
        DomainEvent::DiscussionCutSet { .. } => 37,
        DomainEvent::StampsCarried { .. } => 38,
    }
}

const EVENT_KIND_COUNT: usize = 39;

/// One event of every kind.
fn event_samples() -> Vec<DomainEvent> {
    let at = chrono::Utc::now();
    let (c, d) = (|| s("c"), || s("d"));
    vec![
        DomainEvent::ChangeCreated { change: c(), occurred_at: at },
        DomainEvent::ArtifactCreated { change: c(), artifact: s("proposal"), occurred_at: at },
        DomainEvent::TaskCompleted { change: c(), task_id: s("1"), touched_files: vec![], occurred_at: at },
        DomainEvent::TaskUncompleted { change: c(), task_id: s("1"), occurred_at: at },
        DomainEvent::TaskMoved { change: c(), occurred_at: at },
        DomainEvent::ChangeClaimed { change: c(), occurred_at: at },
        DomainEvent::ChangeClaimReleased { change: c(), occurred_at: at },
        DomainEvent::ChangeMarkedInProgress { change: c(), occurred_at: at },
        DomainEvent::ChangeInProgressRemoved { change: c(), occurred_at: at },
        DomainEvent::ChangeDependsChanged { change: c(), depends_on: vec![], occurred_at: at },
        DomainEvent::ChangeSchemaChanged { change: c(), schema: s("spec-driven"), occurred_at: at },
        DomainEvent::ChangeRanked { change: c(), occurred_at: at },
        DomainEvent::ChangeLanded { change: c(), commit: s("0123456"), branch: None, occurred_at: at },
        DomainEvent::ChangeFieldsChanged { change: c(), keys: vec![], occurred_at: at },
        DomainEvent::ChangeArchived { change: c(), dated_name: s("2026-11-23-c"), occurred_at: at },
        DomainEvent::ChangeDiscarded { change: c(), occurred_at: at },
        DomainEvent::ReviewRoundAdded { change: c(), round: 1, occurred_at: at },
        DomainEvent::ReviewStamped { change: c(), commit: None, occurred_at: at },
        DomainEvent::ReviewDiscarded { change: c(), occurred_at: at },
        DomainEvent::VerifyRoundAdded { change: c(), round: 1, occurred_at: at },
        DomainEvent::VerifyStamped { change: c(), commit: None, occurred_at: at },
        DomainEvent::VerifyDiscarded { change: c(), occurred_at: at },
        DomainEvent::DiscussionCreated { slug: d(), occurred_at: at },
        DomainEvent::DiscussionContextSet { slug: d(), occurred_at: at },
        DomainEvent::DiscussionRoundAdded { slug: d(), round: 1, occurred_at: at },
        DomainEvent::DiscussionConcluded { slug: d(), occurred_at: at },
        DomainEvent::DiscussionPromoted { slug: d(), change: c(), occurred_at: at },
        DomainEvent::DiscussionLinked { slug: d(), change: c(), occurred_at: at },
        DomainEvent::DiscussionSealed { slug: d(), change: c(), occurred_at: at },
        DomainEvent::DiscussionUnlinked { slug: d(), change: c(), occurred_at: at },
        DomainEvent::ChangeProvenanceChanged { change: c(), occurred_at: at },
        DomainEvent::DiscussionFieldsChanged { slug: d(), keys: vec![], occurred_at: at },
        DomainEvent::DiscussionArchived { slug: d(), occurred_at: at },
        DomainEvent::DiscussionRestored { slug: d(), occurred_at: at },
        DomainEvent::LanguageReplaced { occurred_at: at },
        DomainEvent::WorkflowConfigChanged { keys: vec![], occurred_at: at },
        DomainEvent::DiscussionDiscarded { slug: d(), occurred_at: at },
        DomainEvent::DiscussionCutSet { slug: d(), cut: s("cut 3"), occurred_at: at },
        DomainEvent::StampsCarried { change: c(), commit: s("0123456"), stations: vec![], occurred_at: at },
    ]
}

/// spec command-runtime「引擎提供全部事件名稱的清單」: the list holds each
/// event kind's name once and nothing else. A new kind with no entry in the
/// list fails here, naming it.
#[test]
fn the_event_name_list_is_every_event_kind_once() {
    let mut seen: Vec<usize> = event_samples().iter().map(event_index).collect();
    seen.sort_unstable();
    assert_eq!(seen, (0..EVENT_KIND_COUNT).collect::<Vec<_>>(), "one sample per kind");

    let mut from_events: Vec<&str> = event_samples().iter().map(DomainEvent::kind).collect();
    from_events.sort_unstable();
    let mut listed: Vec<&str> = EVENT_NAMES.to_vec();
    listed.sort_unstable();
    assert_eq!(listed, from_events, "EVENT_NAMES and the event kinds differ");
    listed.dedup();
    assert_eq!(listed.len(), 39, "39 names, none twice");
    for name in [
        "change-created",
        "task-completed",
        "review-stamped",
        "stamps-carried",
        "discussion-promoted",
        "workflow-config-changed",
        "discussion-unlinked",
        "change-provenance-changed",
    ] {
        assert!(EVENT_NAMES.contains(&name), "{name} is missing");
    }
}
