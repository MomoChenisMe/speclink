//! The host kit (spec host-kit): one kit for every user, an identity and a
//! scope on every call, a hook that can refuse before anything is written and
//! a hook that only watches after the commit. Every scenario of the six
//! requirements runs here on the in-memory store port, wrapped in the shared
//! recorder that keeps the calls the store receives.

use speclink_core::command::{Command, CommandError, CommandOutcome, ErrorCode, ListOutcome};
use speclink_core::config::WorkflowConfigEdit;
use speclink_core::model::ChangeMeta;
use speclink_core::station::{StationProgress, StationStatus};
use speclink_host::kit::{
    AfterCommit, BeforeCommand, Caller, Decision, Hooks, HostKit, Identity, NotARead, Reader,
};
use speclink_host::port_exec::{self, ExecError};
use speclink_host::read_only;
use speclink_core::fields::Fields;
use speclink_store_port::{DocKey, KeyPrefix, MemoryStorePort, PortError, ScopeId, StorePort, Version};
use std::collections::BTreeSet;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

mod common;
use common::{fields, show, shown};

const META: &str = "schema: spec-driven\n";
const DONE_TASKS: &str = "## 1. Section\n\n- [x] 1.1 first task\n";
const OPEN_TASKS: &str = "## 1. Section\n\n- [ ] 1.1 first task\n";
const CONFIG: &str = "schema: spec-driven\naudit: false\n";

// --- the store ---

fn scope_of(id: &str) -> ScopeId {
    ScopeId::new(id).unwrap()
}

fn key(text: &str) -> DocKey {
    DocKey::new(text).unwrap()
}

/// A store with one change `demo` in scope `s1`.
fn demo_store(tasks: &str) -> MemoryStorePort {
    let port = MemoryStorePort::new();
    common::write_in(
        &port,
        &scope_of("s1"),
        &[("changes/demo/.meta.yaml", META), ("changes/demo/tasks.md", tasks), ("config.yaml", CONFIG)],
    );
    port
}

fn store_with_demo(tasks: &str) -> Arc<MemoryStorePort> {
    Arc::new(demo_store(tasks))
}

/// The demo store behind a recorder that counts every call it receives.
fn recorded(port: MemoryStorePort) -> Arc<common::Recorder> {
    Arc::new(common::Recorder::new(port))
}

fn content_of(port: &dyn StorePort, scope: &ScopeId, k: &str) -> Option<String> {
    port.read(scope, &[key(k)]).unwrap().remove(0).map(|doc| doc.content)
}

fn created_by(port: &dyn StorePort, scope: &ScopeId, change: &str) -> Option<String> {
    let meta = content_of(port, scope, &format!("changes/{change}/.meta.yaml")).expect("the change's meta");
    ChangeMeta::from_text(Some(&meta)).expect("meta parses").created_by
}

// --- callers and commands ---

fn caller(id: &str, display_name: &str, scope: &str) -> Caller {
    Caller { identity: Identity::new(id, display_name).unwrap(), scope: scope_of(scope) }
}

fn alice() -> Caller {
    caller("u_1", "Alice", "s1")
}

fn new_change(name: &str) -> Command {
    Command::NewChange {
        name: name.to_string(),
        description: None,
        schema: None,
        agent: None,
        from_discussion: None,
        last: false,
        fields: Default::default(),
    }
}

fn list_changes() -> Command {
    Command::List { sort: "name".to_string(), specs: false, changes: false, worktrees: Default::default(), detail: false, archived: false }
}

fn archive(carry_review: bool) -> Command {
    Command::Archive {
        change: Some("demo".to_string()),
        skip_specs: true,
        no_validate: true,
        mark_tasks_complete: false,
        carry_review,
        carry_verify: false,
    }
}

fn task_done(change: &str) -> Command {
    Command::TaskDone {
        task_id: "1".to_string(),
        change: Some(change.to_string()),
        touched_files: Some(vec!["src/app.rs".to_string()]),
        head_commit: None,
    }
}

fn set_policy(key: &str, value: &str) -> Command {
    Command::WorkflowConfigEdit {
        edit: WorkflowConfigEdit::Policy { key: key.to_string(), value: value.to_string() },
        dry_run: false,
    }
}

fn names(outcome: &CommandOutcome) -> Vec<String> {
    match outcome {
        CommandOutcome::List(ListOutcome::Sections { changes, .. }) => {
            changes.as_ref().map(|c| c.iter().map(|entry| entry.name.clone()).collect()).unwrap_or_default()
        }
        other => panic!("expected a list outcome, got {other:?}"),
    }
}

fn refused(err: ExecError) -> String {
    match err {
        ExecError::Command(e) => {
            assert_eq!(e.code, ErrorCode::Refused, "{}", e.message);
            e.message
        }
        other => panic!("expected a refused command, got {other:?}"),
    }
}

// --- hooks that record what they saw ---

/// What one `before_command` call received.
#[derive(Debug, Clone)]
struct Asked {
    id: String,
    scope: String,
    command: String,
    params: serde_json::Value,
    changed_keys: Option<Vec<String>>,
}

type AskLog = Arc<Mutex<Vec<Asked>>>;

/// A `before_command` hook that records each call and answers with `decide`.
fn before(log: &AskLog, decide: impl Fn(&BeforeCommand) -> Decision + Send + Sync + 'static) -> Hooks {
    before_reading(log, move |info, _| decide(info))
}

/// [`before`] for a hook that uses the reader.
fn before_reading(
    log: &AskLog,
    decide: impl Fn(&BeforeCommand, &Reader<'_>) -> Decision + Send + Sync + 'static,
) -> Hooks {
    let log = log.clone();
    Hooks {
        before_command: Some(Box::new(move |info: &BeforeCommand, reader: &Reader<'_>| {
            log.lock().unwrap().push(Asked {
                id: info.caller.identity.id().to_string(),
                scope: info.caller.scope.as_str().to_string(),
                command: info.command.to_string(),
                params: info.params.clone(),
                changed_keys: info.changed_keys.clone(),
            });
            decide(info, reader)
        })),
        after_commit: None,
    }
}

/// What one `after_commit` call received.
#[derive(Debug, Clone)]
struct Watched {
    command: String,
    scope_version: u64,
    events: Vec<(String, serde_json::Value)>,
}

type WatchLog = Arc<Mutex<Vec<Watched>>>;

fn after(log: &WatchLog) -> Hooks {
    let log = log.clone();
    Hooks {
        before_command: None,
        after_commit: Some(Box::new(move |info: &AfterCommit| {
            log.lock().unwrap().push(Watched {
                command: info.command.to_string(),
                scope_version: info.scope_version.get(),
                events: info.events.iter().map(|e| (e.name().to_string(), e.payload().clone())).collect(),
            });
        })),
    }
}

// --- 宿主套件以儲存接口與選填的掛鉤建立 ---

#[test]
fn without_hooks_the_kit_gives_what_a_direct_execution_gives() {
    let port = Arc::new(MemoryStorePort::new());
    let kit = HostKit::new(port.clone(), Hooks::default());
    let direct = scope_of("direct");
    let ctx = {
        let mut ctx = common::host_ctx();
        ctx.actor = speclink_host::context::Actor::Identified {
            display: "Alice".to_string(),
            source: speclink_host::context::ActorSource::Explicit,
        };
        ctx
    };

    for cmd in [new_change("demo"), list_changes()] {
        let through_kit = kit.run(&alice(), cmd.clone()).expect("kit run");
        let straight = port_exec::execute(port.as_ref(), &direct, &ctx, cmd).expect("direct run");
        assert_eq!(format!("{:?}", through_kit.outcome), format!("{:?}", straight.outcome));
        let kinds = |events: &[speclink_core::command::DomainEvent]| events.iter().map(|e| e.kind()).collect::<Vec<_>>();
        assert_eq!(kinds(&through_kit.events), kinds(&straight.events));
        assert_eq!(through_kit.scope_version, straight.scope_version);
    }
}

#[test]
fn two_users_in_two_scopes_do_not_mix() {
    let port = Arc::new(MemoryStorePort::new());
    let kit = HostKit::new(port.clone(), Hooks::default());
    let ko = caller("u_ko", "甲", "s1");
    let otsu = caller("u_otsu", "乙", "s2");

    kit.run(&ko, new_change("alpha")).expect("alpha");
    kit.run(&otsu, new_change("beta")).expect("beta");

    assert_eq!(names(&kit.run(&ko, list_changes()).unwrap().outcome), ["alpha"]);
    assert_eq!(names(&kit.run(&otsu, list_changes()).unwrap().outcome), ["beta"]);
    assert_eq!(created_by(port.as_ref(), &scope_of("s1"), "alpha").as_deref(), Some("甲"));
    assert_eq!(created_by(port.as_ref(), &scope_of("s2"), "beta").as_deref(), Some("乙"));
}

// --- 每次呼叫由宿主給身分與範圍 ---

#[test]
fn the_id_and_the_display_name_each_go_their_way() {
    let recorder = recorded(MemoryStorePort::new());
    let kit = HostKit::new(recorder.clone(), Hooks::default());

    kit.run(&caller("u_42", "Alice <alice@example.com>", "s1"), new_change("demo")).expect("new change");

    let commits = recorder.calls().commits;
    assert_eq!(commits.len(), 1);
    let actor = commits[0].actor();
    assert_eq!((actor.id(), actor.display_name()), ("u_42", "Alice <alice@example.com>"));
    assert_eq!(commits[0].command(), "new-change");
    assert_eq!(
        created_by(&recorder.inner, &scope_of("s1"), "demo").as_deref(),
        Some("Alice <alice@example.com>")
    );
}

#[test]
fn an_empty_or_blank_identity_is_refused_before_anything_runs() {
    let recorder = recorded(MemoryStorePort::new());
    let _kit = HostKit::new(recorder.clone(), Hooks::default());

    for (id, display_name, field) in
        [("", "Alice", "id"), ("  ", "Alice", "id"), ("u_1", "", "display name"), ("u_1", " \t", "display name")]
    {
        let err = Identity::new(id, display_name).expect_err("an invalid identity");
        assert_eq!(err.field(), field, "{id:?} / {display_name:?}");
        assert!(err.to_string().contains(field), "{err}");
    }
    assert!(recorder.calls().is_empty(), "the store received no call");
}

#[test]
fn two_people_with_one_name_are_not_one_owner() {
    // 「同名的兩個人不是同一個擁有者」
    let recorder = recorded(demo_store(OPEN_TASKS));
    let kit = HostKit::new(recorder.clone(), Hooks::default());
    let claim = || Command::Claim { name: "demo".to_string() };

    kit.run(&caller("u_1", "Alice", "s1"), claim()).expect("the first claim");
    let meta = content_of(&recorder.inner, &scope_of("s1"), "changes/demo/.meta.yaml").unwrap();
    assert!(meta.contains("claimed_by: Alice\n") && meta.contains("claimed_by_id: u_1\n"), "{meta}");
    let commits = recorder.calls().commits.len();

    match kit.run(&caller("u_2", "Alice", "s1"), claim()) {
        Err(ExecError::Command(e)) => {
            assert_eq!(e.code, ErrorCode::Refused);
            assert!(e.message.contains("Alice"), "{}", e.message);
        }
        other => panic!("expected a refused claim, got {other:?}"),
    }
    kit.run(&caller("u_1", "Alice Chen", "s1"), claim()).expect("the holder under a new name");

    assert_eq!(recorder.calls().commits.len(), commits, "neither later call committed");
    let after = content_of(&recorder.inner, &scope_of("s1"), "changes/demo/.meta.yaml").unwrap();
    assert_eq!(after, meta, "claimed_by stays Alice");
}

#[test]
fn the_process_git_identity_does_not_stamp() {
    // The test process runs inside this repository, where git may have a
    // user.name; the kit reads no checkout, so the stamp is the caller's.
    let port = Arc::new(MemoryStorePort::new());
    let kit = HostKit::new(port.clone(), Hooks::default());
    kit.run(&caller("u_bob", "Bob", "s1"), new_change("demo")).expect("new change");
    assert_eq!(created_by(port.as_ref(), &scope_of("s1"), "demo").as_deref(), Some("Bob"));
}

// --- 執行前掛鉤可以拒絕命令 ---

#[test]
fn refusing_an_archive_gives_the_reason_and_touches_nothing() {
    let recorder = recorded(demo_store(DONE_TASKS));
    let log = AskLog::default();
    let hooks = before(&log, |info| match info.command {
        "archive" => Decision::Deny { reason: "程式碼還沒合併".to_string() },
        _ => Decision::Allow,
    });
    let kit = HostKit::new(recorder.clone(), hooks);

    let err = kit.run(&alice(), archive(false)).expect_err("refused");

    assert_eq!(refused(err), "程式碼還沒合併");
    assert!(recorder.calls().is_empty(), "no list, no read, no commit");
    assert_eq!(names(&kit.run(&alice(), list_changes()).unwrap().outcome), ["demo"], "still active");
}

#[test]
fn an_empty_reason_gets_the_fixed_text() {
    let log = AskLog::default();
    let kit = HostKit::new(
        Arc::new(MemoryStorePort::new()),
        before(&log, |_| Decision::Deny { reason: String::new() }),
    );
    assert_eq!(refused(kit.run(&alice(), list_changes()).unwrap_err()), "refused by host");
}

#[test]
fn the_hook_sees_the_flags_in_the_params() {
    let log = AskLog::default();
    let kit = HostKit::new(store_with_demo(DONE_TASKS), before(&log, |_| Decision::Deny { reason: "no".into() }));

    let _ = kit.run(&alice(), archive(true));

    let asked = log.lock().unwrap().clone();
    assert_eq!(asked.len(), 1);
    assert_eq!((asked[0].id.as_str(), asked[0].scope.as_str()), ("u_1", "s1"));
    assert_eq!(asked[0].command, "archive");
    assert_eq!(asked[0].params["change"], "demo");
    assert_eq!(asked[0].params["carryReview"], true);
    assert_eq!(asked[0].changed_keys, None, "only workflow-config writes carry changed keys");
}

#[test]
fn allowing_runs_as_usual_and_asks_exactly_once() {
    let log = AskLog::default();
    let with_hook = HostKit::new(Arc::new(MemoryStorePort::new()), before(&log, |_| Decision::Allow));
    let without = HostKit::new(Arc::new(MemoryStorePort::new()), Hooks::default());

    let a = with_hook.run(&alice(), new_change("demo")).expect("allowed");
    let b = without.run(&alice(), new_change("demo")).expect("no hook");

    assert_eq!(format!("{:?}", a.outcome), format!("{:?}", b.outcome));
    assert_eq!(a.scope_version, b.scope_version);
    assert_eq!(log.lock().unwrap().len(), 1);
}

#[test]
fn a_query_is_asked_too() {
    let log = AskLog::default();
    let recorder = recorded(demo_store(OPEN_TASKS));
    let kit = HostKit::new(
        recorder.clone(),
        before(&log, |info| {
            if info.command == "list" { Decision::Deny { reason: "no listing".into() } } else { Decision::Allow }
        }),
    );
    assert_eq!(refused(kit.run(&alice(), list_changes()).unwrap_err()), "no listing");
    assert!(recorder.calls().is_empty(), "no data was read");
}

// --- 流程設定的寫入在提交前帶著變動的鍵詢問掛鉤 ---

/// "A change of tdd is allowed for u_admin only."
fn tdd_admins_only(log: &AskLog) -> Hooks {
    before(log, |info| {
        let touches_tdd = info.changed_keys.as_ref().is_some_and(|keys| keys.iter().any(|k| k == "tdd"));
        if touches_tdd && info.caller.identity.id() != "u_admin" {
            Decision::Deny { reason: "only admins change tdd".into() }
        } else {
            Decision::Allow
        }
    })
}

#[test]
fn only_the_named_user_changes_a_policy_key() {
    let port = store_with_demo(OPEN_TASKS);
    let log = AskLog::default();
    let kit = HostKit::new(port.clone(), tdd_admins_only(&log));

    let err = kit.run(&caller("u_42", "User", "s1"), set_policy("tdd", "true")).expect_err("refused");

    assert_eq!(refused(err), "only admins change tdd");
    let asked = log.lock().unwrap().clone();
    assert_eq!(asked.len(), 1);
    assert_eq!(asked[0].command, "workflow-config-edit");
    assert_eq!(asked[0].changed_keys.as_deref(), Some(&["tdd".to_string()][..]));
    assert_eq!(content_of(port.as_ref(), &scope_of("s1"), "config.yaml").as_deref(), Some(CONFIG));

    kit.run(&caller("u_admin", "Admin", "s1"), set_policy("tdd", "true")).expect("the admin may");
}

#[test]
fn a_context_edit_is_not_held_by_the_policy_rule() {
    let port = store_with_demo(OPEN_TASKS);
    let log = AskLog::default();
    let kit = HostKit::new(port.clone(), tdd_admins_only(&log));

    let edit = Command::WorkflowConfigEdit {
        edit: WorkflowConfigEdit::Context("A new project context.".to_string()),
        dry_run: false,
    };
    kit.run(&caller("u_42", "User", "s1"), edit).expect("written");

    assert_eq!(log.lock().unwrap()[0].changed_keys.as_deref(), Some(&["context".to_string()][..]));
    let config = content_of(port.as_ref(), &scope_of("s1"), "config.yaml").unwrap();
    assert!(config.contains("A new project context."), "{config}");
}

#[test]
fn a_whole_replace_lists_its_changed_keys() {
    let log = AskLog::default();
    let kit = HostKit::new(store_with_demo(OPEN_TASKS), before(&log, |_| Decision::Allow));

    kit.run(&alice(), Command::WorkflowConfigReplace { content: "schema: spec-driven\naudit: true\n".to_string() })
        .expect("replaced");

    let asked = log.lock().unwrap().clone();
    assert_eq!(asked[0].command, "workflow-config-replace");
    assert_eq!(asked[0].changed_keys.as_deref(), Some(&["audit".to_string()][..]));
}

#[test]
fn a_dry_run_and_a_failed_write_are_asked_once_too() {
    let log = AskLog::default();
    let kit = HostKit::new(store_with_demo(OPEN_TASKS), before(&log, |_| Decision::Allow));

    let dry = Command::WorkflowConfigEdit {
        edit: WorkflowConfigEdit::Policy { key: "tdd".into(), value: "true".into() },
        dry_run: true,
    };
    kit.run(&alice(), dry).expect("dry run");
    let _ = kit.run(&alice(), set_policy("no-such-key", "true")).expect_err("an unknown key");

    let asked = log.lock().unwrap().clone();
    assert_eq!(asked.len(), 2, "{asked:?}");
    assert_eq!(asked[0].changed_keys.as_deref(), Some(&["tdd".to_string()][..]));
    assert_eq!(asked[1].changed_keys.as_deref(), Some(&[][..]), "a write that fails changes no key");
}

#[test]
fn a_write_whose_ground_moved_after_the_approval_is_a_conflict() {
    let port = store_with_demo(OPEN_TASKS);
    let other = port.clone();
    let log = AskLog::default();
    // The hook runs after the command read the config and before the commit:
    // another caller writes the config in that gap.
    let kit = HostKit::new(
        port.clone(),
        before(&log, move |_| {
            common::write_in(other.as_ref(), &scope_of("s1"), &[("config.yaml", "schema: spec-driven\nlocale: ja\n")]);
            Decision::Allow
        }),
    );

    let err = kit.run(&alice(), set_policy("tdd", "true")).expect_err("conflict");

    assert!(matches!(err, ExecError::Store(PortError::Conflict { .. })), "{err:?}");
    assert_eq!(
        content_of(port.as_ref(), &scope_of("s1"), "config.yaml").as_deref(),
        Some("schema: spec-driven\nlocale: ja\n")
    );
}

// --- 提交後掛鉤只能旁觀 ---

#[test]
fn after_a_commit_the_hook_gets_the_events() {
    let port = store_with_demo(OPEN_TASKS);
    let before_version = common::scope_version_in(port.as_ref(), &scope_of("s1"));
    let log = WatchLog::default();
    let kit = HostKit::new(port.clone(), after(&log));

    let done = kit.run(&alice(), task_done("demo")).expect("task done");

    let watched = log.lock().unwrap().clone();
    assert_eq!(watched.len(), 1);
    assert_eq!(watched[0].command, "task-done");
    assert!(watched[0].scope_version > before_version);
    assert_eq!(Some(watched[0].scope_version), done.scope_version.map(Version::get));
    assert_eq!(watched[0].events.len(), 1);
    assert_eq!(watched[0].events[0].0, "task-completed");
    assert_eq!(watched[0].events[0].1["change"], "demo");
}

#[test]
fn a_workflow_config_write_reaches_the_store_and_the_hook_with_its_keys() {
    // Spec scenario「宿主在提交與提交後掛鉤收到事件」。
    let recorder = recorded(demo_store(OPEN_TASKS));
    let log = WatchLog::default();
    let kit = HostKit::new(recorder.clone(), after(&log));

    kit.run(&alice(), set_policy("audit", "true")).expect("written");

    let expected = vec![("workflow-config-changed".to_string(), serde_json::json!({ "keys": ["audit"] }))];
    let committed: Vec<(String, serde_json::Value)> = recorder
        .calls()
        .commits
        .iter()
        .flat_map(|commit| commit.events().iter().map(|e| (e.name().to_string(), e.payload().clone())))
        .collect();
    assert_eq!(committed, expected, "the store's commit gets the event");
    let watched = log.lock().unwrap().clone();
    assert_eq!(watched.len(), 1);
    assert_eq!(watched[0].command, "workflow-config-edit");
    assert_eq!(watched[0].events, expected, "the hook after the commit gets the same event");
}

#[test]
fn a_query_does_not_trigger_it() {
    let log = WatchLog::default();
    let kit = HostKit::new(store_with_demo(OPEN_TASKS), after(&log));
    kit.run(&alice(), list_changes()).expect("list");
    assert!(log.lock().unwrap().is_empty());
}

#[test]
fn a_failed_commit_does_not_trigger_it() {
    // Another writer changes the tasks after the command read them.
    let recorder = Arc::new(common::Recorder::new(demo_store(OPEN_TASKS)).before_first_commit(|store| {
        common::write_in(store, &scope_of("s1"), &[("changes/demo/tasks.md", "## 1. Section\n\n- [ ] 1.1 changed\n")]);
    }));
    let log = WatchLog::default();
    let kit = HostKit::new(recorder.clone(), after(&log));

    let err = kit.run(&alice(), task_done("demo")).expect_err("conflict");

    assert!(matches!(err, ExecError::Store(PortError::Conflict { .. })), "{err:?}");
    assert!(log.lock().unwrap().is_empty());
}

#[test]
fn a_refused_command_does_not_trigger_it() {
    let watched = WatchLog::default();
    let mut hooks = after(&watched);
    hooks.before_command = Some(Box::new(|_: &BeforeCommand, _: &Reader<'_>| Decision::Deny { reason: "no".into() }));
    let kit = HostKit::new(store_with_demo(OPEN_TASKS), hooks);
    let _ = kit.run(&alice(), task_done("demo")).expect_err("refused");
    assert!(watched.lock().unwrap().is_empty());
}

#[test]
fn a_failing_hook_changes_nothing() {
    let port = Arc::new(MemoryStorePort::new());
    let calls = Arc::new(AtomicUsize::new(0));
    let seen = calls.clone();
    let kit = HostKit::new(
        port.clone(),
        Hooks {
            before_command: None,
            after_commit: Some(Box::new(move |_: &AfterCommit| {
                seen.fetch_add(1, Ordering::SeqCst);
                panic!("the notifier is down");
            })),
        },
    );
    let calm = HostKit::new(Arc::new(MemoryStorePort::new()), Hooks::default());

    let done = kit.run(&alice(), new_change("demo")).expect("the call succeeds");
    let same = calm.run(&alice(), new_change("demo")).expect("no hook");

    assert_eq!(calls.load(Ordering::SeqCst), 1, "the hook was called");
    assert_eq!(format!("{:?}", done.outcome), format!("{:?}", same.outcome));
    assert_eq!(done.scope_version, same.scope_version);
    assert!(content_of(port.as_ref(), &scope_of("s1"), "changes/demo/.meta.yaml").is_some());
}

// --- 放行封存時附上宿主的欄位 ---

/// A store with change `demo`, its tasks `tasks` and these lines of free fields.
fn demo_with_fields(tasks: &str, block: &str) -> MemoryStorePort {
    let port = demo_store(tasks);
    common::write_in(&port, &scope_of("s1"), &[("changes/demo/.meta.yaml", &format!("{META}{block}"))]);
    port
}

/// A hook that allows every command and gives `given` with each allow.
fn allowing_with(log: &AskLog, given: Fields) -> Hooks {
    before(log, move |_| Decision::AllowWith { fields: given.clone() })
}

fn list_archived() -> Command {
    Command::List { sort: "name".to_string(), specs: false, changes: false, worktrees: Default::default(), detail: false, archived: true }
}

/// The free fields of the archived change `name`, as the archived list gives them.
fn archived_fields(kit: &HostKit, name: &str) -> Fields {
    match kit.run(&alice(), list_archived()).expect("the archived list").outcome {
        CommandOutcome::List(ListOutcome::Archived(items)) => {
            items.into_iter().find(|item| item.name == name).unwrap_or_else(|| panic!("'{name}' is archived")).fields
        }
        other => panic!("expected the archived list, got {other:?}"),
    }
}

fn meta_fields(port: &dyn StorePort, change: &str) -> Fields {
    let meta = content_of(port, &scope_of("s1"), &format!("changes/{change}/.meta.yaml")).expect("the change's meta");
    ChangeMeta::from_text(Some(&meta)).expect("meta parses").fields
}

#[test]
fn an_allowed_archive_writes_the_hooks_fields_over_the_same_keys() {
    // Scenario「蓋過同名的鍵並保留其他鍵」，加上「放行封存並記下依據」的讀回。
    let block = "fields:\n  archive-reason: \"舊的原因\"\n  ticket: \"PROJ-1\"\n";
    let port = Arc::new(demo_with_fields(DONE_TASKS, block));
    let log = AskLog::default();
    let given = fields(&[("archive-reason", "程式碼在另一個 repo"), ("host.archive-basis", "fingerprint")]);
    let kit = HostKit::new(port.clone(), allowing_with(&log, given));

    kit.run(&alice(), archive(false)).expect("archived");

    assert_eq!(
        archived_fields(&kit, "demo"),
        fields(&[("archive-reason", "程式碼在另一個 repo"), ("host.archive-basis", "fingerprint"), ("ticket", "PROJ-1")])
    );
    // 掛鉤收到的參數不含這組欄位：那是它自己的回答。
    let asked = log.lock().unwrap().clone();
    assert_eq!(asked[0].command, "archive");
    assert!(asked[0].params.get("fields").is_none(), "{}", asked[0].params);
}

#[test]
fn an_allow_without_fields_archives_what_an_archive_wrote_before() {
    // Example 第一列：沒有欄位時，已封存的 metadata 與沒有掛鉤時相同（封存時戳除外）。
    let archived_meta = |hooks: Hooks| {
        let port = Arc::new(demo_store(DONE_TASKS));
        HostKit::new(port.clone(), hooks).run(&alice(), archive(false)).expect("archived");
        let listed = port.list(&scope_of("s1"), &KeyPrefix::new("archive/changes/").unwrap()).expect("listed");
        let key = listed
            .entries
            .into_iter()
            .map(|entry| entry.key.as_str().to_string())
            .find(|key| key.ends_with("-demo/.meta.yaml"))
            .expect("demo is in the archive");
        let meta = content_of(port.as_ref(), &scope_of("s1"), &key).expect("the archived meta");
        meta.lines().filter(|line| !line.starts_with("archived_at: ")).collect::<Vec<_>>().join("\n")
    };
    let log = AskLog::default();
    assert_eq!(archived_meta(allowing_with(&log, Fields::new())), archived_meta(Hooks::default()));
}

#[test]
fn every_other_command_ignores_the_fields_of_an_allow() {
    // Scenario「其他命令忽略欄位」：建立一個變更、再列出變更。流程設定的寫入走另一條
    // 詢問流程，帶著欄位的放行照樣讓它寫入。
    let port = Arc::new(MemoryStorePort::new());
    common::write_in(port.as_ref(), &scope_of("s1"), &[("config.yaml", CONFIG)]);
    let log = AskLog::default();
    let kit = HostKit::new(port.clone(), allowing_with(&log, fields(&[("host.seen", "1")])));

    kit.run(&alice(), new_change("add-x")).expect("created");
    kit.run(&alice(), list_changes()).expect("listed");
    kit.run(&alice(), set_policy("audit", "true")).expect("written");

    assert_eq!(meta_fields(port.as_ref(), "add-x"), Fields::new());
}

#[test]
fn a_field_edit_and_a_list_ignore_the_fields_of_an_allow() {
    // Example「各種放行回答對封存的效果」的最後兩列，用表格的值。
    let recorder = recorded(demo_store(OPEN_TASKS));
    let log = AskLog::default();
    let kit = HostKit::new(recorder.clone(), allowing_with(&log, fields(&[("host.archive-basis", "commit")])));
    let set = Command::ChangeFieldsEdit { name: "demo".to_string(), set: fields(&[("team", "web")]), unset: Vec::new() };
    kit.run(&alice(), set).expect("change field set runs as usual");
    assert_eq!(meta_fields(&recorder.inner, "demo"), fields(&[("team", "web")]), "the allow's fields were not written");

    let recorder = recorded(demo_store(OPEN_TASKS));
    let kit = HostKit::new(recorder.clone(), allowing_with(&log, fields(&[("x", "y")])));
    assert_eq!(names(&kit.run(&alice(), list_changes()).expect("listed as usual").outcome), ["demo"]);
    assert!(recorder.calls().commits.is_empty(), "nothing written");
}

/// Runs the archive of `demo` on a store whose change holds `block`, with a
/// hook that allows and gives `given`; nothing may be committed and the after
/// hook may not be called. The failure comes back for its code and message.
fn refused_archive(case: &str, block: &str, given: Fields) -> CommandError {
    let recorder = recorded(demo_with_fields(DONE_TASKS, block));
    let watched = WatchLog::default();
    let mut hooks = after(&watched);
    let ask = AskLog::default();
    hooks.before_command = allowing_with(&ask, given).before_command;
    let kit = HostKit::new(recorder.clone(), hooks);

    let failure = match kit.run(&alice(), archive(false)) {
        Err(ExecError::Command(e)) => e,
        other => panic!("{case}: expected a command failure, got {other:?}"),
    };
    assert!(recorder.calls().commits.is_empty(), "{case}: no commit");
    assert!(watched.lock().unwrap().is_empty(), "{case}: the after hook was not called");
    assert_eq!(names(&kit.run(&alice(), list_changes()).unwrap().outcome), ["demo"], "{case}: still active");
    failure
}

#[test]
fn fields_outside_the_rules_end_the_archive_as_the_hosts_defect() {
    // Scenario「欄位不合規則時不封存」與 Example 裡欄位自己不合規則的三列。
    let thirty_three: Fields = (0..33).map(|i| (format!("k{i:02}"), "v".to_string())).collect();
    let cases = [
        ("a key outside the rule", fields(&[("Bad Key", "x")])),
        ("a value with a newline", fields(&[("host.archive-basis", "a\nb")])),
        ("33 keys of their own", thirty_three),
    ];
    for (case, given) in cases {
        let failure = refused_archive(case, "", given);
        assert_eq!(failure.code, ErrorCode::Error, "{case}: {}", failure.message);
        assert!(failure.message.starts_with("beforeCommand: fields: "), "{case}: {}", failure.message);
    }
}

#[test]
fn a_change_that_cannot_take_the_fields_refuses_the_archive() {
    // Scenario「變更容不下欄位時拒絕」與 Example 的兩列：欄位合規則，錯在變更現在的狀態。
    let thirty_two: String = (0..32).map(|i| format!("  k{i:02}: \"v\"\n")).collect();
    let cases = [
        ("32 keys in the change and one more", format!("fields:\n{thirty_two}"), "at most 32"),
        ("a block the read skips part of", "fields:\n  nested:\n    a: b\n".to_string(), "cannot rewrite"),
    ];
    for (case, block, why) in cases {
        let failure = refused_archive(case, &block, fields(&[("host.archive-basis", "commit")]));
        assert_eq!(failure.code, ErrorCode::Refused, "{case}: {}", failure.message);
        assert!(failure.message.contains("'demo'"), "{case}: names the change: {}", failure.message);
        assert!(failure.message.contains("the host adds"), "{case}: says where the fields come from: {}", failure.message);
        assert!(failure.message.contains(why), "{case}: says what to clear: {}", failure.message);
        assert!(!failure.message.starts_with("beforeCommand"), "{case}: not the hook's defect: {}", failure.message);
    }
}

#[test]
fn an_engine_refusal_ends_the_archive_and_the_fields_are_not_written() {
    // Scenario「引擎的守門拒絕時欄位沒有寫入」：還有未完成的任務。
    let recorder = recorded(demo_store(OPEN_TASKS));
    let log = AskLog::default();
    let kit = HostKit::new(recorder.clone(), allowing_with(&log, fields(&[("host.archive-basis", "commit")])));

    let message = refused(kit.run(&alice(), archive(false)).expect_err("tasks are open"));

    assert!(message.contains("0/1 tasks complete"), "the engine's own refusal: {message}");
    assert!(recorder.calls().commits.is_empty());
    assert_eq!(meta_fields(&recorder.inner, "demo"), Fields::new());
}

// --- 宿主套件的失敗分成命令層與儲存層 ---

#[test]
fn an_unknown_change_is_a_command_failure() {
    let recorder = recorded(demo_store(OPEN_TASKS));
    let kit = HostKit::new(recorder.clone(), Hooks::default());
    match kit.run(&alice(), task_done("nonexistent")) {
        Err(ExecError::Command(e)) => assert_eq!(e.code, ErrorCode::NotFound),
        other => panic!("expected a command not_found, got {other:?}"),
    }
    assert!(recorder.calls().commits.is_empty());
}

// --- design 的開放問題 ---

#[test]
fn task_done_without_touched_files_is_a_clear_result() {
    // No workspace and no "files changed" list: the Engine's probe of a local
    // workspace has nothing to probe. The call must end as a clear success or
    // a clear error, never a panic.
    let port = store_with_demo(OPEN_TASKS);
    let log = AskLog::default();
    let kit = HostKit::new(port.clone(), before(&log, |_| Decision::Allow));
    let cmd = Command::TaskDone {
        task_id: "1".to_string(),
        change: Some("demo".to_string()),
        touched_files: None,
        head_commit: None,
    };

    let done = kit.run(&alice(), cmd).expect("task done succeeds");

    assert_eq!(log.lock().unwrap()[0].params["touchedFiles"], serde_json::Value::Null, "the params as sent");

    match &done.outcome {
        CommandOutcome::TaskDone(flip) => assert!(flip.touched_files.is_empty(), "{:?}", flip.touched_files),
        other => panic!("expected a task-done outcome, got {other:?}"),
    }
    let tasks = content_of(port.as_ref(), &scope_of("s1"), "changes/demo/tasks.md").unwrap();
    assert!(tasks.contains("- [x] 1.1"), "{tasks}");
    assert_eq!(
        content_of(port.as_ref(), &scope_of("s1"), "changes/demo/.evidence.json"),
        None,
        "nothing attributable, so no evidence entry"
    );
}

#[test]
fn the_evidence_entry_of_the_kit_has_no_repo() {
    // `repo` stays empty on the kit's path: the entry leaves it out, and its
    // readers take only the touched files.
    let port = store_with_demo(OPEN_TASKS);
    let kit = HostKit::new(port.clone(), Hooks::default());
    kit.run(&alice(), task_done("demo")).expect("task done");

    let evidence = content_of(port.as_ref(), &scope_of("s1"), "changes/demo/.evidence.json")
        .expect("the evidence record");
    let evidence: serde_json::Value = serde_json::from_str(&evidence).unwrap();
    let entry = &evidence["entries"][0];
    assert_eq!(entry["touchedFiles"], serde_json::json!(["src/app.rs"]));
    assert_eq!(entry["actor"], "Alice");
    assert!(entry.get("repo").is_none(), "the kit leaves the repo out: {entry}");
    assert!(entry.get("headCommit").is_none(), "no checkout, no head commit: {entry}");
}

#[test]
fn an_unavailable_store_is_a_store_failure() {
    let recorder = Arc::new(common::Recorder::unavailable());
    let kit = HostKit::new(recorder.clone(), Hooks::default());
    match kit.run(&alice(), task_done("demo")) {
        Err(ExecError::Store(PortError::Unavailable { .. })) => {}
        other => panic!("expected a store unavailable, got {other:?}"),
    }
    assert!(recorder.calls().commits.is_empty());
}

// --- 讀取類命令的判定（design D2） ---

/// Scope s1 with something for every read command of `every_command` to
/// find: change demo with its artifacts and both tickets, spec auth,
/// discussion talk, the config and the glossary.
fn store_with_data() -> MemoryStorePort {
    let port = MemoryStorePort::new();
    common::write_in(
        &port,
        &scope_of("s1"),
        &[
            ("changes/demo/.meta.yaml", META),
            (
                "changes/demo/proposal.md",
                "## Why\n\nA reason.\n\n## What Changes\n\n- one thing\n\n## Capabilities\n\n### New Capabilities\n\n(none)\n\n### Modified Capabilities\n\n- `auth`: sign in twice\n\n## Impact\n\n- Affected specs: auth\n",
            ),
            ("changes/demo/tasks.md", OPEN_TASKS),
            (
                "changes/demo/specs/auth/spec.md",
                "## ADDED Requirements\n\n### Requirement: R2\n\nIt SHALL work twice.\n\n#### Scenario: ok\n\n- **WHEN** used\n- **THEN** works\n",
            ),
            ("changes/demo/review.md", "# Review — demo\n\n## Round 1\n\n**Scope**: src/a.rs\n"),
            ("changes/demo/verify.md", "# Verify — demo\n\n## Round 1\n\n**Scope**: src/a.rs\n"),
            (
                "specs/auth/spec.md",
                "## Purpose\n\nSign in.\n\n## Requirements\n\n### Requirement: R1\n\nIt SHALL work.\n\n#### Scenario: ok\n\n- **WHEN** used\n- **THEN** works\n",
            ),
            ("discussions/talk.md", "# Talk\n\n## Context\n\nauth\n"),
            ("config.yaml", CONFIG),
            ("LANGUAGE.md", "# Language\n"),
        ],
    );
    port
}

#[test]
fn every_command_judged_read_commits_nothing() {
    let recorder = recorded(store_with_data());
    let kit = HostKit::new(recorder.clone(), Hooks::default());
    let read: Vec<Command> = common::every_command().into_iter().filter(read_only::is_read).collect();
    assert!(!read.is_empty());

    for cmd in read {
        let name = cmd.name();
        kit.read(&alice(), cmd).unwrap_or_else(|e| panic!("{name} reads the seeded data: {e:?}"));
        let calls = recorder.take();
        assert!(calls.commits.is_empty(), "{name} committed");
        assert!(!calls.is_empty(), "{name} read the store");
    }
}

#[test]
fn the_read_kinds_are_the_seventeen_of_the_design() {
    let judged: BTreeSet<&str> =
        common::every_command().iter().filter(|cmd| read_only::is_read(cmd)).map(Command::name).collect();
    // Seventeen kinds: a list is one kind for changes and specs, and a plan
    // is one kind with two commands.
    let read = [
        "list",
        "show",
        "status",
        "instructions",
        "validate",
        "analyze",
        "trace",
        "plan",
        "plan-strict",
        "artifact-cat",
        "evidence-show",
        "language-show",
        "review-show",
        "verify-show",
        "discuss-list",
        "discuss-show",
        "discuss-search",
        "workflow-config-show",
    ];
    assert_eq!(judged, BTreeSet::from(read));

    for cmd in [new_change("other"), task_done("demo"), archive(false), Command::Claim { name: "demo".to_string() }] {
        assert!(!read_only::is_read(&cmd), "{} writes", cmd.name());
    }
}

// --- 執行前掛鉤可以用讀取器讀取 ---

/// A review stamp and a verify stamp over the one task of `DONE_TASKS`, and a
/// landing record.
const REVIEW_STAMP: &str = "reviewed_at: 2026-11-02T10:00:00+08:00\nreviewed_by: Rev <r@example.com>\n\
reviewed_with: claude\nreviewed_tasks_total: 1\nreviewed_rounds: 1\nreviewed_scope:\n  - path: src/a.rs\n    hash: aa\n";
const VERIFY_STAMP: &str = "verified_at: 2026-11-03T10:00:00+08:00\nverified_tasks_total: 1\nverified_rounds: 1\n\
verified_scope:\n  - path: src/a.rs\n    hash: aa\n";
const LANDED: &str = "landed_commit: \"89abcdef0123\"\nlanded_at: 2026-11-04T09:00:00+08:00\n";

fn stamped(status: &Option<StationStatus>) -> bool {
    status.as_ref().is_some_and(|status| status.progress == StationProgress::Stamped)
}

/// The code and the message of a command failure.
fn failure(err: ExecError) -> (ErrorCode, String) {
    match err {
        ExecError::Command(e) => (e.code, e.message),
        other => panic!("expected a command failure, got {other:?}"),
    }
}

/// "Archive only what passed the review": the hook reads the state itself.
fn archive_needs_a_review(log: &AskLog) -> Hooks {
    before_reading(log, |info, reader| {
        if info.command != "archive" {
            return Decision::Allow;
        }
        match stamped(&shown(reader, "demo").expect("demo is shown").review) {
            true => Decision::Allow,
            false => Decision::Deny { reason: "還沒通過審查".to_string() },
        }
    })
}

#[test]
fn a_hook_reads_the_state_and_refuses_the_archive() {
    // 「掛鉤讀出變更的狀態後拒絕封存」
    let recorder = recorded(demo_store(DONE_TASKS));
    let log = AskLog::default();
    let kit = HostKit::new(recorder.clone(), archive_needs_a_review(&log));

    let err = kit.run(&alice(), archive(false)).expect_err("refused");

    assert_eq!(refused(err), "還沒通過審查");
    let calls = recorder.calls();
    assert!(calls.commits.is_empty(), "no commit");
    assert!(!calls.reads.is_empty(), "the hook's own read reached the store");
    let asked: Vec<String> = log.lock().unwrap().iter().map(|asked| asked.command.clone()).collect();
    assert_eq!(asked, ["archive"], "the read did not ask the hook again");
    assert_eq!(names(&kit.run(&alice(), list_changes()).unwrap().outcome), ["demo"], "still active");
}

#[test]
fn a_hook_reads_the_state_and_allows_the_archive() {
    // 「掛鉤讀出狀態後放行」
    let ready = || {
        let port = MemoryStorePort::new();
        let meta = format!("{META}{REVIEW_STAMP}{VERIFY_STAMP}{LANDED}");
        common::write_in(
            &port,
            &scope_of("s1"),
            &[("changes/demo/.meta.yaml", &meta), ("changes/demo/tasks.md", DONE_TASKS), ("config.yaml", CONFIG)],
        );
        Arc::new(port)
    };
    let log = AskLog::default();
    let with_hook = HostKit::new(
        ready(),
        before_reading(&log, |info, reader| {
            if info.command != "archive" {
                return Decision::Allow;
            }
            let change = shown(reader, "demo").expect("demo is shown");
            match stamped(&change.review) && stamped(&change.verify) && change.landed.is_some() {
                true => Decision::Allow,
                false => Decision::Deny { reason: "not ready".to_string() },
            }
        }),
    );
    let without = HostKit::new(ready(), Hooks::default());

    let a = with_hook.run(&alice(), archive(false)).expect("allowed");
    let b = without.run(&alice(), archive(false)).expect("no hook");

    assert_eq!(format!("{:?}", a.outcome), format!("{:?}", b.outcome));
    assert_eq!(a.scope_version, b.scope_version);
    assert_eq!(log.lock().unwrap().len(), 1);
}

#[test]
fn the_reader_refuses_a_command_that_writes() {
    // 「讀取器拒絕會寫入的命令」 with the rows of its example table.
    let port = demo_store(DONE_TASKS);
    common::write_in(
        &port,
        &scope_of("s1"),
        &[("changes/demo/review.md", "# Review — demo\n\n## Round 1\n\n**Scope**: src/a.rs\n")],
    );
    let recorder = recorded(port);
    let store = recorder.clone();
    // Each command with what the reader answered and the calls the store
    // received for it.
    type Row = (&'static str, Result<(), (ErrorCode, String)>, common::Calls);
    let rows: Arc<Mutex<Vec<Row>>> = Arc::default();
    let seen = rows.clone();
    let log = AskLog::default();
    let hooks = before_reading(&log, move |_, reader| {
        let commands = [
            show("demo"),
            list_changes(),
            Command::ReviewShow { change: "demo".to_string() },
            Command::WorkflowConfigShow,
            new_change("other"),
            // The task is checked already: the kind decides, not this result.
            task_done("demo"),
            archive(false),
            Command::Claim { name: "demo".to_string() },
        ];
        for cmd in commands {
            let name = cmd.name();
            store.take();
            let answer = reader.read(cmd).map(|_| ()).map_err(failure);
            seen.lock().unwrap().push((name, answer, store.take()));
        }
        Decision::Allow
    });
    let kit = HostKit::new(recorder.clone(), hooks);

    kit.run(&alice(), list_changes()).expect("the outer call runs");

    let rows = rows.lock().unwrap().clone();
    for (name, answer, calls) in &rows[..4] {
        assert_eq!(answer, &Ok(()), "{name} is a read");
        assert!(calls.commits.is_empty(), "{name} committed");
    }
    for (name, answer, calls) in &rows[4..] {
        let message = format!("read accepts only commands that write nothing; '{name}' is not one of them");
        assert_eq!(answer, &Err((ErrorCode::InvalidArgv, message)), "{name} writes");
        assert!(calls.is_empty(), "{name}: no list, no read, no commit");
    }
    let refused: Vec<&str> = rows[4..].iter().map(|(name, ..)| *name).collect();
    assert_eq!(refused, ["new-change", "task-done", "archive", "claim"]);
    assert_eq!(content_of(&recorder.inner, &scope_of("s1"), "changes/other/.meta.yaml"), None, "no change other");
    assert_eq!(log.lock().unwrap().len(), 1, "no read asked the hook again");
}

#[test]
fn the_refusal_of_a_write_is_known_by_its_type() {
    // A door that has the verb text names the verb in its own message.
    let kit = HostKit::new(Arc::new(MemoryStorePort::new()), Hooks::default());
    match kit.read(&alice(), new_change("other")) {
        Err(ExecError::Command(e)) => assert!(e.source.is_some_and(|source| source.is::<NotARead>())),
        other => panic!("expected a refused read, got {other:?}"),
    }
}

#[test]
fn a_read_that_finds_nothing_leaves_the_decision_to_the_hook() {
    // 「讀取的對象不存在時由掛鉤決定」
    let direct = failure(HostKit::new(store_with_demo(OPEN_TASKS), Hooks::default()).run(&alice(), show("ghost")).unwrap_err());
    let answered: Arc<Mutex<Option<(ErrorCode, String)>>> = Arc::default();
    let seen = answered.clone();
    let log = AskLog::default();
    let kit = HostKit::new(
        store_with_demo(OPEN_TASKS),
        before_reading(&log, move |_, reader| {
            *seen.lock().unwrap() = shown(reader, "ghost").err().map(failure);
            Decision::Allow
        }),
    );

    let listed = kit.run(&alice(), list_changes()).expect("the outer call runs as usual");

    assert_eq!(names(&listed.outcome), ["demo"]);
    let answered = answered.lock().unwrap().clone().expect("the read failed");
    assert_eq!(answered.0, ErrorCode::NotFound);
    assert_eq!(answered, direct, "the code and the message of a direct run");
}

#[test]
fn the_reader_keeps_the_callers_identity_and_scope() {
    // 「讀取器沿用呼叫的身分與範圍」
    let port = demo_store(OPEN_TASKS);
    common::write_in(&port, &scope_of("s2"), &[("changes/other/.meta.yaml", META)]);
    let listed: Arc<Mutex<Vec<String>>> = Arc::default();
    let seen = listed.clone();
    let log = AskLog::default();
    let kit = HostKit::new(
        Arc::new(port),
        before_reading(&log, move |_, reader| {
            *seen.lock().unwrap() = names(&reader.read(list_changes()).expect("a list").outcome);
            Decision::Allow
        }),
    );

    kit.run(&alice(), show("demo")).expect("the outer call");

    assert_eq!(*listed.lock().unwrap(), ["demo"], "s1 only");
}

#[test]
fn a_hook_that_does_not_read_leaves_the_store_untouched() {
    // 「沒有使用讀取器時儲存沒有收到讀取」
    let recorder = recorded(demo_store(DONE_TASKS));
    let log = AskLog::default();
    let hooks = before_reading(&log, |info, _reader| match info.command {
        "archive" => Decision::Deny { reason: "no".to_string() },
        _ => Decision::Allow,
    });
    let kit = HostKit::new(recorder.clone(), hooks);

    let err = kit.run(&alice(), archive(false)).expect_err("refused");

    assert_eq!(refused(err), "no");
    assert!(recorder.calls().is_empty(), "no list, no read, no commit");
}

#[test]
fn a_workflow_config_write_gets_the_reader_too() {
    let recorder = recorded(demo_store(OPEN_TASKS));
    let read: Arc<Mutex<Vec<bool>>> = Arc::default();
    let seen = read.clone();
    let log = AskLog::default();
    let hooks = before_reading(&log, move |_, reader| {
        seen.lock().unwrap().push(reader.read(Command::WorkflowConfigShow).is_ok());
        Decision::Deny { reason: "frozen".to_string() }
    });
    let kit = HostKit::new(recorder.clone(), hooks);

    let err = kit.run(&alice(), set_policy("tdd", "true")).expect_err("refused");

    assert_eq!(refused(err), "frozen");
    assert_eq!(*read.lock().unwrap(), [true], "asked once, and the read worked");
    assert!(recorder.calls().commits.is_empty());
}
