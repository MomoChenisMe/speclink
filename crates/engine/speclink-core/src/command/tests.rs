use super::*;
use crate::teststore::TestStore;

/// Minimal spec-driven change meta accepted by ChangeMeta::from_text.
const META: &str = "schema: spec-driven\n";

fn list_cmd() -> Command {
    Command::List {
        sort: "name".to_string(),
        specs: false,
        changes: false,
        worktrees: Default::default(),
        detail: false,
        archived: false,
    }
}

// --- 查詢群經唯一進入點回 typed outcome、不產生事件 ---

#[test]
fn list_returns_typed_outcome_without_events() {
    let store = TestStore::with_meta("demo", META);
    let (outcome, events) = execute(&store, &ExecutionContext::default(), list_cmd()).expect("list executes");
    match outcome {
        CommandOutcome::List(ListOutcome::Sections { changes, specs }) => {
            let changes = changes.expect("changes section present");
            assert!(
                changes.iter().any(|c| c.name == "demo"),
                "list outcome carries the change"
            );
            assert!(specs.is_none(), "specs section only when requested");
        }
        other => panic!("expected a list outcome, got {other:?}"),
    }
    assert!(events.is_empty(), "queries never produce events");
}

#[test]
fn list_carries_the_detail_keys_only_when_the_command_asks_for_them() {
    // verb-output-for-embedded D1：`detail` 由命令帶進清單的組裝。
    let store = TestStore::with_meta("demo", "schema: spec-driven\nbranch: speclink/demo\n");
    let branch_of = |detail| {
        let cmd = Command::List {
            sort: "name".to_string(),
            specs: false,
            changes: false,
            worktrees: Default::default(),
            detail,
            archived: false,
        };
        match execute(&store, &ExecutionContext::default(), cmd).expect("list executes").0 {
            CommandOutcome::List(ListOutcome::Sections { changes, .. }) => {
                changes.expect("changes section present")[0].branch.clone()
            }
            other => panic!("expected a list outcome, got {other:?}"),
        }
    };
    assert_eq!(branch_of(true).as_deref(), Some("speclink/demo"));
    assert_eq!(branch_of(false), None);
}

// --- list --specs --json --detail（spec-list-detail-fields）---

const AUTH_SPEC: &str = "# auth\n\n## Purpose\n\n登入與工作階段的行為契約。\n\n## Requirements\n\n### Requirement: 登入\n\nx\n\n<!-- @trace\nsource: add-login\nupdated: 2026-08-22\n-->\n\n---\n### Requirement: 單一登入\n\ny\n\n<!-- @trace\nsource: add-sso\nupdated: 2026-11-20T10:00:00+08:00\n-->\n";
const SEARCH_SPEC: &str = "# search\n\n## Requirements\n\n### Requirement: a\n\n### Requirement: b\n\n### Requirement: c\n";

fn specs_store() -> TestStore {
    let store = TestStore::default();
    store.canonical.borrow_mut().insert("auth".to_string(), AUTH_SPEC.to_string());
    store.canonical.borrow_mut().insert("search".to_string(), SEARCH_SPEC.to_string());
    store
}

fn list_specs(store: &TestStore, detail: bool) -> serde_json::Value {
    let cmd = Command::List {
        sort: "name".to_string(),
        specs: true,
        changes: false,
        worktrees: Default::default(),
        detail,
        archived: false,
    };
    let (outcome, events) = execute(store, &ExecutionContext::default(), cmd).expect("list executes");
    assert!(events.is_empty(), "queries never produce events");
    let CommandOutcome::List(ListOutcome::Sections { changes, specs }) = outcome else {
        panic!("expected a list outcome, got {outcome:?}");
    };
    assert!(changes.is_none(), "--specs alone has no changes section");
    specs.expect("specs section present")
}

#[test]
fn list_specs_detail_gives_every_item_the_summary_keys() {
    // spec verb-contract「正式規格清單的詳細輸出」：`requirementCount` 一定出現，
    // 其餘三個鍵有值才出現，鍵名 camelCase。
    assert_eq!(
        list_specs(&specs_store(), true),
        serde_json::json!([
            {
                "id": "auth",
                "lastChange": "add-sso",
                "lastChangeDate": "2026-11-20",
                "path": "specs/auth",
                "purposeExcerpt": "登入與工作階段的行為契約。",
                "requirementCount": 2,
            },
            { "id": "search", "path": "specs/search", "requirementCount": 3 },
        ])
    );
}

#[test]
fn list_specs_detail_off_gives_only_the_id_and_the_path() {
    assert_eq!(
        list_specs(&specs_store(), false),
        serde_json::json!([{ "id": "auth", "path": "specs/auth" }, { "id": "search", "path": "specs/search" }])
    );
}

#[test]
fn list_specs_detail_of_a_store_with_no_canonical_spec_is_an_empty_array() {
    assert_eq!(list_specs(&TestStore::default(), true), serde_json::json!([]));
}

#[test]
fn list_specs_detail_with_changes_gives_both_sections_their_detail() {
    // spec verb-contract Scenario「與 --changes 並用時兩個區段都有詳細輸出」；
    // audit 5.2：`--sort` 的值只排 changes，`specs` 一律依名稱。
    let store = specs_store();
    store.metas.borrow_mut().insert("demo".to_string(), "schema: spec-driven\nbranch: speclink/demo\n".to_string());
    let sections = |sort: &str, changes: bool| {
        let cmd = Command::List {
            sort: sort.to_string(),
            specs: true,
            changes,
            worktrees: Default::default(),
            detail: true,
            archived: false,
        };
        match execute(&store, &ExecutionContext::default(), cmd).expect("list executes").0 {
            CommandOutcome::List(ListOutcome::Sections { changes, specs }) => (changes, specs.expect("specs section")),
            other => panic!("expected a list outcome, got {other:?}"),
        }
    };
    let (changes, specs) = sections("name", true);
    let changes = changes.expect("changes section");
    assert_eq!(changes[0].branch.as_deref(), Some("speclink/demo"));
    // The changes section is the one of `list --json --detail`, whole.
    let alone = Command::List {
        sort: "name".to_string(),
        specs: false,
        changes: false,
        worktrees: Default::default(),
        detail: true,
        archived: false,
    };
    let CommandOutcome::List(ListOutcome::Sections { changes: Some(without_specs), specs: None }) =
        execute(&store, &ExecutionContext::default(), alone).expect("list executes").0
    else {
        panic!("expected a list outcome with the changes section only");
    };
    assert_eq!(serde_json::to_value(&changes).unwrap(), serde_json::to_value(&without_specs).unwrap());
    assert_eq!(specs, list_specs(&specs_store(), true), "the specs of --specs alone");
    for sort in ["modified", "created", "no-such-sort"] {
        assert_eq!(sections(sort, false).1, specs, "{sort}");
    }
}

#[test]
fn list_specs_detail_of_a_spec_that_does_not_read_has_a_zero_count_and_no_other_key() {
    // spec verb-contract：規格文件讀不到時 `requirementCount` 是 0，其他三個鍵不出現，清單照常輸出。
    let store = specs_store();
    *store.unreadable_canonical.borrow_mut() = Some("auth".to_string());
    assert_eq!(
        list_specs(&store, true),
        serde_json::json!([
            { "id": "auth", "path": "specs/auth", "requirementCount": 0 },
            { "id": "search", "path": "specs/search", "requirementCount": 3 },
        ])
    );
}

#[test]
fn list_specs_detail_hints_every_spec_in_one_prefetch() {
    // design D4：一次批次讀取的提示，每個能力一個 `DocRef::CanonicalSpec`。
    let store = specs_store();
    list_specs(&store, true);
    assert_eq!(
        *store.prefetches.borrow(),
        [vec![
            format!("{:?}", crate::store::DocRef::CanonicalSpec { capability: "auth" }),
            format!("{:?}", crate::store::DocRef::CanonicalSpec { capability: "search" }),
        ]]
    );
    // Without `detail` no text is read, so there is no hint.
    let store = specs_store();
    list_specs(&store, false);
    assert!(store.prefetches.borrow().is_empty());
}

// --- list --archived（archived-list-and-detail-reads）---

const STAMPS: &str = "reviewed_at: 2026-11-20\nreviewed_tasks_total: 3\nreviewed_scope:\n  - path: src/a.rs\n    hash: 0f9c\nverified_at: 2026-11-21\nverified_tasks_total: 3\nverified_scope:\n  - path: src/a.rs\n    hash: 0f9c\n";

/// The archived changes of spec verb-contract「已封存變更的清單」, beside one
/// active change the archived list must leave out.
fn archived_store() -> TestStore {
    let store = TestStore::with_meta("demo", META);
    let archive = |dated: &str, meta: &str, docs: &[(&str, &str)]| {
        store.archived_metas.borrow_mut().insert(dated.to_string(), meta.to_string());
        for (doc, text) in docs {
            store.archived_artifacts.borrow_mut().insert((dated.to_string(), doc.to_string()), text.to_string());
        }
    };
    archive(
        "2026-11-22-add-two",
        &format!("schema: spec-driven\ncreated: 2026-11-01\ncreated_by: Ann <ann@example.com>\nfrom_discussion: two\n{STAMPS}"),
        &[
            ("tasks.md", "## 1. Group\n\n- [x] 1.1 One\n- [x] 1.2 Two\n- [x] 1.3 Three\n"),
            ("specs/auth/spec.md", "## ADDED Requirements\n"),
        ],
    );
    archive("2026-11-10-old-one", "schema: spec-driven\n", &[]);
    archive(
        "2026-11-15-open-verify",
        "schema: spec-driven\nfields:\n  ticket: \"PROJ-1\"\n",
        &[(crate::station::VERIFY_DOC, "# Verify — open-verify\n\n## Round 1\n")],
    );
    archive(
        "2026-11-01-broken",
        "schema: [unclosed\n",
        &[
            ("tasks.md", "## 1. Group\n\n- [x] 1.1 One\n- [ ] 1.2 Two\n"),
            (crate::station::REVIEW_DOC, "# Review — broken\n\n## Round 1\n"),
        ],
    );
    store
}

fn archived_cmd() -> Command {
    Command::List {
        sort: "name".to_string(),
        specs: false,
        changes: false,
        worktrees: Default::default(),
        detail: false,
        archived: true,
    }
}

fn archived_items(store: &TestStore) -> Vec<serde_json::Value> {
    let (outcome, events) = execute(store, &ExecutionContext::default(), archived_cmd()).expect("list executes");
    assert!(events.is_empty(), "queries never produce events");
    // The archived list is its own outcome: it carries no changes or specs section.
    let CommandOutcome::List(ListOutcome::Archived(archived)) = outcome else {
        panic!("expected an archived list outcome, got {outcome:?}");
    };
    archived
        .iter()
        .map(|item| serde_json::to_value(item).unwrap())
        .collect()
}

#[test]
fn the_archived_list_has_one_item_per_archived_change_newest_name_first() {
    let items = archived_items(&archived_store());
    let names: Vec<&str> = items.iter().map(|item| item["datedName"].as_str().unwrap()).collect();
    assert_eq!(
        names,
        ["2026-11-22-add-two", "2026-11-15-open-verify", "2026-11-10-old-one", "2026-11-01-broken"]
    );
}

#[test]
fn an_archived_item_carries_the_keys_of_the_spec_example() {
    // spec verb-contract Example「兩個項目的內容」，兩欄各一個斷言。
    let items = archived_items(&archived_store());
    assert_eq!(
        items[0],
        serde_json::json!({
            "datedName": "2026-11-22-add-two",
            "date": "2026-11-22",
            "name": "add-two",
            "reviewOutcome": "stamped",
            "verifyOutcome": "stamped",
            "tasksTotal": 3,
            "tasksDone": 3,
            "createdBy": "Ann <ann@example.com>",
            "fromDiscussions": ["two"],
            "deltaCapabilities": ["auth"],
        })
    );
    assert_eq!(
        items[2],
        serde_json::json!({
            "datedName": "2026-11-10-old-one",
            "date": "2026-11-10",
            "name": "old-one",
            "reviewOutcome": "none",
            "verifyOutcome": "none",
        })
    );
    // The keys go out in the order of the spec's list.
    let keys: Vec<&String> = items[0].as_object().unwrap().keys().collect();
    let text = serde_json::to_string(&items[0]).unwrap();
    let mut at = 0;
    for key in keys {
        let found = text[at..].find(&format!("\"{key}\"")).unwrap_or_else(|| panic!("{key} out of order: {text}"));
        at += found;
    }
}

#[test]
fn an_item_archived_with_its_verify_ticket_open_did_not_pass_verify() {
    let items = archived_items(&archived_store());
    assert_eq!(items[1]["verifyOutcome"], "notPassed");
    assert_eq!(items[1]["reviewOutcome"], "none");
    assert_eq!(items[1]["fields"], serde_json::json!({ "ticket": "PROJ-1" }));
    assert!(items[1].get("tasksTotal").is_none() && items[1].get("tasksDone").is_none(), "{}", items[1]);
}

#[test]
fn an_archived_item_whose_metadata_does_not_parse_is_still_listed() {
    // spec Scenario「metadata 無法解析的已封存變更」：名稱、日期、任務數照常；結局
    // 以「沒有章」判定——工單照樣算數。
    let items = archived_items(&archived_store());
    assert_eq!(
        items[3],
        serde_json::json!({
            "datedName": "2026-11-01-broken",
            "date": "2026-11-01",
            "name": "broken",
            "reviewOutcome": "notPassed",
            "verifyOutcome": "none",
            "tasksTotal": 2,
            "tasksDone": 1,
        })
    );
}

#[test]
fn an_archived_name_without_a_date_has_an_empty_date_and_its_whole_name() {
    let store = TestStore::default();
    store.archived_metas.borrow_mut().insert("legacy".to_string(), META.to_string());
    let items = archived_items(&store);
    assert_eq!(items[0]["date"], "");
    assert_eq!(items[0]["name"], "legacy");
    assert_eq!(items[0]["datedName"], "legacy");
}

#[test]
fn a_project_with_nothing_archived_lists_an_empty_archive() {
    assert_eq!(archived_items(&TestStore::with_meta("demo", META)), Vec::<serde_json::Value>::new());
}

// --- list --archived 的說明那一行（archived-list-why-excerpt）---

#[test]
fn an_archived_item_with_why_content_carries_the_why_excerpt() {
    // spec verb-contract Scenario「有 Why 內容的項目帶出說明」。
    let store = archived_store();
    store.put_archived_artifact(
        "2026-11-22-add-two",
        "proposal.md",
        "## Why\n\n看板搜尋列缺席，跨卡找東西只能逐欄翻。\n\n## What Changes\n\n- 加搜尋列。\n",
    );
    let before = archived_items(&archived_store());
    let mut items = archived_items(&store);
    assert_eq!(items[0]["whyExcerpt"], serde_json::json!("看板搜尋列缺席，跨卡找東西只能逐欄翻。"));
    // The keys the item had are the same, and an item with no proposal has no key.
    items[0].as_object_mut().unwrap().remove("whyExcerpt");
    assert_eq!(items, before);
}

#[test]
fn an_archived_item_whose_metadata_does_not_parse_still_carries_the_why_excerpt() {
    // spec verb-contract Scenario「metadata 無法解析時照樣帶出」。
    let store = TestStore::default();
    store.archived_metas.borrow_mut().insert("2026-11-01-broken".to_string(), "schema: [unclosed\n".to_string());
    store.put_archived_artifact("2026-11-01-broken", "proposal.md", "## Why\n\n修正登入重複送出。\n");
    let items = archived_items(&store);
    assert_eq!(
        items[0],
        serde_json::json!({
            "datedName": "2026-11-01-broken",
            "date": "2026-11-01",
            "name": "broken",
            "reviewOutcome": "none",
            "verifyOutcome": "none",
            "whyExcerpt": "修正登入重複送出。",
        })
    );
}

#[test]
fn an_archived_change_keeps_the_why_excerpt_it_had_before_the_archive() {
    // spec verb-contract Scenario「封存前後的值相同」。
    let store = TestStore::with_meta("demo", META);
    store.put_artifact("demo", "proposal.md", "## Why\n\nDemo 需要一行說明。\n\n## What Changes\n");
    store.put_artifact("demo", "tasks.md", "- [x] 1.1 done\n");
    let detail = Command::List {
        sort: "name".to_string(),
        specs: false,
        changes: false,
        worktrees: Default::default(),
        detail: true,
        archived: false,
    };
    let CommandOutcome::List(ListOutcome::Sections { changes, .. }) = ok(&store, detail).0 else {
        panic!("expected a list outcome");
    };
    let before = changes.expect("changes section present")[0].why_excerpt.clone();
    assert_eq!(before.as_deref(), Some("Demo 需要一行說明。"));
    ok(
        &store,
        Command::Archive {
            change: Some("demo".to_string()),
            skip_specs: false,
            no_validate: false,
            mark_tasks_complete: false,
            carry_review: false,
            carry_verify: false,
        },
    );
    let items = archived_items(&store);
    assert_eq!(items.len(), 1);
    assert_eq!(items[0]["whyExcerpt"], serde_json::json!(before));
}

#[test]
fn status_returns_typed_outcome_without_events() {
    let store = TestStore::with_meta("demo", META);
    let (outcome, events) = execute(
        &store,
        &ExecutionContext::default(),
        Command::Status {
            change: Some("demo".to_string()),
            schema: None,
        },
    )
    .expect("status executes");
    match outcome {
        CommandOutcome::Status(report) => {
            assert_eq!(report.change_name, "demo");
            assert_eq!(report.schema_name, "spec-driven");
        }
        other => panic!("expected a status outcome, got {other:?}"),
    }
    assert!(events.is_empty(), "queries never produce events");
}

#[test]
fn plan_returns_typed_outcome_without_events() {
    // change-plan：plan 是查詢，經唯一進入點回 Plan outcome、零事件。
    let store = TestStore::with_meta("demo", META);
    store.metas.borrow_mut().insert("later".to_string(), "schema: spec-driven\ndepends_on: demo\n".to_string());
    let (outcome, events) = execute(&store, &ExecutionContext::default(), Command::Plan { ranks: None }).expect("plan executes");
    match outcome {
        CommandOutcome::Plan(plan) => {
            assert_eq!(plan.next.as_deref(), Some("demo"));
            assert_eq!(plan.changes.len(), 2);
            assert_eq!(plan.changes[1].blocked_by, ["demo"]);
        }
        other => panic!("expected a plan outcome, got {other:?}"),
    }
    assert!(events.is_empty(), "queries never produce events");
}

#[test]
fn plan_with_an_external_rank_table_orders_by_that_table() {
    // add-change-plan-remote D1：ranks 為 Some 時以外部 rank 圖為準（remote 的
    // board resource），meta 的 board_rank 不參與；None 照舊讀 meta。
    let store = TestStore::with_meta("alpha", "schema: spec-driven\nboard_rank: a\n");
    store.metas.borrow_mut().insert("beta".to_string(), "schema: spec-driven\nboard_rank: z\n".to_string());
    let names = |cmd: Command| match execute(&store, &ExecutionContext::default(), cmd).expect("plan executes").0 {
        CommandOutcome::Plan(plan) => plan.changes.into_iter().map(|c| c.name).collect::<Vec<_>>(),
        other => panic!("expected a plan outcome, got {other:?}"),
    };
    let external = std::collections::BTreeMap::from([
        ("beta".to_string(), "b".to_string()),
        ("alpha".to_string(), "f".to_string()),
    ]);
    assert_eq!(names(Command::Plan { ranks: Some(external) }), ["beta", "alpha"]);
    assert_eq!(names(Command::Plan { ranks: None }), ["alpha", "beta"]);
}

#[test]
fn plan_strict_overlap_reaches_the_engine() {
    // `plan --strict-overlap` 是自己的命令：共用 delta capability 的兩者在 strict
    // 下分兩波，預設的 plan 下同波。
    let store = TestStore::with_meta("a", "schema: spec-driven\ncreated: 2026-09-01\n");
    store.metas.borrow_mut().insert("b".to_string(), "schema: spec-driven\ncreated: 2026-09-02\n".to_string());
    store.put_artifact("a", "specs/desktop-app/spec.md", "## ADDED Requirements\n");
    store.put_artifact("b", "specs/desktop-app/spec.md", "## ADDED Requirements\n");
    let waves = |strict_overlap: bool| {
        match execute(&store, &ExecutionContext::default(), if strict_overlap { Command::PlanStrict } else { Command::Plan { ranks: None } }).expect("plan executes").0 {
            CommandOutcome::Plan(plan) => plan.changes.iter().map(|c| c.wave).collect::<Vec<_>>(),
            other => panic!("expected a plan outcome, got {other:?}"),
        }
    };
    assert_eq!(waves(true), [1, 2]);
    assert_eq!(waves(false), [1, 1]);
}

#[test]
fn plan_dependency_cycle_is_an_error_naming_the_cycle() {
    let store = TestStore::with_meta("a", "schema: spec-driven\ndepends_on: b\n");
    store.metas.borrow_mut().insert("b".to_string(), "schema: spec-driven\ndepends_on: a\n".to_string());
    let err = execute(&store, &ExecutionContext::default(), Command::Plan { ranks: None }).expect_err("a cycle cannot plan");
    assert_eq!(err.code, ErrorCode::Error);
    assert_eq!(err.message, "dependency cycle: a -> b -> a");
}

#[test]
fn validate_returns_typed_outcome_without_events() {
    let store = TestStore::with_meta("demo", META);
    let (outcome, events) = execute(
        &store,
        &ExecutionContext::default(),
        Command::Validate {
            item: Some("demo".to_string()),
            all: false,
            changes: false,
            specs: false,
            strict: false,
        },
    )
    .expect("validate executes");
    match outcome {
        CommandOutcome::Validate(v) => {
            assert_eq!(v.results.len(), 1);
            assert_eq!(v.results[0].change, "demo");
        }
        other => panic!("expected a validate outcome, got {other:?}"),
    }
    assert!(events.is_empty(), "queries never produce events");
}

// --- validate 的 --specs／--all 旗標語意（design D4；spec spec-validation
//     「validate --specs 驗證正式規格」）---

/// 一個 change（demo）＋一份 Purpose 缺席的正式規格（auth）的專案。
fn validate_flags_store() -> TestStore {
    let store = TestStore::with_meta("demo", META);
    store.put_artifact("demo", "tasks.md", "- [ ] 1.1 a\n");
    store.canonical.borrow_mut().insert(
        "auth".to_string(),
        "# auth Specification\n\n## Requirements\n\n### Requirement: R1\n\nIt SHALL work.\n"
            .to_string(),
    );
    store
}

fn validated_names(store: &TestStore, all: bool, changes: bool, specs: bool) -> Vec<String> {
    let (outcome, _) = execute(
        store,
        &ExecutionContext::default(),
        Command::Validate { item: None, all, changes, specs, strict: false },
    )
    .expect("validate executes");
    let CommandOutcome::Validate(v) = outcome else { panic!("expected a validate outcome") };
    v.results.iter().map(|r| r.change.clone()).collect()
}

#[test]
fn validate_specs_flag_alone_validates_only_specs() {
    // spec：`--specs` 單獨傳入時僅驗規格。
    let store = validate_flags_store();
    assert_eq!(validated_names(&store, false, false, true), vec!["auth".to_string()]);
}

#[test]
fn validate_all_validates_changes_and_specs() {
    // spec：`--all` 同時驗 changes 與 specs。
    let store = validate_flags_store();
    assert_eq!(
        validated_names(&store, true, false, false),
        vec!["demo".to_string(), "auth".to_string()]
    );
    // `--specs --changes` 同傳的聯集語意與 `--all` 等效（design 風險項）。
    assert_eq!(
        validated_names(&store, false, true, true),
        vec!["demo".to_string(), "auth".to_string()]
    );
}

#[test]
fn validate_without_flags_still_validates_only_changes() {
    // spec Scenario「預設行為不變」：兩旗標皆缺席時只驗 changes。
    let store = validate_flags_store();
    assert_eq!(validated_names(&store, false, false, false), vec!["demo".to_string()]);
    assert_eq!(validated_names(&store, false, true, false), vec!["demo".to_string()]);
}

#[test]
fn validate_item_with_specs_flag_is_rejected() {
    // spec Scenario「--specs 與 change 名稱同傳被拒」：--specs 驗的是正典
    // 規格、無法指定單一規格，與名稱同傳是參數錯誤——大聲拒絕，不做聯集。
    let store = validate_flags_store();
    let err = execute(
        &store,
        &ExecutionContext::default(),
        Command::Validate {
            item: Some("demo".to_string()),
            all: false,
            changes: false,
            specs: true,
            strict: false,
        },
    )
    .expect_err("--specs with an item must refuse");
    assert_eq!(err.code, ErrorCode::InvalidArgv);
    assert!(err.message.contains("--specs"), "the flag is named: {}", err.message);
    assert!(err.message.contains("--all"), "the way out is named: {}", err.message);
}

// --- 壞 metadata 的查詢群 fail closed 與 list 診斷（spec command-runtime）---

#[test]
fn single_change_queries_on_corrupt_meta_are_invalid_config_with_path_and_reason() {
    // spec「單一 change 查詢對壞 metadata fail closed」＋「穩定錯誤碼註冊表」
    // Example 新行：.meta.yaml 存在但解析失敗 → invalid_config，訊息
    // 沿 ConfigError 形式指出 workspace 相對路徑與解析原因。
    let store = TestStore::with_meta("demo", BAD_META);
    store.put_artifact("demo", "tasks.md", "- [ ] 1.1 a\n");
    let cmds: Vec<(&str, Command)> = vec![
        ("status", Command::Status { change: Some("demo".to_string()), schema: None }),
        (
            "instructions",
            Command::Instructions { artifact: None, change: Some("demo".to_string()), schema: None },
        ),
        (
            "validate",
            Command::Validate {
                item: Some("demo".to_string()),
                all: false,
                changes: false,
                specs: false,
                strict: false,
            },
        ),
        ("analyze", Command::Analyze { change: Some("demo".to_string()) }),
        // drift no longer routes through `execute` — it is CLI-orchestrated
        // (Host-collected facts → compute_* → merge); its corrupt-meta
        // fail-closed is covered at the CLI layer (meta_fail_closed).
        (
            "artifact cat",
            Command::ArtifactCat { artifact: "tasks".to_string(), change: Some("demo".to_string()) },
        ),
    ];
    for (verb, cmd) in cmds {
        let err = execute(&store, &ExecutionContext::default(), cmd)
            .expect_err(&format!("{verb} on corrupt meta must refuse"));
        assert_eq!(
            err.code,
            ErrorCode::InvalidConfig,
            "{verb} must classify invalid_config, got {:?}: {}",
            err.code,
            err.message
        );
        assert!(
            err.message.starts_with("invalid speclink/changes/demo/.meta.yaml: "),
            "{verb} message must name path then reason: {}",
            err.message
        );
        assert!(
            err.message.len() > "invalid speclink/changes/demo/.meta.yaml: ".len(),
            "{verb} message must carry the parse reason"
        );
    }
}

#[test]
fn list_on_corrupt_meta_flags_the_item_and_keeps_valid_items_intact() {
    // spec「list 對壞 metadata 標 invalid 而不失效」：壞檔項目帶診斷，
    // 有效項目不帶且內容與無壞檔時一致。
    let store = TestStore::with_meta("good", META);
    store.metas.borrow_mut().insert("broken".to_string(), BAD_META.to_string());
    store.put_artifact("good", "tasks.md", "- [x] 1.1 a\n");
    let (outcome, _) = execute(&store, &ExecutionContext::default(), list_cmd()).expect("list must stay available");
    let CommandOutcome::List(ListOutcome::Sections { changes: Some(changes), .. }) = outcome else {
        panic!("expected a list outcome with the changes section");
    };
    assert_eq!(changes.len(), 2, "corrupt meta must not drop the change");
    let broken = changes.iter().find(|c| c.name == "broken").expect("broken listed");
    let reason = broken.meta_error.as_deref().expect("corrupt item carries the diagnostic");
    assert!(!reason.is_empty());
    let good = changes.iter().find(|c| c.name == "good").expect("good listed");
    assert!(good.meta_error.is_none(), "valid item carries no diagnostic");
    assert_eq!((good.completed_tasks, good.total_tasks), (1, 1));
    assert_eq!(good.status, "done");
}

// --- 壞 change metadata 的生命週期寫入 fail closed（spec change-lifecycle）---

/// `.meta.yaml` 存在但 YAML 解析失敗的固定樣本（與 store_fs 測試同款）。
const BAD_META: &str = ": : :\n\t bad yaml [unclosed\n";

#[test]
fn task_flip_on_corrupt_meta_refuses_and_leaves_files_untouched() {
    // spec「task done 因蘊含開工標記而拒絕」：done 與 undone 皆拒，
    // tasks.md 與 .meta.yaml 逐位元不變。
    const TASKS: &str = "- [ ] 1.1 a\n- [x] 1.2 b\n";
    let store = TestStore::with_meta("demo", BAD_META);
    store.put_artifact("demo", "tasks.md", TASKS);
    let err = execute(
        &store,
        &ExecutionContext::default(),
        Command::TaskDone { task_id: "1".to_string(), change: Some("demo".to_string()), touched_files: None, head_commit: None },
    )
    .expect_err("task done on corrupt meta must refuse");
    assert!(
        err.message.contains("speclink/changes/demo/.meta.yaml"),
        "error must name the metadata file: {}",
        err.message
    );
    let err = execute(
        &store,
        &ExecutionContext::default(),
        Command::TaskUndone { task_id: "2".to_string(), change: Some("demo".to_string()) },
    )
    .expect_err("task undone on corrupt meta must refuse");
    assert!(err.message.contains("speclink/changes/demo/.meta.yaml"));
    assert_eq!(
        store.artifacts.borrow().get(&("demo".to_string(), "tasks.md".to_string())).unwrap(),
        TASKS,
        "tasks.md byte-identical"
    );
    assert_eq!(store.meta("demo"), BAD_META, "meta byte-identical");
    assert_eq!(*store.artifact_writes.borrow(), 0, "no artifact write on refusal");
    assert_eq!(*store.meta_writes.borrow(), 0, "no meta write on refusal");
}

#[test]
fn claim_on_corrupt_meta_refuses_naming_the_file() {
    let store = TestStore::with_meta("demo", BAD_META);
    let err = execute(&store, &ExecutionContext::default(), Command::Claim { name: "demo".to_string() })
        .expect_err("claim on corrupt meta must refuse");
    assert!(
        err.message.contains("speclink/changes/demo/.meta.yaml"),
        "error must name the metadata file: {}",
        err.message
    );
    assert_eq!(store.meta("demo"), BAD_META);
    assert_eq!(*store.meta_writes.borrow(), 0);
}

#[test]
fn archive_on_open_review_ticket_refuses_before_marking_tasks_complete() {
    // 未結工單守門與壞 metadata 守門同級：拒絕路徑不得留下副作用。
    // --mark-tasks-complete 的前置寫入排在守門之前的話，被拒的封存仍會把
    // tasks.md 全勾成完成——任務狀態被污染且不回滾。
    const TASKS: &str = "- [ ] 1.1 open\n";
    const TICKET: &str = "# Review — demo\n\n## Round 1\n\n**Scope**: src/a.rs\n";
    let store = TestStore::with_meta("demo", "schema: spec-driven\n");
    store.put_artifact("demo", "tasks.md", TASKS);
    store.put_artifact("demo", crate::station::REVIEW_DOC, TICKET);
    let err = execute(
        &store,
        &ExecutionContext::default(),
        Command::Archive {
            change: Some("demo".to_string()),
            skip_specs: true,
            no_validate: true,
            mark_tasks_complete: true,
            carry_review: false,
            carry_verify: false,
        },
    )
    .expect_err("open review ticket must refuse archive");
    assert!(err.message.contains("--carry-review"), "three disposals listed: {}", err.message);
    assert_eq!(
        store.artifacts.borrow().get(&("demo".to_string(), "tasks.md".to_string())).unwrap(),
        TASKS,
        "tasks.md must stay byte-identical when the gate refuses"
    );
    assert_eq!(*store.artifact_writes.borrow(), 0, "refusal must not write");
}

#[test]
fn archive_on_corrupt_meta_refuses_without_moving_or_merging() {
    // spec「archive 對壞 metadata 拒絕」：正典未併入、目錄未移動；
    // --mark-tasks-complete 的前置寫入也不得發生。
    const TASKS: &str = "- [ ] 1.1 open\n";
    for mark in [false, true] {
        let store = TestStore::with_meta("demo", BAD_META);
        store.put_artifact("demo", "tasks.md", TASKS);
        let err = execute(
            &store,
            &ExecutionContext::default(),
            Command::Archive {
                change: Some("demo".to_string()),
                skip_specs: false,
                no_validate: false,
                mark_tasks_complete: mark,
                carry_review: false,
            carry_verify: false,
            },
        )
        .expect_err("archive on corrupt meta must refuse");
        assert!(
            err.message.contains("speclink/changes/demo/.meta.yaml"),
            "error must name the metadata file (mark={mark}): {}",
            err.message
        );
        assert!(store.metas.borrow().contains_key("demo"), "change not moved (mark={mark})");
        assert!(store.archived_metas.borrow().is_empty(), "archive untouched (mark={mark})");
        assert!(store.canonical.borrow().is_empty(), "canon untouched (mark={mark})");
        assert_eq!(
            store.artifacts.borrow().get(&("demo".to_string(), "tasks.md".to_string())).unwrap(),
            TASKS,
            "tasks.md byte-identical (mark={mark})"
        );
        assert_eq!(*store.artifact_writes.borrow(), 0, "no write (mark={mark})");
    }
}

#[test]
fn new_artifact_on_corrupt_meta_refuses_without_default_schema_fallback() {
    // spec：壞 metadata 不得被解讀為預設 schema 而照常產出 artifact。
    let store = TestStore::with_meta("demo", BAD_META);
    let err = execute(
        &store,
        &ExecutionContext::default(),
        Command::NewArtifact {
            kind: "design".to_string(),
            capability: None,
            change: Some("demo".to_string()),
            content: None,
            force: false,
            new_capability: false,
        },
    )
    .expect_err("new artifact on corrupt meta must refuse");
    assert!(
        err.message.contains("speclink/changes/demo/.meta.yaml"),
        "error must name the metadata file: {}",
        err.message
    );
    assert!(store.artifacts.borrow().is_empty(), "no artifact created via default schema");
    assert_eq!(*store.artifact_writes.borrow(), 0);
}

#[test]
fn newcmd_gate_keeps_the_change_not_found_error() {
    // spec Scenario「change 不存在時維持既有錯誤」：主閘不得改變
    // 找不到 change 的錯誤碼與訊息。
    let store = TestStore::with_meta("demo", META);
    let err = execute(
        &store,
        &ExecutionContext::default(),
        Command::NewArtifact {
            kind: "spec".to_string(),
            capability: Some("brand-new-cap".to_string()),
            change: Some("no-such-change".to_string()),
            content: Some("## ADDED Requirements\n\n### Requirement: R1\n\nOk.\n".to_string()),
            force: false,
            new_capability: false,
        },
    )
    .expect_err("missing change must fail");
    assert_eq!(err.code, ErrorCode::NotFound);
    assert_eq!(err.message, "Change 'no-such-change' not found", "frozen CLI text");
}

// --- 不存在的主體：not_found，訊息沿用現行 CLI 文字 ---

#[test]
fn status_of_missing_change_is_not_found() {
    let store = TestStore::with_meta("demo", META);
    let err = execute(
        &store,
        &ExecutionContext::default(),
        Command::Status {
            change: Some("ghost".to_string()),
            schema: None,
        },
    )
    .expect_err("missing change must fail");
    assert_eq!(err.code, ErrorCode::NotFound);
    assert_eq!(err.code.as_str(), "not_found", "stable registry string");
    assert_eq!(err.message, "Change 'ghost' not found.", "frozen CLI text");
}

#[test]
fn validate_of_missing_change_is_not_found() {
    let store = TestStore::default();
    let err = execute(
        &store,
        &ExecutionContext::default(),
        Command::Validate {
            item: Some("ghost".to_string()),
            all: false,
            changes: false,
            specs: false,
            strict: false,
        },
    )
    .expect_err("missing change must fail");
    assert_eq!(err.code, ErrorCode::NotFound);
}

// --- spec「instructions 找不到產出物代號時列出可用的代號」---

fn instructions_of(store: &TestStore, artifact: &str, change: &str) -> Result<CommandOutcome, CommandError> {
    let ctx = ExecutionContext { workspace: Some(ghost_ws()), ..Default::default() };
    let cmd = Command::Instructions {
        artifact: Some(artifact.to_string()),
        change: Some(change.to_string()),
        schema: None,
    };
    execute(store, &ctx, cmd).map(|(outcome, _)| outcome)
}

#[test]
fn instructions_for_an_unknown_artifact_lists_the_ids_of_the_change_schema() {
    // Example「錯誤訊息的清單」每一列：(產出流程, 代號, 訊息全文)。
    let rows = [
        ("spec-driven", "specs/auth", "Artifact 'specs/auth' not found in schema. Use proposal, design, specs, tasks, or apply"),
        ("spec-driven", "spec", "Artifact 'spec' not found in schema. Use proposal, design, specs, tasks, or apply"),
        ("no-spec-change", "specs", "Artifact 'specs' not found in schema. Use proposal, design, tasks, or apply"),
    ];
    for (schema, artifact, want) in rows {
        let store = TestStore::with_meta("demo", &format!("schema: {schema}\n"));
        let err = instructions_of(&store, artifact, "demo").expect_err("unknown artifact id must fail");
        assert_eq!(err.code, ErrorCode::NotFound, "{schema} {artifact}");
        assert_eq!(err.message, want, "{schema} {artifact}");
    }
}

#[test]
fn instructions_for_a_listed_artifact_or_apply_still_answer() {
    let store = TestStore::with_meta("demo", META);
    match instructions_of(&store, "specs", "demo").expect("specs answers") {
        CommandOutcome::Instructions(InstructionsOutcome::Artifact(p)) => assert_eq!(p.artifact_id, "specs"),
        other => panic!("expected the specs payload, got {other:?}"),
    }
    // Scenario「其他產出物的指示沒有名稱的規則」的條件：規格語言是 tw。
    *store.workflow_config.borrow_mut() = Some("spec_locale: tw\n".to_string());
    match instructions_of(&store, "apply", "demo").expect("apply answers") {
        CommandOutcome::Instructions(InstructionsOutcome::Apply(p)) => {
            let instruction = p.instruction.expect("the built-in schema has an apply instruction");
            assert!(!instruction.contains("Requirement and scenario names are prose"), "{instruction}");
        }
        other => panic!("expected the apply payload, got {other:?}"),
    }
}

#[test]
fn the_unknown_artifact_message_names_apply_once_whatever_the_schema_defines() {
    let message = |schema: &Schema| artifact_not_found("x", schema).message;
    let mut schema = crate::schema::spec_driven();
    schema.artifacts.retain(|a| a.id == "proposal");
    assert_eq!(message(&schema), "Artifact 'x' not found in schema. Use proposal, or apply");
    // 產出流程有代號叫 apply 的產出物：apply 只列一次。
    schema.artifacts[0].id = "apply".to_string();
    assert_eq!(message(&schema), "Artifact 'x' not found in schema. Use apply");
    // 產出流程沒有定義任何產出物：只剩 apply，不印空的清單。
    schema.artifacts.clear();
    assert_eq!(message(&schema), "Artifact 'x' not found in schema. Use apply");
}

#[test]
fn instructions_for_a_missing_change_keep_the_change_not_found_error() {
    let store = TestStore::with_meta("demo", META);
    let err = instructions_of(&store, "specs/auth", "ghost").expect_err("missing change must fail");
    assert_eq!(err.code, ErrorCode::NotFound);
    assert!(err.message.contains("Change 'ghost' not found"), "{}", err.message);
    assert!(!err.message.contains("Use proposal"), "{}", err.message);
}

// --- auto-detect 語意：零與多個 active change ---

#[test]
fn status_with_no_changes_is_not_found_with_the_informational_text() {
    let store = TestStore::default();
    let err = execute(&store, &ExecutionContext::default(), Command::Status { change: None, schema: None })
        .expect_err("no changes must fail resolution");
    assert_eq!(err.code, ErrorCode::NotFound);
    assert_eq!(
        err.message,
        "No active changes. Create one with: speclink new change <name>"
    );
    assert!(err.is_no_active_changes(), "the failure is recognizable by type");

    let named = execute(
        &store,
        &ExecutionContext::default(),
        Command::Status { change: Some("ghost".to_string()), schema: None },
    )
    .expect_err("a missing named change fails");
    assert_eq!(named.code, ErrorCode::NotFound);
    assert!(!named.is_no_active_changes(), "another not_found is not this case");
}

#[test]
fn status_with_multiple_changes_is_invalid_argv_naming_candidates() {
    let store = TestStore::with_meta("alpha", META);
    store.metas.borrow_mut().insert("beta".to_string(), META.to_string());
    let err = execute(&store, &ExecutionContext::default(), Command::Status { change: None, schema: None })
        .expect_err("ambiguous auto-detect must fail");
    assert_eq!(err.code, ErrorCode::InvalidArgv);
    assert!(
        err.message.starts_with("Multiple changes found. Use --change to specify one:"),
        "frozen CLI wording: {}",
        err.message
    );
    assert!(err.message.contains("alpha") && err.message.contains("beta"));
}

// --- 穩定錯誤碼註冊表：碼字串值域固定 ---

#[test]
fn error_code_registry_strings_are_stable() {
    assert_eq!(ErrorCode::InvalidArgv.as_str(), "invalid_argv");
    assert_eq!(ErrorCode::NotFound.as_str(), "not_found");
    assert_eq!(ErrorCode::InvalidConfig.as_str(), "invalid_config");
    assert_eq!(ErrorCode::Refused.as_str(), "refused");
    assert_eq!(ErrorCode::Error.as_str(), "error");
}

// --- 內容格式錯誤：invalid_argv，訊息沿用現行 CLI 文字 ---

#[test]
fn malformed_artifact_content_is_invalid_argv_with_the_cli_message() {
    // spec「內容格式錯誤歸類為 invalid_argv」：呼叫者送入的內容不合格式不得
    // 落入 error（server 會轉成 500）；訊息逐字等於 CLI 印出的文字。
    let cases = [
        ("tasks", "## 1. Work\n\n- [x] 1.1 done already\n", "Tasks must contain at least one checkbox (- [ ])"),
        ("proposal", "## Background\n\nNo required heading.\n", "Proposal must contain a ## Why, ## Problem, or ## Summary section"),
    ];
    for (kind, content, message) in cases {
        let store = TestStore::with_meta("demo", META);
        let err = execute(
            &store,
            &ExecutionContext::default(),
            Command::NewArtifact {
                kind: kind.to_string(),
                capability: None,
                change: Some("demo".to_string()),
                content: Some(content.to_string()),
                force: false,
                new_capability: false,
            },
        )
        .expect_err("malformed content must be refused");
        assert_eq!(err.code, ErrorCode::InvalidArgv, "{kind}: {}", err.message);
        assert_eq!(err.message, message, "{kind}: frozen CLI text");
        assert_eq!(*store.artifact_writes.borrow(), 0, "{kind}: nothing written");
    }
}

#[test]
fn round_without_scope_line_is_invalid_argv_with_the_cli_message() {
    let store = TestStore::with_meta("demo", META);
    store.put_artifact("demo", "tasks.md", "- [x] 1 a\n");
    let err = execute(
        &store,
        &ExecutionContext::default(),
        Command::ReviewAddRound {
            change: "demo".to_string(),
            content: "- [WARNING] src/lib.rs — no scope line\n".to_string(),
        },
    )
    .expect_err("a round without **Scope**: must be refused");
    assert_eq!(err.code, ErrorCode::InvalidArgv, "{}", err.message);
    assert_eq!(
        err.message,
        "round content must contain a `**Scope**:` line listing the files reviewed",
        "frozen CLI text"
    );
    assert_eq!(*store.artifact_writes.borrow(), 0, "no ticket written");
}

#[test]
fn round_out_of_phase_sequence_is_invalid_argv_with_the_cli_message() {
    // 輪的 `**Phase**:` 與工單狀態不符，也是呼叫端送入的輪內容不合格式。
    let store = TestStore::with_meta("demo", META);
    store.put_artifact("demo", "tasks.md", "- [x] 1 a\n");
    let round = |phase: &str| Command::ReviewAddRound {
        change: "demo".to_string(),
        content: format!(
            "**Phase**: {phase}\n**Patch**: sha256:{}\n**Scope**: src/lib.rs\n",
            "a".repeat(64)
        ),
    };

    let err = execute(&store, &ExecutionContext::default(), round("validation"))
        .expect_err("a validation round needs an existing ticket");
    assert_eq!(err.code, ErrorCode::InvalidArgv, "{}", err.message);
    assert_eq!(
        err.message,
        "a validation round needs an existing ticket to validate — the first structured round is discovery",
        "frozen CLI text"
    );
    assert_eq!(*store.artifact_writes.borrow(), 0, "no ticket written");

    ok(&store, round("discovery"));
    let err = execute(&store, &ExecutionContext::default(), round("discovery"))
        .expect_err("a second discovery round must be refused");
    assert_eq!(err.code, ErrorCode::InvalidArgv, "{}", err.message);
    assert_eq!(
        err.message,
        "the ticket already carries a structured round — subsequent structured rounds must be validation",
        "frozen CLI text"
    );
}

// === 變更型動詞的領域事件（spec: 變更型動詞的領域事件） ===

/// Ghost workspace: nonexistent root — git probes fail soft, no snapshot
/// or touched-record files are written (same pattern as archive/discard tests).
fn ghost_ws() -> Workspace {
    Workspace {
        root: std::env::temp_dir().join("speclink-command-test-ghost-root"),
        spec_dir_name: "openspec".to_string(),
    }
}

/// Execute expecting success; returns (outcome, events).
fn ok(
    store: &TestStore,
    cmd: Command,
) -> (CommandOutcome, Vec<DomainEvent>) {
    let ctx = ExecutionContext { workspace: Some(ghost_ws()), ..Default::default() };
    execute(store, &ctx, cmd).expect("command succeeds")
}

fn kinds(events: &[DomainEvent]) -> Vec<&'static str> {
    events.iter().map(|e| e.kind()).collect()
}

#[test]
fn discuss_search_is_a_query_that_returns_hits_and_no_events() {
    // Spec「動詞覆蓋與跨入口一致性」：discuss search 為唯讀查詢動詞，不發領域事件。
    let store = TestStore::with_live_discussion(
        "drawer-scope",
        "---\ntopic: Drawer scope\nslug: drawer-scope\nstatus: open\ncreated: 2026-07-01\n---\n\n\
             ## Rounds\n\n### Round 1 — interview (2026-07-01)\n\n**Ruled out**: drawer flag\n\n## Conclusion\n",
    );
    let (outcome, events) =
        ok(&store, Command::DiscussSearch { terms: vec!["drawer".to_string()] });
    let hits: Vec<crate::discuss::DiscussionHit> =
        outcome.try_into().expect("search outcome carries hits");
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].info.slug, "drawer-scope");
    assert_eq!(hits[0].matches.len(), 3, "topic, slug and the ruled-out line");
    assert!(events.is_empty(), "search is a query and never produces events");

    let err = execute(
        &store,
        &ExecutionContext { workspace: Some(ghost_ws()), ..Default::default() },
        Command::DiscussSearch { terms: vec![" ".to_string()] },
    )
    .unwrap_err();
    assert_eq!(err.code, ErrorCode::InvalidArgv, "blank keywords are refused: {err}");
}

#[test]
fn new_change_from_discussion_fails_before_the_change_lands_when_the_record_cannot_take_the_link() {
    // review Round 2：與 discuss::promote 同形——記錄無處插 promoted_to 時，change 目錄不得先落地。
    let unclosed = "---\ntopic: x\nslug: x\nstatus: concluded\n";
    let store = TestStore::with_live_discussion("x", unclosed);
    let err = execute(
        &store,
        &ExecutionContext { workspace: Some(ghost_ws()), ..Default::default() },
        Command::NewChange {
            name: "cut-x".to_string(),
            description: None,
            schema: None,
            agent: None,
            from_discussion: Some("x".to_string()),
            last: false,
            fields: Default::default(),
        },
    )
    .unwrap_err();
    assert!(err.to_string().contains("not closed"), "err: {err}");
    assert!(!store.change_exists("cut-x"), "沒有半成品 change");
    assert_eq!(store.discussion("x"), unclosed);
}

#[test]
fn new_change_reports_exactly_one_change_created_event() {
    // Spec scenario 建立變更回報 change-created.
    let store = TestStore::default();
    let (_, events) = ok(
        &store,
        Command::NewChange {
            name: "add-auth".to_string(),
            description: None,
            schema: None,
            agent: None,
            from_discussion: None,
            last: false,
            fields: Default::default(),
        },
    );
    assert_eq!(events.len(), 1, "exactly one event");
    match &events[0] {
        DomainEvent::ChangeCreated { change, occurred_at } => {
            assert_eq!(change, "add-auth", "subject is the change name");
            assert!(
                *occurred_at <= chrono::Utc::now(),
                "occurredAt is a UTC timestamp of the execution"
            );
        }
        other => panic!("expected change-created, got {other:?}"),
    }
}

#[test]
fn failed_new_change_produces_no_events_and_frozen_message() {
    // Spec scenario 失敗的命令不產生事件 (the Err arm carries no events by type).
    let store = TestStore::with_meta("demo", META);
    let err = execute(
        &store,
        &ExecutionContext { workspace: Some(ghost_ws()), ..Default::default() },
        Command::NewChange {
            name: "demo".to_string(),
            description: None,
            schema: None,
            agent: None,
            from_discussion: None,
            last: false,
            fields: Default::default(),
        },
    )
    .expect_err("duplicate name must fail");
    assert_eq!(err.code, ErrorCode::Error);
    assert_eq!(err.message, "Change 'demo' already exists.");
}

#[test]
fn new_artifact_reports_artifact_created() {
    let store = TestStore::with_meta("demo", META);
    let (_, events) = ok(
        &store,
        Command::NewArtifact {
            kind: "proposal".to_string(),
            capability: None,
            change: Some("demo".to_string()),
            content: Some("## Why\n\nDemo.\n".to_string()),
            force: false,
            new_capability: false,
        },
    );
    assert_eq!(kinds(&events), ["artifact-created"]);
    match &events[0] {
        DomainEvent::ArtifactCreated { change, artifact, .. } => {
            assert_eq!(change, "demo");
            assert_eq!(artifact, "proposal");
        }
        other => panic!("expected artifact-created, got {other:?}"),
    }
}

#[test]
fn task_done_reports_task_completed() {
    let store = TestStore::with_meta("demo", META);
    store.put_artifact("demo", "tasks.md", "- [ ] 1.1 Do the thing\n");
    let (_, events) = ok(
        &store,
        Command::TaskDone {
            task_id: "1".to_string(),
            change: Some("demo".to_string()),
            touched_files: None,
            head_commit: None,
        },
    );
    assert_eq!(kinds(&events), ["task-completed"]);
    match &events[0] {
        DomainEvent::TaskCompleted { change, task_id, .. } => {
            assert_eq!(change, "demo");
            assert!(task_id.starts_with("tsk_"), "event carries the stamped stable id: {task_id}");
        }
        other => panic!("expected task-completed, got {other:?}"),
    }
}

#[test]
fn already_done_task_produces_no_event() {
    // No state changed → no event; the outcome carries the `already` fact
    // for the entry point's own presentation (CLI error, GUI idempotence).
    let store = TestStore::with_meta("demo", META);
    store.put_artifact("demo", "tasks.md", "- [x] 1.1 Done already\n");
    let (outcome, events) = ok(
        &store,
        Command::TaskDone {
            task_id: "1".to_string(),
            change: Some("demo".to_string()),
            touched_files: None,
            head_commit: None,
        },
    );
    assert!(events.is_empty(), "no event when nothing changed");
    match outcome {
        CommandOutcome::TaskDone(o) => assert!(o.already),
        other => panic!("expected a task-done outcome, got {other:?}"),
    }
}

#[test]
fn task_undone_reports_task_uncompleted() {
    // 覆蓋表: task undone → task-uncompleted.
    let store = TestStore::with_meta("demo", META);
    store.put_artifact("demo", "tasks.md", "- [x] 1.1 Do the thing\n");
    let (_, events) = ok(
        &store,
        Command::TaskUndone {
            task_id: "1".to_string(),
            change: Some("demo".to_string()),
        },
    );
    assert_eq!(kinds(&events), ["task-uncompleted"]);
}

#[test]
fn a_task_flip_refuses_a_change_name_that_is_a_path() {
    // A folder with a tasks.md outside the active changes (an archived change,
    // a neighbour of the project) is no change, and stays as it is.
    const TASKS: &str = "- [ ] 1.1 a\n- [x] 1.2 b\n";
    for name in ["../../outside", "archive/2026-01-01-old", "a\\b", "c:d"] {
        let store = TestStore::with_meta(name, META);
        store.put_artifact(name, "tasks.md", TASKS);
        for flip in [
            Command::TaskDone {
                task_id: "1".to_string(),
                change: Some(name.to_string()),
                touched_files: Some(vec!["a.rs".to_string()]),
                head_commit: None,
            },
            Command::TaskUndone { task_id: "2".to_string(), change: Some(name.to_string()) },
        ] {
            let ctx = ExecutionContext { workspace: Some(ghost_ws()), ..Default::default() };
            let error = execute(&store, &ctx, flip).expect_err(name);
            assert_eq!(error.message, format!("invalid change name: {name}"));
        }
        assert_eq!(store.read_artifact(name, "tasks.md").as_deref(), Some(TASKS));
        assert_eq!(store.meta(name), META);
        assert!(store.evidence.borrow().is_empty(), "{name}: no evidence record");
    }
}

// --- 蓋章時機（spec task-identity: 產出全檔蓋章、task done 單行補章）---

#[test]
fn new_artifact_tasks_stamps_every_task_line() {
    let store = TestStore::with_meta("demo", META);
    ok(
        &store,
        Command::NewArtifact {
            kind: "tasks".to_string(),
            capability: None,
            change: Some("demo".to_string()),
            content: Some(
                "## 1. Group\n\n- [ ] 1.1 first\n- [ ] 1.2 second\n- [x] 1.3 third\n"
                    .to_string(),
            ),
            force: false,
            new_capability: false,
        },
    );
    let written = store.read_artifact("demo", "tasks.md").unwrap();
    let tasks = crate::tasks::parse(&written);
    assert_eq!(tasks.len(), 3);
    assert!(tasks.iter().all(|t| t.stable_id.is_some()), "every task carries an id: {written}");
    let mut ids: Vec<String> = tasks.iter().filter_map(|t| t.stable_id.clone()).collect();
    ids.sort();
    ids.dedup();
    assert_eq!(ids.len(), 3, "ids must be unique");
    assert_eq!(tasks[0].description, "1.1 first");
    assert_eq!(tasks[1].description, "1.2 second");
    assert_eq!(tasks[2].description, "1.3 third");
}

#[test]
fn task_done_on_unstamped_file_touches_only_the_target_line() {
    const TASKS: &str = "## 1. Group\n\n- [ ] 1.1 first\n- [ ] 1.2 second\n- [ ] 1.3 third\n";
    let store = TestStore::with_meta("demo", META);
    store.put_artifact("demo", "tasks.md", TASKS);
    ok(&store, Command::TaskDone { task_id: "3".to_string(), change: Some("demo".to_string()), touched_files: None, head_commit: None });
    let written = store.read_artifact("demo", "tasks.md").unwrap();
    let orig: Vec<&str> = TASKS.lines().collect();
    let new: Vec<&str> = written.lines().collect();
    assert_eq!(orig.len(), new.len());
    for (i, (o, n)) in orig.iter().zip(&new).enumerate() {
        if i == 4 {
            assert!(
                n.starts_with("- [x] 1.3 third <!-- speclink-task:tsk_"),
                "target must be checked and stamped: {n}"
            );
        } else {
            assert_eq!(o, n, "line {i} must stay byte-identical");
        }
    }
    let stamped_id =
        crate::tasks::parse(&written)[2].stable_id.clone().expect("target gained an id");
    assert!(stamped_id.starts_with("tsk_"));
}

#[test]
fn task_undone_never_stamps() {
    let store = TestStore::with_meta("demo", META);
    store.put_artifact("demo", "tasks.md", "- [x] 1.1 first\n");
    ok(&store, Command::TaskUndone { task_id: "1".to_string(), change: Some("demo".to_string()) });
    assert_eq!(
        store.read_artifact("demo", "tasks.md").unwrap(),
        "- [ ] 1.1 first\n",
        "undone flips without stamping"
    );
}

// --- 雙值域定址、重複拒絕與事件載荷（spec task-identity）---

const TID_A: &str = "tsk_01ARZ3NDEKTSV4RRFFQ69G5FAV";
const TID_B: &str = "tsk_01BX5ZZKBKACTAV9WEVGEMMVRZ";

#[test]
fn stable_id_addressing_hits_the_original_task_after_reorder() {
    let store = TestStore::with_meta("demo", META);
    // 「1.2 beta」原為第 2 任務、帶 ID；重排後移到末位，第 2 位改為 gamma。
    store.put_artifact(
        "demo",
        "tasks.md",
        &format!("- [ ] 1.1 alpha\n- [ ] 1.3 gamma\n- [ ] 1.2 beta <!-- speclink-task:{TID_B} -->\n"),
    );
    let (outcome, _) = ok(
        &store,
        Command::TaskDone { task_id: TID_B.to_string(), change: Some("demo".to_string()), touched_files: None, head_commit: None },
    );
    match outcome {
        CommandOutcome::TaskDone(o) => {
            assert_eq!(o.description, "1.2 beta", "stable id must hit the original task");
            assert!(!o.already);
        }
        other => panic!("expected a task-done outcome, got {other:?}"),
    }
    let (outcome, _) = ok(
        &store,
        Command::TaskDone { task_id: "2".to_string(), change: Some("demo".to_string()), touched_files: None, head_commit: None },
    );
    match outcome {
        CommandOutcome::TaskDone(o) => {
            assert_eq!(o.description, "1.3 gamma", "ordinal must hit the task now in slot 2");
        }
        other => panic!("expected a task-done outcome, got {other:?}"),
    }
}

#[test]
fn unknown_stable_id_errors_symmetric_to_out_of_range() {
    let store = TestStore::with_meta("demo", META);
    store.put_artifact("demo", "tasks.md", "- [ ] 1.1 a\n- [x] 1.2 b\n");
    let ctx = ExecutionContext { workspace: Some(ghost_ws()), ..Default::default() };
    let ordinal_err = execute(
        &store,
        &ctx,
        Command::TaskDone { task_id: "9".to_string(), change: Some("demo".to_string()), touched_files: None, head_commit: None },
    )
    .expect_err("out-of-range ordinal must fail");
    assert_eq!(ordinal_err.message, "Task 9 not found (total: 2)");
    let id_err = execute(
        &store,
        &ctx,
        Command::TaskDone {
            task_id: "tsk_01NOPE0000000000000000000ial".to_string(),
            change: Some("demo".to_string()),
            touched_files: None,
            head_commit: None,
        },
    )
    .expect_err("unknown stable id must fail");
    assert_eq!(
        id_err.message,
        "Task tsk_01NOPE0000000000000000000ial not found (total: 2)",
        "unknown id error is symmetric to out-of-range"
    );
    assert_eq!(id_err.code, ordinal_err.code, "same error shape as out-of-range");
    let undone_err = execute(
        &store,
        &ctx,
        Command::TaskUndone {
            task_id: "tsk_01NOPE0000000000000000000ial".to_string(),
            change: Some("demo".to_string()),
        },
    )
    .expect_err("unknown stable id must fail for undone too");
    assert_eq!(undone_err.message, "Task tsk_01NOPE0000000000000000000ial not found (total: 2)");
    assert_eq!(*store.artifact_writes.borrow(), 0, "failed addressing writes nothing");
}

#[test]
fn duplicate_stable_ids_refuse_task_verbs_naming_the_value() {
    let dup_md = format!(
        "- [ ] 1.1 a <!-- speclink-task:{TID_A} -->\n- [x] 1.2 b <!-- speclink-task:{TID_A} -->\n"
    );
    let store = TestStore::with_meta("demo", META);
    store.put_artifact("demo", "tasks.md", &dup_md);
    let ctx = ExecutionContext { workspace: Some(ghost_ws()), ..Default::default() };
    let done_err = execute(
        &store,
        &ctx,
        Command::TaskDone { task_id: TID_A.to_string(), change: Some("demo".to_string()), touched_files: None, head_commit: None },
    )
    .expect_err("duplicate ids must refuse task done");
    assert!(
        done_err.message.contains(TID_A),
        "error must name the duplicate value: {}",
        done_err.message
    );
    let undone_err = execute(
        &store,
        &ctx,
        Command::TaskUndone { task_id: "2".to_string(), change: Some("demo".to_string()) },
    )
    .expect_err("duplicate ids must refuse task undone regardless of addressing");
    assert!(undone_err.message.contains(TID_A));
    assert_eq!(
        store.read_artifact("demo", "tasks.md").unwrap(),
        dup_md,
        "refusal leaves tasks.md byte-identical"
    );
    assert_eq!(*store.artifact_writes.borrow(), 0, "refusal writes nothing");
}

#[test]
fn task_completed_event_carries_the_stable_id() {
    let store = TestStore::with_meta("demo", META);
    store.put_artifact("demo", "tasks.md", &format!("- [ ] 1.1 a <!-- speclink-task:{TID_A} -->\n"));
    let (_, events) = ok(
        &store,
        Command::TaskDone { task_id: "1".to_string(), change: Some("demo".to_string()), touched_files: None, head_commit: None },
    );
    match &events[0] {
        DomainEvent::TaskCompleted { task_id, .. } => assert_eq!(task_id, TID_A),
        other => panic!("expected task-completed, got {other:?}"),
    }
}

#[test]
fn task_done_carries_host_injected_touched_files_into_the_event() {
    // spec verify-evidence「遠端 task done 攜檔案後 evidence 可查」的事件面：
    // Host 在邊界解析好的候選一路走到 task-completed payload，且同一份清單
    // 落進 evidence 記錄——事件是流、記錄是狀態，兩條都得有。
    let store = TestStore::with_meta("demo", META);
    store.put_artifact("demo", "tasks.md", &format!("- [ ] 1.1 a <!-- speclink-task:{TID_A} -->\n"));
    let (_, events) = ok(
        &store,
        Command::TaskDone {
            task_id: "1".to_string(),
            change: Some("demo".to_string()),
            touched_files: Some(vec!["src/wire.rs".to_string()]),
            head_commit: None,
        },
    );
    match &events[0] {
        DomainEvent::TaskCompleted { touched_files, .. } => {
            assert_eq!(touched_files, &vec!["src/wire.rs".to_string()]);
        }
        other => panic!("expected task-completed, got {other:?}"),
    }
    let rec = crate::tasks::TouchedRecord::load(&store, "demo");
    assert_eq!(rec.all_files(), vec!["src/wire.rs".to_string()]);
}

#[test]
fn task_done_without_injected_files_carries_no_touched_files() {
    // 無候選不偽造：payload 未攜帶時事件的 touchedFiles 為空，而非補一份
    // 猜來的清單。
    let store = TestStore::with_meta("demo", META);
    store.put_artifact("demo", "tasks.md", &format!("- [ ] 1.1 a <!-- speclink-task:{TID_A} -->\n"));
    let (_, events) = ok(
        &store,
        Command::TaskDone {
            task_id: "1".to_string(),
            change: Some("demo".to_string()),
            touched_files: None,
            head_commit: None,
        },
    );
    match &events[0] {
        DomainEvent::TaskCompleted { touched_files, .. } => {
            assert!(touched_files.is_empty(), "nothing to attribute, nothing recorded");
        }
        other => panic!("expected task-completed, got {other:?}"),
    }
    assert_eq!(store.read_evidence("demo"), None);
}

#[test]
fn task_completed_event_on_unstamped_task_carries_the_fresh_id() {
    let store = TestStore::with_meta("demo", META);
    store.put_artifact("demo", "tasks.md", "- [ ] 1.1 a\n");
    let (_, events) = ok(
        &store,
        Command::TaskDone { task_id: "1".to_string(), change: Some("demo".to_string()), touched_files: None, head_commit: None },
    );
    let written = store.read_artifact("demo", "tasks.md").unwrap();
    let fresh = crate::tasks::parse(&written)[0]
        .stable_id
        .clone()
        .expect("done stamps the target line");
    match &events[0] {
        DomainEvent::TaskCompleted { task_id, .. } => {
            assert_eq!(task_id, &fresh, "event carries the id stamped by this very write");
        }
        other => panic!("expected task-completed, got {other:?}"),
    }
}

#[test]
fn task_uncompleted_event_id_is_stable_id_or_ordinal_string() {
    let store = TestStore::with_meta("demo", META);
    store.put_artifact(
        "demo",
        "tasks.md",
        &format!("- [x] 1.1 a <!-- speclink-task:{TID_A} -->\n- [x] 1.2 b\n"),
    );
    let (_, events) = ok(
        &store,
        Command::TaskUndone { task_id: "1".to_string(), change: Some("demo".to_string()) },
    );
    match &events[0] {
        DomainEvent::TaskUncompleted { task_id, .. } => assert_eq!(task_id, TID_A),
        other => panic!("expected task-uncompleted, got {other:?}"),
    }
    let (_, events) = ok(
        &store,
        Command::TaskUndone { task_id: "2".to_string(), change: Some("demo".to_string()) },
    );
    match &events[0] {
        DomainEvent::TaskUncompleted { task_id, .. } => {
            assert_eq!(task_id, "2", "undone on an unstamped task falls back to the ordinal string");
        }
        other => panic!("expected task-uncompleted, got {other:?}"),
    }
}

#[test]
fn claim_on_the_fs_store_is_an_error_without_events() {
    // claim is remote-store-only; the fs path refuses with the frozen text.
    // Its event mapping (change-claimed) is asserted in the kind table below.
    let store = TestStore::with_meta("demo", META);
    let err = execute(
        &store,
        &ExecutionContext { workspace: Some(ghost_ws()), ..Default::default() },
        Command::Claim { name: "demo".to_string() },
    )
    .expect_err("claim must refuse on a plain store");
    assert_eq!(err.code, ErrorCode::Error);
    assert_eq!(
        err.message,
        "claim requires a remote store — this project uses the local fs store"
    );
}

// --- claim:團隊模式 store 的認領語意(change-lifecycle「認領標記欄位」)---

/// 認領測試共用的既有 meta:含建立欄位與 board_rank,用來釘「既有欄位
/// 逐字元保留」。
const CLAIM_META: &str =
    "schema: spec-driven\ncreated: 2026-07-01\ncreated_by: Base Line <base@example.com>\nboard_rank: n\n";

fn claim_ctx(actor: &str) -> ExecutionContext {
    ExecutionContext {
        actor: Some(actor.to_string()),
        workspace: Some(ghost_ws()),
        ..Default::default()
    }
}

fn claim(store: &TestStore, actor: &str) -> Result<(CommandOutcome, Vec<DomainEvent>), CommandError> {
    execute(store, &claim_ctx(actor), Command::Claim { name: "demo".to_string() })
}

#[test]
fn first_claim_on_a_team_store_stamps_the_owner_and_reports_change_claimed() {
    let store = TestStore::team_with_meta("demo", CLAIM_META);
    let (outcome, events) = claim(&store, "Alice <a@example.com>").expect("first claim succeeds");

    match &outcome {
        CommandOutcome::Claim(o) => {
            assert_eq!(o.name, "demo");
            assert_eq!(o.claimed_by.as_deref(), Some("Alice <a@example.com>"));
            assert!(o.claimed, "the first claim is the one that stamps");
        }
        other => panic!("expected a claim outcome, got {other:?}"),
    }
    assert_eq!(kinds(&events), ["change-claimed"]);

    let meta = store.meta("demo");
    assert!(
        meta.starts_with(CLAIM_META),
        "existing meta fields survive byte-for-byte: {meta}"
    );
    let parsed = crate::model::ChangeMeta::from_text(Some(&meta)).expect("stamped meta parses");
    assert_eq!(parsed.claimed_by.as_deref(), Some("Alice <a@example.com>"));
    // claimed_at 保留寫入時的完整時戳（不截成日期）。
    let at = parsed.claimed_at.as_deref().expect("claimed_at is recorded");
    chrono::DateTime::parse_from_rfc3339(at).expect("claimed_at reads back as the stamp it was written as");
    assert_eq!(*store.meta_writes.borrow(), 1, "exactly one meta write");
}

/// A claim by `actor` that also carries the host's stable identifier.
fn claim_as(store: &TestStore, actor: &str, id: Option<&str>) -> Result<(CommandOutcome, Vec<DomainEvent>), CommandError> {
    let ctx = ExecutionContext { actor_id: id.map(str::to_string), ..claim_ctx(actor) };
    execute(store, &ctx, Command::Claim { name: "demo".to_string() })
}

fn claimed_by_of(outcome: &CommandOutcome) -> (Option<&str>, bool) {
    match outcome {
        CommandOutcome::Claim(o) => (o.claimed_by.as_deref(), o.claimed),
        other => panic!("expected a claim outcome, got {other:?}"),
    }
}

#[test]
fn a_claim_identifier_yaml_reads_as_another_type_reads_back_the_same() {
    // change-and-discussion-list-fields D11：`null` 這類識別加上引號寫出，show 讀回原字串。
    let store = TestStore::team_with_meta("demo", CLAIM_META);
    claim_as(&store, "Alice", Some("null")).expect("first claim succeeds");
    assert!(store.meta("demo").contains("claimed_by_id: \"null\"\n"), "{}", store.meta("demo"));
    let claimed = shown(&store, "demo").claimed.expect("a claim record");
    assert_eq!(claimed.by_id.as_deref(), Some("null"));
    // The same identifier is still the same person.
    let (again, _) = claim_as(&store, "Alice Chen", Some("null")).expect("the holder is recognized");
    assert_eq!(claimed_by_of(&again), (Some("Alice"), false));
}

#[test]
fn a_claim_with_an_identifier_records_it_and_judges_the_owner_by_it() {
    // change-lifecycle「認領標記欄位」：帶識別的認領以識別判斷身分。
    let store = TestStore::team_with_meta("demo", CLAIM_META);
    let (first, _) = claim_as(&store, "Alice", Some("u_1")).expect("first claim succeeds");
    assert_eq!(claimed_by_of(&first), (Some("Alice"), true));
    let stamped = store.meta("demo");
    assert!(stamped.contains("claimed_by: Alice\n"), "{stamped}");
    assert!(stamped.contains("claimed_by_id: u_1\n"), "{stamped}");
    assert!(stamped.contains("claimed_at: "), "{stamped}");

    // Same name, another identifier: another person.
    let err = claim_as(&store, "Alice", Some("u_2")).expect_err("another identifier is refused");
    assert_eq!(err.code, ErrorCode::Refused);
    assert!(err.message.contains("Alice"), "{}", err.message);
    assert_eq!(store.meta("demo"), stamped, "meta unchanged");

    // Same identifier, a new name: the same person.
    let (renamed, events) = claim_as(&store, "Alice Chen", Some("u_1")).expect("the holder is recognized");
    assert_eq!(claimed_by_of(&renamed), (Some("Alice"), false), "the recorded holder stays");
    assert!(events.is_empty());
    assert_eq!(store.meta("demo"), stamped, "zero writes");
    assert_eq!(*store.meta_writes.borrow(), 1, "only the first claim wrote");
}

#[test]
fn a_claim_without_an_identifier_still_compares_the_display_name() {
    // 任一方沒有識別時比對 actor：meta 有 claimed_by_id 但呼叫沒有識別。
    let held = format!(
        "{CLAIM_META}claimed_at: 2026-11-12T10:00:00+08:00\nclaimed_by: Alice <a@example.com>\nclaimed_by_id: u_1\n"
    );
    let store = TestStore::team_with_meta("demo", &held);
    let (same, events) = claim_as(&store, "Alice <a@example.com>", None).expect("the same name is the holder");
    assert_eq!(claimed_by_of(&same), (Some("Alice <a@example.com>"), false));
    assert!(events.is_empty());
    let err = claim_as(&store, "Bob <b@example.com>", None).expect_err("another name is refused");
    assert_eq!(err.code, ErrorCode::Refused);
    assert_eq!(store.meta("demo"), held, "meta unchanged");
    assert_eq!(*store.meta_writes.borrow(), 0);

    // The call has an identifier but the meta has none: names are compared.
    let unkeyed = TestStore::team_with_meta(
        "demo",
        &format!("{CLAIM_META}claimed_at: 2026-11-12T10:00:00+08:00\nclaimed_by: Alice\n"),
    );
    let (by_name, _) = claim_as(&unkeyed, "Alice", Some("u_9")).expect("the same name is the holder");
    assert_eq!(claimed_by_of(&by_name), (Some("Alice"), false));
    assert_eq!(*unkeyed.meta_writes.borrow(), 0);
}

#[test]
fn claim_writes_claimed_at_as_an_offset_stamp() {
    let store = TestStore::team_with_meta("demo", CLAIM_META);
    claim(&store, "Alice <a@example.com>").expect("first claim succeeds");
    crate::util::offset_stamp_line(&store.meta("demo"), "claimed_at");
}

#[test]
fn repeat_claim_by_the_same_actor_is_idempotent_with_no_write_and_no_event() {
    let store = TestStore::team_with_meta("demo", CLAIM_META);
    claim(&store, "Alice <a@example.com>").expect("first claim succeeds");
    let first_stamp = store.meta("demo");

    let (outcome, events) = claim(&store, "Alice <a@example.com>").expect("repeat claim succeeds");
    match &outcome {
        CommandOutcome::Claim(o) => {
            assert_eq!(o.claimed_by.as_deref(), Some("Alice <a@example.com>"));
            assert!(!o.claimed, "the repeat claim reports no new stamp");
        }
        other => panic!("expected a claim outcome, got {other:?}"),
    }
    assert!(events.is_empty(), "an idempotent pass states no mutation");
    assert_eq!(store.meta("demo"), first_stamp, "the first stamp survives verbatim");
    assert_eq!(*store.meta_writes.borrow(), 1, "no second meta write");
}

#[test]
fn repeat_claim_by_an_actor_whose_identity_needs_quoting_is_still_idempotent() {
    // `yaml_scalar` 把含 `:` 的身分包上引號寫入；讀回比對必須解引號，否則本人會被
    // 當成他人而遭拒。拒絕訊息指名的持有人也是解引號後的原字串。
    let store = TestStore::team_with_meta("demo", CLAIM_META);
    let actor = "Alice: dev <a@example.com>";
    claim(&store, actor).expect("first claim succeeds");
    assert!(
        store.meta("demo").contains("claimed_by: \"Alice: dev <a@example.com>\"\n"),
        "the identity is written quoted: {}",
        store.meta("demo")
    );
    let (outcome, events) = claim(&store, actor).expect("repeat claim by the holder succeeds");
    match &outcome {
        CommandOutcome::Claim(o) => {
            assert_eq!(o.claimed_by.as_deref(), Some(actor));
            assert!(!o.claimed, "the repeat claim reports no new stamp");
        }
        other => panic!("expected a claim outcome, got {other:?}"),
    }
    assert!(events.is_empty());
    assert_eq!(*store.meta_writes.borrow(), 1, "no second meta write");
    let err = claim(&store, "Bob <b@example.com>").expect_err("a held change refuses another claimant");
    assert!(
        err.message.contains("already claimed by Alice: dev <a@example.com> —"),
        "the refusal names the unquoted holder: {}",
        err.message
    );
}

#[test]
fn claim_by_another_actor_is_refused_naming_the_holder_and_writes_nothing() {
    let store = TestStore::team_with_meta("demo", CLAIM_META);
    claim(&store, "Alice <a@example.com>").expect("first claim succeeds");
    let held = store.meta("demo");

    let err = claim(&store, "Bob <b@example.com>").expect_err("a held change refuses another claimant");
    assert_eq!(err.code, ErrorCode::Refused);
    assert!(
        err.message.contains("Alice <a@example.com>"),
        "the refusal must name the current holder: {}",
        err.message
    );
    assert_eq!(store.meta("demo"), held, "the holder's stamp is untouched");
    assert_eq!(*store.meta_writes.borrow(), 1, "the refused claim writes nothing");
}

/// 只剩 claimed_at 的 meta:手刪 claimed_by 那一行就會留下這種半套標記。
const HALF_CLAIMED_META: &str =
    "schema: spec-driven\ncreated: 2026-07-01\nclaimed_at: 2026-07-02\n";

#[test]
fn claim_on_a_half_stamped_meta_is_refused_instead_of_duplicating_the_key() {
    // 認領章的兩個欄位一起寫,也必須一起判。半章 meta 若再追加一次,
    // claimed_at 會成為重複鍵而讓這個 change 永久無法解析——寧可拒絕。
    let store = TestStore::team_with_meta("demo", HALF_CLAIMED_META);
    let err = claim(&store, "Alice <a@example.com>").expect_err("a half stamp refuses");
    assert_eq!(err.code, ErrorCode::Refused);
    assert_eq!(store.meta("demo"), HALF_CLAIMED_META, "meta byte-identical");
    assert_eq!(*store.meta_writes.borrow(), 0, "no write on a refusal");
    crate::model::ChangeMeta::from_text(Some(&store.meta("demo")))
        .expect("the refused meta stays parseable");
}

#[test]
fn claim_on_a_team_store_with_corrupt_meta_fails_closed_without_writing() {
    let store = TestStore::team_with_meta("demo", BAD_META);
    let err = claim(&store, "Alice <a@example.com>").expect_err("corrupt meta refuses");
    assert_eq!(err.code, ErrorCode::InvalidConfig);
    assert!(
        err.message.contains("speclink/changes/demo/.meta.yaml"),
        "the error must name the metadata file: {}",
        err.message
    );
    assert_eq!(store.meta("demo"), BAD_META, "meta byte-identical");
    assert_eq!(*store.meta_writes.borrow(), 0, "no write on a fail-closed refusal");
}

#[test]
fn claim_of_an_unknown_change_on_a_team_store_is_not_found() {
    let store = TestStore::team_with_meta("demo", CLAIM_META);
    let err = execute(
        &store,
        &claim_ctx("Alice <a@example.com>"),
        Command::Claim { name: "ghost".to_string() },
    )
    .expect_err("an unknown change cannot be claimed");
    assert_eq!(err.code, ErrorCode::NotFound);
    assert_eq!(*store.meta_writes.borrow(), 0);
}

#[test]
fn claim_without_an_actor_is_refused_rather_than_stamping_an_anonymous_owner() {
    // 認領是「誰在做」的宣告——無身分可歸屬時寧可拒絕,也不留一筆
    // 沒有持有人的認領章(那會讓別人永遠撞衝突卻不知該找誰)。
    let store = TestStore::team_with_meta("demo", CLAIM_META);
    let err = execute(
        &store,
        &ExecutionContext { workspace: Some(ghost_ws()), ..Default::default() },
        Command::Claim { name: "demo".to_string() },
    )
    .expect_err("an anonymous caller cannot claim");
    assert_eq!(err.code, ErrorCode::Refused);
    assert_eq!(store.meta("demo"), CLAIM_META);
    assert_eq!(*store.meta_writes.borrow(), 0);
}

// --- claim --release:釋放認領(change-lifecycle「釋放認領」)---

fn release(store: &TestStore, ctx: &ExecutionContext) -> Result<(CommandOutcome, Vec<DomainEvent>), CommandError> {
    execute(store, ctx, Command::ClaimRelease { name: "demo".to_string() })
}

fn released_of(outcome: &CommandOutcome) -> (bool, Option<&str>) {
    match outcome {
        CommandOutcome::ClaimRelease(o) => {
            assert_eq!(o.name, "demo");
            (o.released, o.previous_holder.as_deref())
        }
        other => panic!("expected a claim-release outcome, got {other:?}"),
    }
}

/// 認領的三個欄位夾在既有欄位之間：移除後前後的欄位都要逐字元保留。
fn held_meta(holder_line: &str) -> String {
    format!("{CLAIM_META}claimed_at: 2026-11-18T10:00:00+00:00\n{holder_line}claimed_by_id: u_1\nbranch: feature/x\n")
}

#[test]
fn release_removes_the_three_claim_fields_and_reports_the_previous_holder() {
    let store = TestStore::team_with_meta("demo", &held_meta("claimed_by: Alice\n"));
    // Bob 不是認領的人：引擎不限定誰可以釋放。
    let (outcome, events) = release(&store, &claim_ctx("Bob")).expect("anyone may release");
    assert_eq!(released_of(&outcome), (true, Some("Alice")));
    assert_eq!(kinds(&events), ["change-claim-released"]);
    match &events[0] {
        DomainEvent::ChangeClaimReleased { change, .. } => assert_eq!(change, "demo"),
        other => panic!("expected change-claim-released, got {other:?}"),
    }
    assert_eq!(store.meta("demo"), format!("{CLAIM_META}branch: feature/x\n"), "the other fields stay byte-identical");
    assert_eq!(*store.meta_writes.borrow(), 1, "one write removes all three fields");
}

#[test]
fn release_needs_no_identity_at_all() {
    let store = TestStore::team_with_meta("demo", &held_meta("claimed_by: Alice\n"));
    let anonymous = ExecutionContext { workspace: Some(ghost_ws()), ..Default::default() };
    let (outcome, events) = release(&store, &anonymous).expect("release does not record an owner");
    assert_eq!(released_of(&outcome), (true, Some("Alice")));
    assert_eq!(kinds(&events), ["change-claim-released"]);
}

#[test]
fn release_reads_a_quoted_holder_back_as_the_plain_name() {
    // claimed_by 經 yaml_scalar 寫入，previous_holder 要經它的反函式讀回。
    let store = TestStore::team_with_meta("demo", &held_meta("claimed_by: \"Alice: dev <a@example.com>\"\n"));
    let (outcome, _) = release(&store, &claim_ctx("Bob")).expect("release succeeds");
    assert_eq!(released_of(&outcome), (true, Some("Alice: dev <a@example.com>")));
}

#[test]
fn release_reports_no_previous_holder_for_an_empty_claimed_by_line() {
    // 手改成空值的 `claimed_by:`：ChangeMeta 讀成沒有持有人，釋放的結果也一樣。
    let store = TestStore::team_with_meta("demo", &held_meta("claimed_by:\n"));
    let (outcome, events) = release(&store, &claim_ctx("Bob")).expect("release succeeds");
    assert_eq!(released_of(&outcome), (true, None));
    assert_eq!(kinds(&events), ["change-claim-released"]);
    assert_eq!(store.meta("demo"), format!("{CLAIM_META}branch: feature/x\n"));
}

#[test]
fn release_refuses_a_claim_line_it_cannot_remove_whole() {
    // 手改出來的寫法：YAML 讀得到這個鍵，逐行移除卻看不到它，或只移得掉第一行。
    // 寧可拒絕並點名檔案，也不要回報「沒有被認領」或留下孤兒行。
    for odd in ["claimed_by : Alice\n", "\"claimed_by\": Alice\n", "claimed_by: >-\n  Alice\n  Chen\n"] {
        let meta = format!("{CLAIM_META}{odd}branch: feature/x\n");
        let store = TestStore::team_with_meta("demo", &meta);
        let err = release(&store, &claim_ctx("Bob")).expect_err("an entry it cannot remove whole refuses");
        assert_eq!(err.code, ErrorCode::Refused, "{odd:?}");
        assert!(err.message.contains("`claimed_by`"), "{odd:?}: {}", err.message);
        assert!(err.message.contains("speclink/changes/demo/.meta.yaml"), "{odd:?}: {}", err.message);
        assert_eq!(store.meta("demo"), meta, "{odd:?}: meta byte-identical");
        assert_eq!(*store.meta_writes.borrow(), 0, "{odd:?}");
    }
    // 鍵後面的空行與註解不是它的值：照常釋放，這兩行留著。
    let spaced = format!("{CLAIM_META}claimed_by: Alice\n\n# note\nbranch: feature/x\n");
    let store = TestStore::team_with_meta("demo", &spaced);
    let (outcome, _) = release(&store, &claim_ctx("Bob")).expect("a blank line and a comment are not the value");
    assert_eq!(released_of(&outcome), (true, Some("Alice")));
    assert_eq!(store.meta("demo"), format!("{CLAIM_META}\n# note\nbranch: feature/x\n"));
}

#[test]
fn another_identity_can_claim_after_a_release() {
    let store = TestStore::team_with_meta("demo", CLAIM_META);
    claim_as(&store, "Alice", Some("u_1")).expect("Alice claims");
    release(&store, &claim_ctx("Bob")).expect("Bob releases");
    assert_eq!(store.meta("demo"), CLAIM_META, "the release restores the meta as it was before the claim");
    let (reclaimed, events) = claim_as(&store, "Bob", Some("u_2")).expect("Bob claims the released change");
    assert_eq!(claimed_by_of(&reclaimed), (Some("Bob"), true));
    assert_eq!(kinds(&events), ["change-claimed"]);
    assert!(store.meta("demo").contains("claimed_by_id: u_2\n"), "{}", store.meta("demo"));
}

#[test]
fn release_of_an_unclaimed_change_succeeds_with_no_write_and_no_event() {
    let store = TestStore::team_with_meta("demo", CLAIM_META);
    let (outcome, events) = release(&store, &claim_ctx("Bob")).expect("releasing nothing still succeeds");
    assert_eq!(released_of(&outcome), (false, None));
    assert!(events.is_empty(), "no event when nothing was released");
    assert_eq!(store.meta("demo"), CLAIM_META);
    assert_eq!(*store.meta_writes.borrow(), 0, "no write when nothing was released");
}

#[test]
fn release_clears_a_half_stamped_meta_so_the_change_can_be_claimed_again() {
    let store = TestStore::team_with_meta("demo", HALF_CLAIMED_META);
    let (outcome, events) = release(&store, &claim_ctx("Bob")).expect("a half stamp counts as claimed");
    assert_eq!(released_of(&outcome), (true, None), "no claimed_by to report");
    assert_eq!(kinds(&events), ["change-claim-released"]);
    assert_eq!(store.meta("demo"), "schema: spec-driven\ncreated: 2026-07-01\n");
    let (reclaimed, _) = claim(&store, "Alice <a@example.com>").expect("the change is claimable again");
    assert_eq!(claimed_by_of(&reclaimed), (Some("Alice <a@example.com>"), true));
}

#[test]
fn release_on_the_fs_store_refuses_with_the_same_text_as_claim() {
    let store = TestStore::with_meta("demo", META);
    let ctx = ExecutionContext { workspace: Some(ghost_ws()), ..Default::default() };
    let err = release(&store, &ctx).expect_err("release must refuse on a plain store");
    let claim_err = execute(&store, &ctx, Command::Claim { name: "demo".to_string() })
        .expect_err("claim must refuse on a plain store");
    assert_eq!(err.code, claim_err.code);
    assert_eq!(err.message, claim_err.message);
    assert_eq!(err.message, "claim requires a remote store — this project uses the local fs store");
    assert_eq!(err.message, super::CLAIM_NEEDS_REMOTE_STORE, "the one constant every entry point prints");
    assert_eq!(*store.meta_writes.borrow(), 0);
}

#[test]
fn release_of_an_unknown_change_on_a_team_store_is_not_found() {
    let store = TestStore::team_with_meta("demo", CLAIM_META);
    let err = execute(&store, &claim_ctx("Bob"), Command::ClaimRelease { name: "ghost".to_string() })
        .expect_err("an unknown change cannot be released");
    assert_eq!(err.code, ErrorCode::NotFound);
    assert!(err.message.contains("ghost"), "{}", err.message);
    assert_eq!(*store.meta_writes.borrow(), 0);
}

#[test]
fn release_on_corrupt_meta_fails_closed_naming_the_file() {
    // 團隊模式與本機 store 都先過 fail-closed 守門，訊息點名壞掉的檔案。
    for store in [TestStore::team_with_meta("demo", BAD_META), TestStore::with_meta("demo", BAD_META)] {
        let err = release(&store, &claim_ctx("Bob")).expect_err("corrupt meta refuses");
        assert_eq!(err.code, ErrorCode::InvalidConfig);
        assert!(
            err.message.contains("speclink/changes/demo/.meta.yaml"),
            "the error must name the metadata file: {}",
            err.message
        );
        assert_eq!(store.meta("demo"), BAD_META, "meta byte-identical");
        assert_eq!(*store.meta_writes.borrow(), 0, "no write on a fail-closed refusal");
    }
}

#[test]
fn in_progress_add_reports_change_marked_in_progress() {
    let store = TestStore::with_meta("demo", META);
    let (_, events) = ok(&store, Command::InProgressAdd { name: "demo".to_string(), branch: None });
    assert_eq!(kinds(&events), ["change-marked-in-progress"]);
}

#[test]
fn in_progress_add_records_the_branch_the_caller_gives() {
    // spec change-landing「開工時記下分支」：分支是命令的輸入，引擎不讀 git。
    let store = TestStore::with_meta("demo", META);
    let cmd = Command::InProgressAdd { name: "demo".to_string(), branch: Some("feature/x".to_string()) };
    let (_, events) = ok(&store, cmd);
    assert_eq!(kinds(&events), ["change-marked-in-progress"]);
    assert!(store.meta("demo").ends_with("branch: feature/x\n"), "{}", store.meta("demo"));
}

#[test]
fn a_malformed_branch_or_stamp_commit_is_invalid_argv_with_zero_writes() {
    let store = TestStore::with_meta("demo", META);
    store.put_artifact("demo", "tasks.md", "- [x] 1 a\n");
    store.put_artifact("demo", "review.md", "# Review — demo\n\n## Round 1\n\n**Scope**: src/lib.rs\n");
    store.put_artifact("demo", "verify.md", "# Verify — demo\n\n## Round 1\n\n**Scope**: src/lib.rs\n");
    let scope = || vec![crate::model::ReviewedScopeEntry { path: "src/lib.rs".into(), hash: "aa".into() }];
    let cases = [
        Command::InProgressAdd { name: "demo".to_string(), branch: Some("has space".to_string()) },
        Command::ReviewStamp {
            change: "demo".to_string(),
            accept: false,
            tool: None,
            head_commit: Some("not-a-sha".to_string()),
            scope: scope(),
            missing: vec![],
        },
        Command::VerifyStamp {
            change: "demo".to_string(),
            accept: false,
            tool: None,
            head_commit: Some("zzz".to_string()),
            scope: scope(),
            missing: vec![],
        },
    ];
    for cmd in cases {
        let name = cmd.name();
        let err = execute(&store, &ExecutionContext::default(), cmd).expect_err(name);
        assert_eq!(err.code, ErrorCode::InvalidArgv, "{name}: {}", err.message);
    }
    assert_eq!(store.meta("demo"), META);
    assert_eq!(*store.meta_writes.borrow(), 0);
    assert!(store.artifact_exists("demo", "review.md") && store.artifact_exists("demo", "verify.md"));
}

// --- show 帶出關卡、分支與落地（station-status-and-landing D6） ---

fn shown(store: &TestStore, name: &str) -> ShowChange {
    let (outcome, events) = ok(store, Command::Show { item: Some(name.to_string()), item_type: None });
    assert!(events.is_empty(), "show is a query");
    match outcome {
        CommandOutcome::Show(ShowOutcome::Change(change)) => change,
        other => panic!("expected a change, got {other:?}"),
    }
}

#[test]
fn show_carries_the_creator_the_started_and_the_ready_dates_of_the_metadata() {
    // change-and-discussion-list-fields D3：記錄值照 metadata（時戳讀成日期）。
    let meta = "schema: spec-driven\ncreated: 2026-11-24\ncreated_by: Ann <ann@example.com>\ncreated_by_id: u_1\n\
started_at: 2026-11-24T17:03:18+08:00\nready_at: 2026-11-25T09:00:00+08:00\n";
    let change = shown(&TestStore::with_meta("demo", meta), "demo");
    assert_eq!(change.created_by.as_deref(), Some("Ann <ann@example.com>"));
    assert_eq!(change.created_by_id.as_deref(), Some("u_1"));
    assert_eq!(change.started_at.as_deref(), Some("2026-11-24"));
    assert_eq!(change.ready_at.as_deref(), Some("2026-11-25"));
    assert!(change.meta_readable);
    let plain = shown(&TestStore::with_meta("demo", "schema: spec-driven\n"), "demo");
    assert_eq!((plain.created_by, plain.created_by_id, plain.started_at, plain.ready_at), (None, None, None, None));
    let broken = shown(&TestStore::with_meta("demo", "created_by_id: u_1\nschema: [unclosed\n"), "demo");
    assert!(!broken.meta_readable);
    assert_eq!(broken.created_by_id, None, "a corrupt document reads as the default one");
}

#[test]
fn show_reports_a_stamped_station_a_ticket_the_branch_and_the_landing() {
    use crate::station::StationProgress;
    let meta = "schema: spec-driven\ncreated: 2026-11-01\nbranch: feature/x\n\
reviewed_at: 2026-11-02T10:00:00+08:00\nreviewed_tasks_total: 12\nreviewed_rounds: 3\nreviewed_commit: \"0123456789ab\"\n\
reviewed_scope:\n  - path: src/a.rs\n    hash: aa\n\
landed_commit: \"89abcdef0123\"\nlanded_at: 2026-11-03T09:00:00+08:00\nlanded_by: Ann <ann@example.com>\n";
    let store = TestStore::with_meta("demo", meta);
    store.put_artifact("demo", "verify.md", "# Verify — demo\n\n## Round 1\n\n**Scope**: src/a.rs\n");
    let change = shown(&store, "demo");
    let review = change.review.expect("a review status");
    assert_eq!(review.progress, StationProgress::Stamped);
    assert_eq!(review.commit.as_deref(), Some("0123456789ab"));
    assert_eq!((review.rounds, review.tasks_total), (Some(3), Some(12)));
    assert_eq!(change.verify.expect("a verify status").progress, StationProgress::InProgress);
    assert_eq!(change.branch.as_deref(), Some("feature/x"));
    let landed = change.landed.expect("a landing record");
    assert_eq!(landed.commit, "89abcdef0123");
    assert_eq!(landed.at, "2026-11-03T09:00:00+08:00");
    assert_eq!(landed.by.as_deref(), Some("Ann <ann@example.com>"));
}

#[test]
fn show_without_records_reports_both_stations_as_none_and_no_branch_or_landing() {
    use crate::station::StationProgress;
    let store = TestStore::with_meta("demo", META);
    let change = shown(&store, "demo");
    assert_eq!(change.review.expect("a review status").progress, StationProgress::None);
    assert_eq!(change.verify.expect("a verify status").progress, StationProgress::None);
    assert!(change.branch.is_none() && change.landed.is_none());
}

#[test]
fn show_carries_the_claim_record_only_when_someone_holds_the_change() {
    // spec「認領記錄的讀取」：by、有記錄才有的 by_id 與 at（at 是 meta 的原樣）。
    let held = format!("{META}claimed_at: 2026-11-18T10:00:00+00:00\nclaimed_by: Alice\nclaimed_by_id: u_1\n");
    let claimed = shown(&TestStore::with_meta("demo", &held), "demo").claimed.expect("a claim record");
    assert_eq!(claimed.by, "Alice");
    assert_eq!(claimed.by_id.as_deref(), Some("u_1"));
    assert_eq!(claimed.at.as_deref(), Some("2026-11-18T10:00:00+00:00"));

    let unkeyed = format!("{META}claimed_by: \"Alice <a@example.com>\"\n");
    let claimed = shown(&TestStore::with_meta("demo", &unkeyed), "demo").claimed.expect("a claim record");
    assert_eq!(claimed.by, "Alice <a@example.com>");
    assert_eq!((claimed.by_id, claimed.at), (None, None));

    assert!(shown(&TestStore::with_meta("demo", META), "demo").claimed.is_none());
    // 只有 claimed_at 的半套標記沒有持有人可報。
    let half = format!("{META}claimed_at: 2026-11-18\n");
    assert!(shown(&TestStore::with_meta("demo", &half), "demo").claimed.is_none());
}

#[test]
fn show_on_a_corrupt_meta_carries_no_station_status() {
    // 壞 metadata 的變更沒有關卡物件：預設值不得被讀成「未開始」。
    let store = TestStore::with_meta("demo", BAD_META);
    store.put_artifact("demo", "review.md", "# Review — demo\n\n## Round 1\n\n**Scope**: src/a.rs\n");
    let change = shown(&store, "demo");
    assert!(change.review.is_none() && change.verify.is_none());
    assert!(change.branch.is_none() && change.landed.is_none());
}

// --- show 讀取已封存的變更（show-task-counts-and-archived） ---

/// The metadata of the archived add-demo: a stamp, a free field, the archive time and who archived it.
const ARCHIVED_META: &str = "schema: spec-driven\ncreated: 2026-11-01\ncreated_by: Ann <ann@example.com>\nfrom_discussion: two\n\
fields:\n  archive-reason: \"程式碼在另一個 repo\"\narchived_at: 2026-11-30T10:20:00+08:00\narchived_by: Ann <ann@example.com>\n";

/// `store` with one archived change under `dated` and its documents.
fn put_archived(store: &TestStore, dated: &str, meta: &str, docs: &[(&str, &str)]) {
    store.archived_metas.borrow_mut().insert(dated.to_string(), meta.to_string());
    for (doc, text) in docs {
        store.put_archived_artifact(dated, doc, text);
    }
}

fn show_of(store: &TestStore, item: &str, item_type: Option<&str>) -> Result<ShowOutcome, CommandError> {
    let cmd = Command::Show { item: Some(item.to_string()), item_type: item_type.map(str::to_string) };
    execute(store, &ExecutionContext::default(), cmd).map(|(outcome, events)| {
        assert!(events.is_empty(), "show is a query");
        match outcome {
            CommandOutcome::Show(shown) => shown,
            other => panic!("expected a show outcome, got {other:?}"),
        }
    })
}

/// What `show` resolved the name to: the active change, the spec, or the
/// archived name.
#[derive(Debug, PartialEq)]
enum Resolved {
    Active(String),
    Spec(String),
    Archived(String),
    NotFound(String),
}

fn resolved_by(store: &TestStore, item: &str, item_type: Option<&str>) -> Resolved {
    match show_of(store, item, item_type) {
        Ok(ShowOutcome::Spec { name, .. }) => Resolved::Spec(name),
        Ok(ShowOutcome::Change(c)) => match c.archived {
            Some(archived) => Resolved::Archived(archived.dated_name),
            None => Resolved::Active(c.name),
        },
        Err(e) => {
            assert_eq!(e.code, ErrorCode::NotFound, "{}", e.message);
            Resolved::NotFound(e.message)
        }
    }
}

#[test]
fn show_resolves_a_name_by_the_rows_of_the_example_table() {
    // spec verb-contract Example「名稱解析的順序」，一列一個斷言。
    let store_of = |active: bool, spec: bool, archived: bool| {
        let store = TestStore::default();
        if active {
            store.metas.borrow_mut().insert("demo".to_string(), META.to_string());
        }
        if spec {
            store.canonical.borrow_mut().insert("demo".to_string(), "# demo\n".to_string());
        }
        if archived {
            put_archived(&store, "2026-11-01-demo", META, &[]);
        }
        store
    };
    let rows: [((bool, bool, bool), Option<&str>, Resolved); 6] = [
        ((true, false, true), None, Resolved::Active("demo".into())),
        ((false, true, true), None, Resolved::Spec("demo".into())),
        ((false, true, true), Some("change"), Resolved::Archived("2026-11-01-demo".into())),
        ((false, false, true), None, Resolved::Archived("2026-11-01-demo".into())),
        ((false, true, true), Some("spec"), Resolved::Spec("demo".into())),
        ((false, false, false), None, Resolved::NotFound("Item 'demo' not found as a change or spec.".into())),
    ];
    for (i, ((active, spec, archived), item_type, expected)) in rows.into_iter().enumerate() {
        assert_eq!(resolved_by(&store_of(active, spec, archived), "demo", item_type), expected, "row {}", i + 1);
    }
}

#[test]
fn show_reads_an_archived_change_by_its_archived_name_and_by_its_own_name() {
    let store = TestStore::default();
    put_archived(&store, "2026-11-30-add-demo", ARCHIVED_META, &[]);
    for item in ["2026-11-30-add-demo", "add-demo"] {
        let Ok(ShowOutcome::Change(c)) = show_of(&store, item, None) else { panic!("{item}: expected a change") };
        assert_eq!(c.archived.as_ref().map(|a| a.dated_name.as_str()), Some("2026-11-30-add-demo"), "{item}");
        assert_eq!(c.name, "add-demo", "{item}: the change's own name, without the date");
    }
}

#[test]
fn archived_show_reads_the_archive_that_an_active_change_of_the_name_hides_from_show() {
    // spec server-verb-api「已封存變更的單筆讀取端點」：只用已封存的名稱解析，同名的
    // 進行中變更不擋住它；`show` 自己照舊先讀進行中的那一份。
    let store = TestStore::with_meta("add-demo", META);
    put_archived(&store, "2026-11-01-add-demo", META, &[]);
    put_archived(&store, "2026-11-30-add-demo", ARCHIVED_META, &[]);
    assert_eq!(resolved_by(&store, "add-demo", None), Resolved::Active("add-demo".into()));
    for item in ["add-demo", "2026-11-30-add-demo"] {
        let c = archived_show(&store, item).unwrap_or_else(|| panic!("{item}: expected an archived change"));
        assert_eq!(c.archived.map(|a| a.dated_name).as_deref(), Some("2026-11-30-add-demo"), "{item}");
        assert_eq!(c.name, "add-demo", "{item}");
    }
    // 沒有封存的名稱：進行中的變更也不算。
    assert!(archived_show(&store, "ghost").is_none());
    assert!(archived_show(&TestStore::with_meta("demo", META), "demo").is_none());
}

#[test]
fn show_of_a_name_with_several_archives_reads_the_newest() {
    // spec Scenario「以原本的名稱讀最新的一筆」。
    let store = TestStore::default();
    put_archived(&store, "2026-11-01-add-demo", META, &[]);
    put_archived(&store, "2026-11-30-add-demo", META, &[]);
    assert_eq!(resolved_by(&store, "add-demo", None), Resolved::Archived("2026-11-30-add-demo".into()));
    assert_eq!(resolved_by(&store, "2026-11-01-add-demo", None), Resolved::Archived("2026-11-01-add-demo".into()));
}

#[test]
fn show_of_a_name_that_is_not_one_path_segment_never_reads_the_archive() {
    let store = TestStore::default();
    put_archived(&store, "2026-11-01-demo", META, &[]);
    for item in ["archive/2026-11-01-demo", "x/demo", "..", "archive"] {
        assert_eq!(
            resolved_by(&store, item, None),
            Resolved::NotFound(format!("Item '{item}' not found as a change or spec.")),
            "{item}"
        );
        assert_eq!(resolved_by(&store, item, Some("change")), Resolved::NotFound(format!("Change '{item}' not found.")), "{item}");
    }
}

#[test]
fn show_keeps_its_three_not_found_messages_word_for_word() {
    // spec Scenario「找不到時訊息不變」，與 --item-type 的兩個值。
    let store = TestStore::default();
    put_archived(&store, "2026-11-01-other", META, &[]);
    assert_eq!(resolved_by(&store, "ghost", None), Resolved::NotFound("Item 'ghost' not found as a change or spec.".into()));
    assert_eq!(resolved_by(&store, "ghost", Some("change")), Resolved::NotFound("Change 'ghost' not found.".into()));
    assert_eq!(resolved_by(&store, "ghost", Some("spec")), Resolved::NotFound("Spec 'ghost' not found.".into()));
    // An archived change is never read as a spec.
    assert_eq!(resolved_by(&store, "other", Some("spec")), Resolved::NotFound("Spec 'other' not found.".into()));
}

#[test]
fn show_of_an_archived_change_carries_its_documents_and_records() {
    // spec Scenario「以封存名稱讀已封存的變更」。
    let store = TestStore::default();
    put_archived(
        &store,
        "2026-11-30-add-demo",
        ARCHIVED_META,
        &[
            ("proposal.md", "## Why\n\nA reason.\n"),
            ("tasks.md", "- [x] 1.1 a\n- [x] 1.2 b\n- [ ] 1.3 c\n"),
            ("specs/auth/spec.md", "## ADDED Requirements\n"),
        ],
    );
    let Ok(ShowOutcome::Change(c)) = show_of(&store, "2026-11-30-add-demo", None) else { panic!("expected a change") };
    let archived = ArchivedRecord {
        dated_name: "2026-11-30-add-demo".to_string(),
        at: "2026-11-30T10:20:00+08:00".to_string(),
        by: Some("Ann <ann@example.com>".to_string()),
    };
    assert_eq!(c.archived, Some(archived));
    assert_eq!((c.schema.as_deref(), c.created.as_deref()), (Some("spec-driven"), Some("2026-11-01")));
    assert_eq!(c.proposal.as_deref(), Some("## Why\n\nA reason.\n"));
    assert_eq!(c.tasks.as_deref(), Some("- [x] 1.1 a\n- [x] 1.2 b\n- [ ] 1.3 c\n"));
    assert_eq!(c.design, None);
    assert_eq!(c.delta_capabilities, ["auth"]);
    assert_eq!(c.from_discussions, ["two"]);
    assert_eq!(c.fields.get("archive-reason").map(String::as_str), Some("程式碼在另一個 repo"));
    assert_eq!(c.created_by.as_deref(), Some("Ann <ann@example.com>"));
    assert!(c.meta_readable);
    // Without the two archive records: the date of the archived name, and nobody.
    let store = TestStore::default();
    put_archived(&store, "2026-11-30-add-demo", META, &[]);
    let Ok(ShowOutcome::Change(c)) = show_of(&store, "add-demo", None) else { panic!("expected a change") };
    let archived = c.archived.expect("an archive record");
    assert_eq!((archived.at.as_str(), archived.by), ("2026-11-30", None));
    // An older archive under its bare name has no date either: the empty date of the archived list.
    let store = TestStore::default();
    put_archived(&store, "add-demo", META, &[]);
    let Ok(ShowOutcome::Change(c)) = show_of(&store, "add-demo", None) else { panic!("expected a change") };
    let archived = c.archived.expect("an archive record");
    assert_eq!((archived.dated_name.as_str(), archived.at.as_str()), ("add-demo", ""));
    // An active change has no archive record.
    let active = shown(&TestStore::with_meta("demo", META), "demo");
    assert_eq!(active.archived, None);
}

#[test]
fn show_of_an_archived_change_gives_each_station_its_archived_outcome() {
    // spec Scenario「已封存變更的關卡照封存時的結局」：審查有章、驗證帶著工單；另一筆兩者皆無。
    use crate::station::StationProgress;
    let store = TestStore::default();
    put_archived(
        &store,
        "2026-11-30-add-demo",
        &format!("{ARCHIVED_META}{STAMPS}"),
        &[(crate::station::VERIFY_DOC, "# Verify — add-demo\n\n## Round 1\n\n**Scope**: src/a.rs\n")],
    );
    put_archived(&store, "2026-11-01-plain", META, &[]);
    let Ok(ShowOutcome::Change(c)) = show_of(&store, "add-demo", None) else { panic!("expected a change") };
    let review = c.review.expect("a review status");
    assert_eq!(review.progress, StationProgress::Stamped);
    assert_eq!((review.stamped_at.as_deref(), review.tasks_total), (Some("2026-11-20"), Some(3)));
    assert_eq!(review.scope.len(), 1);
    let verify = c.verify.expect("a verify status");
    assert_eq!(verify.progress, StationProgress::NotPassed);
    assert_eq!((verify.stamped_at, verify.rounds), (None, Some(1)));
    let Ok(ShowOutcome::Change(plain)) = show_of(&store, "plain", None) else { panic!("expected a change") };
    for station in [plain.review, plain.verify] {
        assert!(!station.expect("a status").is_recorded());
    }
}

#[test]
fn show_of_an_archived_change_whose_metadata_does_not_parse_still_reads() {
    // design 失敗模式：照進行中變更的既有處理，指令不失敗。
    let store = TestStore::default();
    put_archived(&store, "2026-11-30-add-demo", BAD_META, &[("tasks.md", "- [x] 1.1 a\n")]);
    let Ok(ShowOutcome::Change(c)) = show_of(&store, "add-demo", None) else { panic!("expected a change") };
    assert!(!c.meta_readable);
    assert!(c.review.is_none() && c.verify.is_none());
    assert_eq!(c.tasks.as_deref(), Some("- [x] 1.1 a\n"));
    assert_eq!(c.archived.map(|a| a.dated_name).as_deref(), Some("2026-11-30-add-demo"));
}

// --- in-progress remove:退回動詞的 outcome、事件與守門錯誤分類 ---

/// 帶開工戳記、無任何工作痕跡的 meta。
const STARTED_META: &str = "schema: spec-driven\nstarted_at: 2026-07-10\nstarted_by: T <t@example.com>\n";

#[test]
fn in_progress_remove_reports_change_in_progress_removed() {
    let store = TestStore::with_meta("demo", STARTED_META);
    let (outcome, events) = ok(&store, Command::InProgressRemove { name: "demo".to_string() });
    match outcome {
        CommandOutcome::InProgressRemove(o) => {
            assert_eq!(o.name, "demo");
            assert!(o.removed, "the marker must actually be removed");
        }
        other => panic!("expected an in-progress-remove outcome, got {other:?}"),
    }
    assert_eq!(kinds(&events), ["change-in-progress-removed"]);
    assert!(!store.meta("demo").contains("started_"), "started_* lines stripped");
}

#[test]
fn in_progress_remove_idempotent_pass_reports_no_event() {
    let store = TestStore::with_meta("demo", META);
    let (outcome, events) = ok(&store, Command::InProgressRemove { name: "demo".to_string() });
    match outcome {
        CommandOutcome::InProgressRemove(o) => {
            assert!(!o.removed, "nothing to remove must report removed: false");
        }
        other => panic!("expected an in-progress-remove outcome, got {other:?}"),
    }
    assert!(events.is_empty(), "an idempotent pass mutates nothing — no event");
}

#[test]
fn in_progress_remove_gate_refusal_is_refused_with_evidence_on_the_error() {
    let store = TestStore::with_meta("demo", STARTED_META);
    store.put_artifact("demo", "tasks.md", "- [x] 1.1 a\n- [x] 1.2 b\n- [ ] 1.3 c\n");
    let err = execute(
        &store,
        &ExecutionContext { workspace: Some(ghost_ws()), ..Default::default() },
        Command::InProgressRemove { name: "demo".to_string() },
    )
    .expect_err("work traces must refuse the removal");
    assert_eq!(err.code, ErrorCode::Refused);
    let evidence = err
        .source
        .as_ref()
        .expect("the refusal keeps the flow error as source")
        .downcast_ref::<crate::inprogress::RevertBlocked>()
        .expect("structured evidence rides the error");
    assert_eq!(evidence.checked_tasks, 2);
    assert!(evidence.touched_files.is_empty());
    assert!(store.meta("demo").contains("started_at:"), "refusal must not strip the marker");
}

#[test]
fn in_progress_remove_unknown_change_is_not_found() {
    // 與 add 的 parity 靜默刻意不對稱:修正動作打錯名字必須明確報錯。
    let store = TestStore::default();
    let err = execute(
        &store,
        &ExecutionContext { workspace: Some(ghost_ws()), ..Default::default() },
        Command::InProgressRemove { name: "ghost".to_string() },
    )
    .expect_err("unknown change must error");
    assert_eq!(err.code, ErrorCode::NotFound);
    assert!(err.message.contains("ghost"), "error names the change: {}", err.message);
}

// --- change depends：宣告依賴的 outcome、事件與守門分類（change-plan design D4/D6）---

#[test]
fn change_depends_reports_change_depends_changed_with_the_full_list() {
    let store = TestStore::with_meta("demo", META);
    store.metas.borrow_mut().insert("a".to_string(), META.to_string());
    let (outcome, events) = ok(
        &store,
        Command::ChangeDepends { name: "demo".to_string(), on: vec!["a".to_string()], remove: false },
    );
    match outcome {
        CommandOutcome::ChangeDepends(o) => {
            assert_eq!(o.change, "demo");
            assert_eq!(o.depends_on, ["a"]);
            assert!(o.changed);
        }
        other => panic!("expected a change-depends outcome, got {other:?}"),
    }
    assert_eq!(kinds(&events), ["change-depends-changed"]);
    match &events[0] {
        DomainEvent::ChangeDependsChanged { change, depends_on, .. } => {
            assert_eq!(change, "demo");
            assert_eq!(depends_on, &["a".to_string()]);
        }
        other => panic!("unexpected event {other:?}"),
    }
    assert_eq!(store.meta("demo"), format!("{META}depends_on: a\n"));
}

#[test]
fn change_depends_idempotent_pass_reports_no_event() {
    let store = TestStore::with_meta("demo", &format!("{META}depends_on: a\n"));
    store.metas.borrow_mut().insert("a".to_string(), META.to_string());
    let (outcome, events) = ok(
        &store,
        Command::ChangeDepends { name: "demo".to_string(), on: vec!["a".to_string()], remove: false },
    );
    match outcome {
        CommandOutcome::ChangeDepends(o) => assert!(!o.changed, "nothing changed"),
        other => panic!("expected a change-depends outcome, got {other:?}"),
    }
    assert!(events.is_empty(), "an idempotent pass mutates nothing — no event");
    assert_eq!(*store.meta_writes.borrow(), 0);
}

#[test]
fn change_depends_guards_are_refused_and_unknown_target_is_not_found() {
    let store = TestStore::with_meta("demo", META);
    let err = execute(
        &store,
        &ExecutionContext::default(),
        Command::ChangeDepends { name: "demo".to_string(), on: vec!["ghost".to_string()], remove: false },
    )
    .expect_err("an unknown prerequisite must refuse");
    assert_eq!(err.code, ErrorCode::Refused);
    assert!(err.message.contains("ghost"), "{}", err.message);
    let err = execute(
        &store,
        &ExecutionContext::default(),
        Command::ChangeDepends { name: "ghost".to_string(), on: vec!["demo".to_string()], remove: false },
    )
    .expect_err("an unknown target must error");
    assert_eq!(err.code, ErrorCode::NotFound);
    assert_eq!(*store.meta_writes.borrow(), 0);
}

// --- change schema：切換 schema 的 outcome、事件與錯誤分類（change-schema-verb design D1）---

#[test]
fn change_schema_reports_change_schema_changed() {
    let store = TestStore::with_meta("demo", META);
    let (outcome, events) =
        ok(&store, Command::ChangeSchema { name: "demo".to_string(), schema: "no-spec-change".to_string() });
    match outcome {
        CommandOutcome::ChangeSchema(o) => {
            assert_eq!(
                (o.change.as_str(), o.schema.as_str(), o.previous.as_str()),
                ("demo", "no-spec-change", "spec-driven")
            );
            assert!(o.changed && !o.verify_stamp_cleared);
        }
        other => panic!("expected a change-schema outcome, got {other:?}"),
    }
    assert_eq!(kinds(&events), ["change-schema-changed"]);
    match &events[0] {
        DomainEvent::ChangeSchemaChanged { change, schema, .. } => {
            assert_eq!((change.as_str(), schema.as_str()), ("demo", "no-spec-change"));
        }
        other => panic!("unexpected event {other:?}"),
    }
    assert_eq!(store.meta("demo"), "schema: no-spec-change\n");
}

#[test]
fn change_schema_same_value_reports_no_event() {
    let store = TestStore::with_meta("demo", META);
    let (outcome, events) =
        ok(&store, Command::ChangeSchema { name: "demo".to_string(), schema: "spec-driven".to_string() });
    match outcome {
        CommandOutcome::ChangeSchema(o) => assert!(!o.changed, "nothing changed"),
        other => panic!("expected a change-schema outcome, got {other:?}"),
    }
    assert!(events.is_empty(), "the same schema mutates nothing — no event");
    assert_eq!(*store.meta_writes.borrow(), 0);
}

#[test]
fn change_schema_guards_are_refused_and_unknown_change_is_not_found() {
    let store = TestStore::with_meta("demo", META);
    let run = |name: &str, schema: &str| {
        execute(
            &store,
            &ExecutionContext::default(),
            Command::ChangeSchema { name: name.to_string(), schema: schema.to_string() },
        )
        .expect_err("must error")
    };
    let err = run("demo", "no-such-flow");
    assert_eq!(err.code, ErrorCode::Refused);
    assert_eq!(err.message, crate::schema::not_found_msg("no-such-flow"));
    let err = run("ghost", "spec-driven");
    assert_eq!(err.code, ErrorCode::NotFound);
    assert_eq!(err.message, "Change 'ghost' not found.");
    assert_eq!(*store.meta_writes.borrow(), 0);
}

#[test]
fn an_archive_merges_the_fields_of_the_execution_context() {
    // 設計「欄位經執行脈絡交給引擎」：欄位由宿主放進執行脈絡，封存把它寫進已封存的 metadata。
    let store = TestStore::with_meta("demo", META);
    store.put_artifact("demo", "tasks.md", "- [x] 1.1 done\n");
    let archive_fields = crate::fields::Fields::from([("host.archive-basis".to_string(), "commit".to_string())]);
    let ctx = ExecutionContext { workspace: Some(ghost_ws()), archive_fields: archive_fields.clone(), ..Default::default() };
    execute(&store, &ctx, archive_cmd("demo")).expect("archived");
    let archived = store.archived_metas.borrow();
    let meta = archived.values().next().expect("one archived change");
    assert_eq!(crate::fields::read(&crate::keylines::KeyLines::whole(meta)), archive_fields, "{meta}");
}

#[test]
fn a_command_that_is_not_an_archive_ignores_the_archive_fields_of_the_context() {
    let store = TestStore::default();
    let archive_fields = crate::fields::Fields::from([("host.seen".to_string(), "1".to_string())]);
    let ctx = ExecutionContext { workspace: Some(ghost_ws()), archive_fields, ..Default::default() };
    let new_change = Command::NewChange {
        name: "add-x".to_string(),
        description: None,
        schema: None,
        agent: None,
        from_discussion: None,
        last: false,
        fields: Default::default(),
    };
    execute(&store, &ctx, new_change).expect("created");
    let meta = store.read_change_meta("add-x").expect("the new change's metadata");
    assert!(!meta.contains("host.seen"), "{meta}");
}

#[test]
fn archive_reports_change_archived() {
    let store = TestStore::with_meta("demo", META);
    store.put_artifact("demo", "tasks.md", "- [x] 1.1 done\n");
    let (_, events) = ok(
        &store,
        Command::Archive {
            change: Some("demo".to_string()),
            skip_specs: false,
            no_validate: false,
            mark_tasks_complete: false,
            carry_review: false,
            carry_verify: false,
        },
    );
    assert_eq!(kinds(&events), ["change-archived"]);
    match &events[0] {
        DomainEvent::ChangeArchived { change, .. } => assert_eq!(change, "demo"),
        other => panic!("expected change-archived, got {other:?}"),
    }
}

#[test]
fn archive_never_consults_evidence_wherever_it_runs() {
    // 討論 evidence-gate-false-blocks：封存不再讀證據判生死,所以有沒有 host
    // workspace 都一樣通過——server bridge／Node SDK 的合成 workspace 曾是
    // 「一律判缺席」的地雷,現在連判的動作都不存在。
    let cmd = Command::Archive {
        change: Some("demo".to_string()),
        skip_specs: false,
        no_validate: false,
        mark_tasks_complete: false,
        carry_review: false,
            carry_verify: false,
    };

    for workspace in [None, Some(ghost_ws())] {
        let store = TestStore::with_meta("demo", META);
        store.put_artifact("demo", "tasks.md", "- [x] 1.1 done\n");
        execute(&store, &ExecutionContext { workspace, ..Default::default() }, cmd.clone())
            .expect("an evidence-less change archives with or without a host workspace");
        assert!(!store.change_exists("demo"), "the change moved into the archive");
    }
}

#[test]
fn archive_of_incomplete_change_is_refused() {
    // spec change-lifecycle「單筆封存的任務完成度守門」：任務未完成的單筆
    // Archive 經 runtime 分類為 refused，change 原地不動、無事件。
    let store = TestStore::with_meta("demo", META);
    store.put_artifact("demo", "tasks.md", "- [x] 1.1 a\n- [ ] 1.2 b\n- [ ] 1.3 c\n");
    let err = execute(
        &store,
        &ExecutionContext { workspace: Some(ghost_ws()), ..Default::default() },
        Command::Archive {
            change: Some("demo".to_string()),
            skip_specs: false,
            no_validate: false,
            mark_tasks_complete: false,
            carry_review: false,
            carry_verify: false,
        },
    )
    .expect_err("incomplete change must refuse archive");
    assert_eq!(err.code, ErrorCode::Refused);
    assert!(err.message.contains("1/3"), "evidence rides the message: {}", err.message);
    assert!(store.change_exists("demo"), "nothing moved on refusal");
}

#[test]
fn an_archive_the_documents_stop_is_an_error_with_a_type_of_its_own() {
    // remote-archive-flags D5：HTTP 入口靠來源的型別改回 409，命令層的碼維持
    // error，host.dispatch 的呼叫端看到的才不變。
    const DONE: &str = "- [x] 1.1 done\n";
    const EMPTY_DELTA: &str = "## MODIFIED Requirements\n";
    // (the delta, skip the structural check, the dated name is taken, how the message starts)
    let cases = [
        (Some(EMPTY_DELTA), false, false, "Validation failed:\n"),
        (Some(EMPTY_DELTA), true, false, "Failed to parse delta spec: "),
        (None, false, true, "Archived change '"),
    ];
    for (delta, no_validate, taken, starts) in cases {
        let store = TestStore::with_meta("demo", META);
        store.put_artifact("demo", "tasks.md", DONE);
        if let Some(delta) = delta {
            store.put_artifact("demo", "specs/auth/spec.md", delta);
        }
        // Tomorrow's name too, for a midnight between here and the archive.
        for days in 0..if taken { 2 } else { 0 } {
            let date = (chrono::Local::now() + chrono::Duration::days(days)).format("%Y-%m-%d");
            store.archived_metas.borrow_mut().insert(format!("{date}-demo"), META.to_string());
        }
        let err = execute(
            &store,
            &ExecutionContext::default(),
            Command::Archive {
                change: Some("demo".to_string()),
                skip_specs: false,
                no_validate,
                mark_tasks_complete: false,
                carry_review: false,
                carry_verify: false,
            },
        )
        .expect_err("the documents stop the archive");
        assert_eq!(err.code, ErrorCode::Error, "{}", err.message);
        assert!(err.message.starts_with(starts), "{}", err.message);
        let source = err.source.as_ref().expect("the original error rides along");
        assert!(source.is::<crate::archive::NotArchivable>(), "{source:?}");
        assert!(store.change_exists("demo"), "nothing moved on refusal");
    }
}

#[test]
fn archive_of_incomplete_change_refuses_before_the_merge_gate() {
    // 守門序只在 archive() 一份（design D2）：CLI 單筆與 server 都經此 Command，
    // 任務未完成＋delta 過期時任務守門先拒，merge 拒絕字串不出現。
    let store = TestStore::with_meta("demo", META);
    store.put_artifact("demo", "tasks.md", "- [ ] 1.1 a\n");
    store.put_artifact(
        "demo",
        "specs/auth/spec.md",
        "## ADDED Requirements\n\n### Requirement: R1\n\nIt SHALL work.\n\n#### Scenario: ok\n\n- **WHEN** used\n- **THEN** works\n",
    );
    store.canonical.borrow_mut().insert(
        "auth".to_string(),
        "# auth Specification\n\n## Purpose\n\nAuth.\n\n## Requirements\n\n### Requirement: R1\n\nIt SHALL work.\n\n#### Scenario: ok\n\n- **WHEN** used\n- **THEN** works\n".to_string(),
    );
    let err = execute(
        &store,
        &ExecutionContext { workspace: Some(ghost_ws()), ..Default::default() },
        Command::Archive {
            change: Some("demo".to_string()),
            skip_specs: false,
            no_validate: false,
            mark_tasks_complete: false,
            carry_review: false,
            carry_verify: false,
        },
    )
    .expect_err("incomplete change must refuse archive");
    assert_eq!(err.code, ErrorCode::Refused);
    assert!(err.message.contains("0/1 tasks complete"), "task gate first: {}", err.message);
    assert!(!err.message.contains("cannot be archived"), "merge refusal never reached: {}", err.message);
    assert!(store.change_exists("demo"), "nothing moved on refusal");
}

#[test]
fn discard_reports_change_discarded() {
    let store = TestStore::with_meta("demo", META);
    let (_, events) = ok(
        &store,
        Command::Discard { change: "demo".to_string(), force: false },
    );
    assert_eq!(kinds(&events), ["change-discarded"]);
}

#[test]
fn discard_of_started_change_is_refused_without_force() {
    // Spec scenario 需 --force 的拒絕: started work refuses without --force,
    // classified refused, no files deleted, no events.
    let store = TestStore::with_meta("demo", "schema: spec-driven\nstarted_at: 2026-07-10\n");
    let err = execute(
        &store,
        &ExecutionContext { workspace: Some(ghost_ws()), ..Default::default() },
        Command::Discard { change: "demo".to_string(), force: false },
    )
    .expect_err("started change must refuse discard");
    assert_eq!(err.code, ErrorCode::Refused);
    assert!(store.change_exists("demo"), "nothing deleted on refusal");
}

#[test]
fn review_verbs_execute_over_commands_with_events_and_actor() {
    // design D4a：review 動詞家族經 Command 分派（server 承載的動詞契約）——
    // 一條真實生命週期；stamp 取 ctx.actor 落 reviewed_by、scope 由提交端預算；
    // 查無映 NotFound（server 404）。
    let store = TestStore::with_meta("demo", META);
    store.put_artifact("demo", "tasks.md", "- [x] 1 a\n");
    let (outcome, ev) = ok(
        &store,
        Command::ReviewAddRound {
            change: "demo".to_string(),
            content: "**Scope**: src/lib.rs\n".to_string(),
        },
    );
    match outcome {
        CommandOutcome::ReviewAddRound(o) => {
            assert_eq!((o.change.as_str(), o.round), ("demo", 1));
        }
        other => panic!("expected review add-round outcome, got {other:?}"),
    }
    assert_eq!(kinds(&ev), ["review-round-added"]);

    let (outcome, ev) = ok(&store, Command::ReviewShow { change: "demo".to_string() });
    match outcome {
        CommandOutcome::ReviewShow(o) => {
            assert_eq!(o.ticket.last_round().scope, ["src/lib.rs"]);
        }
        other => panic!("expected review show outcome, got {other:?}"),
    }
    assert!(ev.is_empty(), "show is a query and never produces events");

    let ctx = ExecutionContext {
        actor: Some("Rev <r@example.com>".to_string()),
        ..Default::default()
    };
    let hash = crate::station::content_fingerprint("fn lib() {}\n");
    let (_, ev) = execute(
        &store,
        &ctx,
        Command::ReviewStamp {
            change: "demo".to_string(),
            accept: false,
            tool: Some("claude".to_string()),
            head_commit: Some("0123456789ab".to_string()),
            scope: vec![crate::model::ReviewedScopeEntry {
                path: "src/lib.rs".to_string(),
                hash,
            }],
            missing: vec![],
        },
    )
    .expect("stamp executes");
    assert_eq!(kinds(&ev), ["review-stamped"]);
    let meta = crate::model::ChangeMeta::from_text(Some(&store.meta("demo")))
        .expect("meta parses");
    assert_eq!(meta.reviewed_by.as_deref(), Some("Rev <r@example.com>"));
    assert_eq!(meta.reviewed_with.as_deref(), Some("claude"));
    assert_eq!(meta.reviewed_commit.as_deref(), Some("0123456789ab"));

    let (_, ev) = ok(
        &store,
        Command::ReviewAddRound {
            change: "demo".to_string(),
            content: "**Scope**: src/lib.rs\n".to_string(),
        },
    );
    assert_eq!(kinds(&ev), ["review-round-added"]);
    let (_, ev) = ok(&store, Command::ReviewDiscard { change: "demo".to_string() });
    assert_eq!(kinds(&ev), ["review-discarded"]);

    let err = execute(
        &store,
        &ExecutionContext::default(),
        Command::ReviewShow { change: "demo".to_string() },
    )
    .expect_err("no ticket left after discard");
    assert_eq!(err.code, ErrorCode::NotFound, "missing ticket maps to 404: {}", err.message);
}

#[test]
fn stamp_outcomes_and_events_carry_the_commit_the_stamp_recorded() {
    // spec「蓋章事件帶 commit 與流程設定變動的事件」：帶 commit 的蓋章，結果、事件與
    // metadata 是同一個值；沒有帶時事件沒有 commit。design D1：值取自記下來的
    // commit——請求帶了前後空白，事件帶的是去掉空白後寫進 metadata 的那個。
    const SHA: &str = "0123456789abcdef0123456789abcdef01234567";
    let store = TestStore::with_meta("demo", META);
    store.put_artifact("demo", "tasks.md", "- [x] 1 a\n");
    let round = "**Scope**: src/lib.rs\n".to_string();
    let scope = || {
        vec![crate::model::ReviewedScopeEntry {
            path: "src/lib.rs".to_string(),
            hash: crate::station::content_fingerprint("fn lib() {}\n"),
        }]
    };

    ok(&store, Command::ReviewAddRound { change: "demo".to_string(), content: round.clone() });
    let (outcome, ev) = ok(
        &store,
        Command::ReviewStamp {
            change: "demo".to_string(),
            accept: false,
            tool: None,
            head_commit: Some(SHA.to_string()),
            scope: scope(),
            missing: vec![],
        },
    );
    let CommandOutcome::ReviewStamp(o) = outcome else { panic!("expected review stamp, got {outcome:?}") };
    assert_eq!(o.commit.as_deref(), Some(SHA));
    match &ev[..] {
        [DomainEvent::ReviewStamped { change, commit, .. }] => {
            assert_eq!((change.as_str(), commit.as_deref()), ("demo", Some(SHA)));
        }
        other => panic!("expected one review-stamped event, got {other:?}"),
    }
    let meta = crate::model::ChangeMeta::from_text(Some(&store.meta("demo"))).expect("meta parses");
    assert_eq!(meta.reviewed_commit.as_deref(), Some(SHA));

    ok(&store, Command::VerifyAddRound { change: "demo".to_string(), content: round.clone() });
    let (outcome, ev) = ok(
        &store,
        Command::VerifyStamp {
            change: "demo".to_string(),
            accept: false,
            tool: None,
            head_commit: None,
            scope: scope(),
            missing: vec![],
        },
    );
    let CommandOutcome::VerifyStamp(o) = outcome else { panic!("expected verify stamp, got {outcome:?}") };
    assert_eq!(o.commit, None);
    match &ev[..] {
        [DomainEvent::VerifyStamped { change, commit, .. }] => {
            assert_eq!((change.as_str(), commit.as_deref()), ("demo", None));
        }
        other => panic!("expected one verify-stamped event, got {other:?}"),
    }

    ok(&store, Command::VerifyAddRound { change: "demo".to_string(), content: round });
    let (outcome, ev) = ok(
        &store,
        Command::VerifyStamp {
            change: "demo".to_string(),
            accept: false,
            tool: None,
            head_commit: Some(format!("  {SHA}\n")),
            scope: scope(),
            missing: vec![],
        },
    );
    let CommandOutcome::VerifyStamp(o) = outcome else { panic!("expected verify stamp, got {outcome:?}") };
    assert_eq!(o.commit.as_deref(), Some(SHA));
    match &ev[..] {
        [DomainEvent::VerifyStamped { commit, .. }] => assert_eq!(commit.as_deref(), Some(SHA)),
        other => panic!("expected one verify-stamped event, got {other:?}"),
    }
    let meta = crate::model::ChangeMeta::from_text(Some(&store.meta("demo"))).expect("meta parses");
    assert_eq!(meta.verified_commit.as_deref(), Some(SHA));
}

#[test]
fn discuss_verbs_report_their_events() {
    // 覆蓋表 discuss 全系列（new/context/add-round/conclude/link/seal/
    // archive）：一條真實生命週期，每步斷言恰一筆對應事件。
    let store = TestStore::default();
    let (_, ev) = ok(
        &store,
        Command::DiscussNew {
            topic: "API auth".to_string(),
            slug: Some("api-auth".to_string()),
            kind: None,
            fields: Default::default(),
        },
    );
    assert_eq!(kinds(&ev), ["discussion-created"]);
    match &ev[0] {
        DomainEvent::DiscussionCreated { slug, .. } => assert_eq!(slug, "api-auth"),
        other => panic!("expected discussion-created, got {other:?}"),
    }

    let (_, ev) = ok(
        &store,
        Command::DiscussContext {
            slug: "api-auth".to_string(),
            content: "框架：假設訪談模式。\n".to_string(),
        },
    );
    assert_eq!(kinds(&ev), ["discussion-context-set"]);

    let (_, ev) = ok(
        &store,
        Command::DiscussAddRound {
            slug: "api-auth".to_string(),
            mode: "assumptions".to_string(),
            content: "第一輪內容。\n".to_string(),
        },
    );
    assert_eq!(kinds(&ev), ["discussion-round-added"]);

    let (_, ev) = ok(
        &store,
        Command::DiscussConclude {
            slug: "api-auth".to_string(),
            content: "結論：做。\n".to_string(),
            hold: false,
        },
    );
    assert_eq!(kinds(&ev), ["discussion-concluded"]);

    // link + seal need a change to bind to.
    ok(
        &store,
        Command::NewChange {
            name: "auth-change".to_string(),
            description: None,
            schema: None,
            agent: None,
            from_discussion: None,
            last: false,
            fields: Default::default(),
        },
    );
    let (_, ev) = ok(
        &store,
        Command::DiscussLink {
            slug: "api-auth".to_string(),
            change: "auth-change".to_string(),
        },
    );
    // The first link writes the change's from_discussion, so the change has its own event.
    assert_eq!(kinds(&ev), ["discussion-linked", "change-provenance-changed"]);

    let (_, ev) = ok(
        &store,
        Command::DiscussSeal {
            slug: "api-auth".to_string(),
            change: "auth-change".to_string(),
            last: false,
        },
    );
    assert_eq!(kinds(&ev), ["discussion-sealed"]);

    let (_, ev) = ok(&store, Command::DiscussArchive { slug: "api-auth".to_string() });
    assert_eq!(kinds(&ev), ["discussion-archived"]);
}

#[test]
fn discuss_archive_ignores_the_hold_flag() {
    // 手動封存是「放棄後續刀」的明示出口：帶 hold 的記錄照常封存。
    let store = TestStore::with_live_discussion(
        "staged",
        "---\nslug: staged\nstatus: promoted\npromoted_to: cut-a\ncreated: 2026-07-10\nhold: true\n---\n\n# Discussion: staged\n\n## Conclusion\n\n**Decision**: cut-b later\n",
    );

    let (_, events) = ok(&store, Command::DiscussArchive { slug: "staged".to_string() });

    assert_eq!(kinds(&events), ["discussion-archived"]);
    assert!(store.archived_discussion_exists("staged"));
    assert!(!store.live_discussion_exists("staged"));
}

// === language replace／discuss restore（language-replace-and-discuss-restore D1、D5） ===

const ARCHIVED_DEMO: &str = "---\nslug: demo-topic\nstatus: promoted\npromoted_to: cut-a\ncreated: 2026-11-10\n---\n\n# Discussion: demo\n\n## Context\n\n背景  \n\n## Rounds\n\n## Conclusion\n\n**Decision**: cut-b later\n";

fn language_store(existing: Option<&str>) -> TestStore {
    let store = TestStore::default();
    *store.language.borrow_mut() = existing.map(str::to_string);
    store
}

fn replace_language(store: &TestStore, content: &str) -> Result<(CommandOutcome, Vec<DomainEvent>), CommandError> {
    execute(store, &ExecutionContext::default(), Command::LanguageReplace { content: content.to_string() })
}

/// A store whose discussion `demo-topic` was archived the way the engine
/// archives: under the record's creation date.
fn archived_demo_store() -> TestStore {
    let store = TestStore::with_live_discussion("demo-topic", ARCHIVED_DEMO);
    ok(&store, Command::DiscussArchive { slug: "demo-topic".to_string() });
    store
}

fn restore(store: &TestStore, slug: &str) -> Result<(CommandOutcome, Vec<DomainEvent>), CommandError> {
    execute(store, &ExecutionContext::default(), Command::DiscussRestore { slug: slug.to_string() })
}

#[test]
fn language_replace_follows_the_spec_example_table() {
    // verb-contract「詞彙文件的寫入動詞」Example「輸入與結果」：一列一個案例。
    // (既有文件, stdin, created；None＝拒絕且文件不變)
    let rows: [(Option<&str>, &str, Option<bool>); 4] = [
        (Some("# Old\n"), "# Language\n\n## 詞彙\n", Some(false)),
        (None, "# Language\n", Some(true)),
        (Some("# Old\n"), "", None),
        (Some("# Old\n"), "   \n\n", None),
    ];
    for (existing, stdin, created) in rows {
        let store = language_store(existing);
        match (replace_language(&store, stdin), created) {
            (Ok((CommandOutcome::LanguageReplace(o), events)), Some(created)) => {
                assert_eq!(o.created, created, "stdin {stdin:?}");
                assert_eq!(store.read_language().as_deref(), Some(stdin), "the content lands as given");
                assert_eq!(kinds(&events), ["language-replaced"]);
                assert_eq!(*store.language_writes.borrow(), 1, "one write");
            }
            (Err(e), None) => {
                assert_eq!(e.code, ErrorCode::InvalidArgv, "stdin {stdin:?}: {}", e.message);
                assert!(e.message.contains("empty"), "the message names the empty content: {}", e.message);
                assert_eq!(store.read_language().as_deref(), existing, "the document is unchanged");
                assert_eq!(*store.language_writes.borrow(), 0, "zero writes");
            }
            (other, _) => panic!("stdin {stdin:?}: unexpected {other:?}"),
        }
    }
}

#[test]
fn language_replace_writes_the_content_untouched() {
    // D1：內容原樣寫入，不補也不刪結尾換行；頭尾的空白也留著。
    for content in ["# L", "\n\n# L\n\n\n", "  # L  \r\n"] {
        let store = language_store(Some("# Old\n"));
        replace_language(&store, content).expect("a non-empty document is written");
        assert_eq!(store.read_language().as_deref(), Some(content));
    }
}

#[test]
fn language_replace_shows_a_hook_the_size_and_never_the_text() {
    // D1：掛鉤看到的參數只有內文的位元組數。
    let cmd = Command::LanguageReplace { content: "# 詞彙\n".to_string() };
    assert_eq!(cmd.name(), "language-replace");
    assert_eq!(cmd.params(), serde_json::json!({ "bytes": 9 }));
}

#[test]
fn discuss_restore_brings_the_record_back_unchanged() {
    // discussion-docs「搬回被隨行封存的討論」。
    let store = archived_demo_store();

    let (outcome, events) = restore(&store, "demo-topic").expect("the archived record comes back");

    match outcome {
        CommandOutcome::DiscussRestore(o) => {
            assert_eq!(o.slug, "demo-topic");
            assert_eq!(o.restored_from, "2026-11-10-demo-topic.md", "the name the archive gave it, no folder");
        }
        other => panic!("unexpected outcome {other:?}"),
    }
    assert_eq!(kinds(&events), ["discussion-restored"]);
    assert!(matches!(&events[0], DomainEvent::DiscussionRestored { slug, .. } if slug == "demo-topic"));
    assert_eq!(store.discussion("demo-topic"), ARCHIVED_DEMO, "byte-for-byte");
    assert!(!store.archived_discussion_exists("demo-topic"));
    // 搬回之後每個動詞都把它當成進行中的記錄。
    let (_, events) = ok(
        &store,
        Command::DiscussAddRound { slug: "demo-topic".to_string(), mode: "explore".to_string(), content: "再談一輪".to_string() },
    );
    assert_eq!(kinds(&events), ["discussion-round-added"]);
}

#[test]
fn discuss_restore_refuses_when_a_live_record_exists() {
    // 「已有進行中的記錄時拒絕」：兩份記錄都逐位元不變。
    let store = archived_demo_store();
    store.discussions.borrow_mut().insert("demo-topic".to_string(), "live text\n".to_string());

    let err = restore(&store, "demo-topic").expect_err("a live record blocks the restore");

    assert_eq!(err.code, ErrorCode::Refused, "{}", err.message);
    assert!(err.message.contains("demo-topic") && err.message.contains("already"), "{}", err.message);
    assert_eq!(store.discussion("demo-topic"), "live text\n");
    assert_eq!(store.archived_discussions.borrow().get("demo-topic").map(String::as_str), Some(ARCHIVED_DEMO));
}

#[test]
fn discuss_restore_without_an_archived_record_is_not_found() {
    // 「沒有封存的記錄」：零寫入。
    let store = archived_demo_store();

    let err = restore(&store, "ghost").expect_err("nothing to restore");

    assert_eq!(err.code, ErrorCode::NotFound, "{}", err.message);
    assert!(err.message.contains("ghost") && err.message.contains("archived"), "{}", err.message);
    assert!(!store.live_discussion_exists("ghost"));
    assert!(store.archived_discussion_exists("demo-topic"), "the other record is untouched");
}

#[test]
fn discuss_restore_takes_only_a_name_that_can_be_a_slug() {
    // 稽核：slug 不能用來指向別的位置——不是單一名稱就在讀寫之前拒絕。
    let store = archived_demo_store();
    for slug in ["", ".", "..", "../demo-topic", "archive/2026-11-10-demo-topic", "a\\b"] {
        let err = restore(&store, slug).expect_err("not a slug");
        assert_eq!(err.code, ErrorCode::InvalidArgv, "slug {slug:?}: {}", err.message);
    }
    assert!(store.archived_discussion_exists("demo-topic"));
    assert!(store.discussions.borrow().is_empty(), "zero writes");
}

#[test]
fn the_archived_refusals_point_at_discuss_restore() {
    // discussion-docs「已封存的拒絕訊息指向 restore」：四個動詞、同一個指路。
    let store = archived_demo_store();
    store.metas.borrow_mut().insert("cut-b".to_string(), "schema: spec-driven\ncreated: 2026-11-12\n".to_string());
    let slug = || "demo-topic".to_string();
    let attempts: [(Command, &str); 4] = [
        (Command::DiscussAddRound { slug: slug(), mode: "explore".to_string(), content: "x".to_string() }, "continue it"),
        (
            Command::DiscussPromote { slug: slug(), name: Some("cut-c".to_string()), last: false, fields: Default::default() },
            "promote it",
        ),
        (Command::DiscussLink { slug: slug(), change: "cut-b".to_string() }, "link it"),
        (Command::DiscussSeal { slug: slug(), change: "cut-b".to_string(), last: false }, "seal it"),
    ];
    for (cmd, tail) in attempts {
        let name = cmd.name();
        let err = execute(&store, &ExecutionContext::default(), cmd).expect_err("an archived record refuses");
        assert_eq!(
            err.message,
            format!("discussion 'demo-topic' is archived — run `speclink discuss restore demo-topic` to {tail}"),
            "{name}"
        );
        assert!(!err.message.contains("move it out of"), "{name}");
    }
    assert_eq!(store.archived_discussions.borrow().get("demo-topic").map(String::as_str), Some(ARCHIVED_DEMO));
}

// --- discuss set-cut（discuss-set-cut D1、D3）---

/// 討論 talk-a：已轉出到 b，結論有 cut 1 與 cut 3。
const SET_CUT_DEMO: &str = "---\nslug: talk-a\nstatus: promoted\npromoted_to: b\ncreated: 2026-11-10\n---\n\n# Discussion: talk\n\n## Context\n\n背景\n\n## Rounds\n\n## Conclusion\n\n**Decision**: 分刀。\n\n- **cut 1 `a`**: 一\n- **cut 3 `name-a`**: 第三刀\n";

fn set_cut(
    store: &TestStore,
    slug: &str,
    cut: &str,
    changes: &[&str],
) -> Result<(CommandOutcome, Vec<DomainEvent>), CommandError> {
    let changes = changes.iter().map(|c| c.to_string()).collect();
    execute(store, &ExecutionContext::default(), Command::DiscussSetCut { slug: slug.into(), cut: cut.into(), changes })
}

#[test]
fn discuss_set_cut_reports_the_cut_and_emits_one_event() {
    // discussion-docs「以 set-cut 動詞改寫結論一刀的變更名稱」：先宣告名單再逐一建立。
    let store = TestStore::with_live_discussion("talk-a", SET_CUT_DEMO);

    let (outcome, events) = set_cut(&store, "talk-a", "cut3", &["b", "c", "d"]).expect("the cut is set");

    match outcome {
        CommandOutcome::DiscussSetCut(o) => {
            assert_eq!(o.slug, "talk-a");
            assert_eq!(o.cut, "cut 3", "the number as the conclusion writes it");
            assert_eq!(o.changes, ["b", "c", "d"]);
            assert_eq!(o.previous_changes, ["name-a"]);
            assert_eq!(o.unpromoted, ["c", "d"]);
            assert!(o.changed);
        }
        other => panic!("unexpected outcome {other:?}"),
    }
    assert_eq!(kinds(&events), ["discussion-cut-set"]);
    assert!(matches!(&events[0], DomainEvent::DiscussionCutSet { slug, cut, .. } if slug == "talk-a" && cut == "cut 3"));
    assert_eq!(store.discussion("talk-a"), SET_CUT_DEMO.replace("**cut 3 `name-a`**", "**cut 3 `b` `c` `d`**"));
    assert_eq!(*store.discussion_writes.borrow(), 1);
    assert_eq!(*store.meta_writes.borrow(), 0, "no change metadata is written");
}

#[test]
fn discuss_set_cut_with_the_same_list_writes_and_emits_nothing() {
    let store = TestStore::with_live_discussion("talk-a", SET_CUT_DEMO);

    let (outcome, events) = set_cut(&store, "talk-a", "cut 3", &["name-a"]).expect("nothing to change is a success");

    match outcome {
        CommandOutcome::DiscussSetCut(o) => {
            assert!(!o.changed);
            assert_eq!(o.changes, ["name-a"]);
            assert_eq!(o.previous_changes, ["name-a"]);
        }
        other => panic!("unexpected outcome {other:?}"),
    }
    assert!(events.is_empty(), "no event when nothing was written");
    assert_eq!(*store.discussion_writes.borrow(), 0, "zero writes");
    assert_eq!(store.discussion("talk-a"), SET_CUT_DEMO);
}

#[test]
fn discuss_set_cut_refusals_carry_their_own_codes() {
    // D3：每一種拒絕各自的代碼，全部零寫入。
    let store = TestStore::with_live_discussion("talk-a", SET_CUT_DEMO);
    let mut live = store.discussions.borrow_mut();
    live.insert("open-talk".into(), SET_CUT_DEMO.replace("**Decision**: 分刀。\n\n- **cut 1 `a`**: 一\n- **cut 3 `name-a`**: 第三刀\n", "<!-- Written by `speclink discuss conclude` -->\n"));
    live.insert("no-cut".into(), SET_CUT_DEMO.replace("- **cut 1 `a`**: 一\n- **cut 3 `name-a`**: 第三刀\n", "- 一般細節\n"));
    live.insert("twin".into(), SET_CUT_DEMO.replace("cut 1 `a`", "Cut 3 `a`"));
    live.insert("copy".into(), format!("{SET_CUT_DEMO}\n**Rationale**: 理由。\n\n- **cut 3 `name-a`**: 第三刀\n"));
    live.insert("label-cut".into(), SET_CUT_DEMO.replace("**Decision**: 分刀。\n\n- **cut 1 `a`**: 一\n", "**Decision**: - **cut 1 `a`**: 一\n"));
    drop(live);
    store.archived_discussions.borrow_mut().insert("old-talk".into(), SET_CUT_DEMO.replace("talk-a", "old-talk"));
    let before = store.discussions.borrow().clone();
    let rows: &[(&str, &str, &[&str], ErrorCode, &str)] = &[
        ("a/b", "cut 3", &["b"], ErrorCode::InvalidArgv, "one name"),
        ("..", "cut 3", &["b"], ErrorCode::InvalidArgv, "one name"),
        ("talk-a", "cut 3", &["Add X"], ErrorCode::InvalidArgv, "Add X"),
        ("talk-a", "cut 3", &[], ErrorCode::InvalidArgv, "no change name"),
        ("ghost", "cut 3", &["b"], ErrorCode::NotFound, "discussion 'ghost' not found"),
        (
            "old-talk",
            "cut 1",
            &["b"],
            ErrorCode::Refused,
            "discussion 'old-talk' is archived — run `speclink discuss restore old-talk` to change its cuts",
        ),
        ("open-talk", "cut 1", &["b"], ErrorCode::NotFound, "no cuts"),
        ("no-cut", "cut 1", &["b"], ErrorCode::NotFound, "no cuts"),
        ("talk-a", "cut 9", &["b"], ErrorCode::NotFound, "its cuts: cut 1, cut 3"),
        ("twin", "cut 3", &["b"], ErrorCode::Refused, "more than one cut numbered"),
        // 同一行在結論裡出現兩次、刀不在 `- ` 起頭的一行：都是 refused，訊息各說各的原因。
        ("copy", "cut 3", &["b"], ErrorCode::Refused, "appears more than once"),
        ("label-cut", "cut 1", &["b"], ErrorCode::Refused, "cannot be rewritten in place"),
    ];
    for (slug, cut, changes, code, needle) in rows {
        let err = set_cut(&store, slug, cut, changes).expect_err("refused");
        assert_eq!(err.code, *code, "{slug} {cut} {changes:?}: {}", err.message);
        assert!(err.message.contains(needle), "{slug} {cut} {changes:?}: {}", err.message);
    }
    assert_eq!(*store.discussion_writes.borrow(), 0, "zero writes");
    assert_eq!(*store.discussions.borrow(), before);
}

#[test]
fn discuss_set_cut_shows_a_hook_its_three_params() {
    let cmd = Command::DiscussSetCut { slug: "talk-a".into(), cut: "cut 3".into(), changes: vec!["b".into(), "c".into()] };
    assert_eq!(cmd.name(), "discuss-set-cut");
    assert_eq!(cmd.params(), serde_json::json!({ "slug": "talk-a", "cut": "cut 3", "changes": ["b", "c"] }));
}

#[test]
fn discuss_discard_reports_discussion_discarded() {
    let store = TestStore::with_live_discussion(
        "scrap-idea",
        "---\nslug: scrap-idea\nstatus: open\ncreated: 2026-07-10\n---\n\n# Discussion: scrap\n",
    );
    let (_, events) = ok(
        &store,
        Command::DiscussDiscard { slug: "scrap-idea".to_string(), force: false },
    );
    assert_eq!(kinds(&events), ["discussion-discarded"]);
    assert!(!store.live_discussion_exists("scrap-idea"));
}

#[test]
fn promote_reports_promoted_and_change_created() {
    // Spec scenario 複合動詞回報多筆事件.
    let store = TestStore::default();
    ok(
        &store,
        Command::DiscussNew {
            topic: "API auth".to_string(),
            slug: Some("api-auth".to_string()),
            kind: None,
            fields: Default::default(),
        },
    );
    ok(
        &store,
        Command::DiscussConclude {
            slug: "api-auth".to_string(),
            content: "結論：轉正。\n".to_string(),
            hold: false,
        },
    );
    let (_, events) = ok(
        &store,
        Command::DiscussPromote { slug: "api-auth".to_string(), name: None, last: false, fields: Default::default() },
    );
    assert_eq!(kinds(&events), ["discussion-promoted", "change-created"]);
    match (&events[0], &events[1]) {
        (
            DomainEvent::DiscussionPromoted { slug, change, .. },
            DomainEvent::ChangeCreated { change: created, .. },
        ) => {
            assert_eq!(slug, "api-auth");
            assert_eq!(change, "api-auth");
            assert_eq!(created, "api-auth");
        }
        other => panic!("expected promoted+created, got {other:?}"),
    }
}

// --- 一次提交的事件涵蓋它寫到的每個變更與討論（cross-resource-events-and-event-names）---

/// One event the way the spec's example table writes it: `kind(subject,
/// attached change name)`. Only the kinds these tests produce have a shape.
fn ev(e: &DomainEvent) -> String {
    let names: Vec<&str> = match e {
        DomainEvent::ChangeCreated { change, .. }
        | DomainEvent::ChangeArchived { change, .. }
        | DomainEvent::ChangeDiscarded { change, .. }
        | DomainEvent::ChangeProvenanceChanged { change, .. } => vec![change],
        DomainEvent::DiscussionConcluded { slug, .. } | DomainEvent::DiscussionArchived { slug, .. } => vec![slug],
        DomainEvent::DiscussionPromoted { slug, change, .. }
        | DomainEvent::DiscussionLinked { slug, change, .. }
        | DomainEvent::DiscussionSealed { slug, change, .. }
        | DomainEvent::DiscussionUnlinked { slug, change, .. } => vec![slug, change],
        other => panic!("no example shape for {other:?}"),
    };
    format!("{}({})", e.kind(), names.join(", "))
}

fn evs(events: &[DomainEvent]) -> Vec<String> {
    events.iter().map(ev).collect()
}

/// Discussion `two` with a real conclusion, in `status`, spun out to `promoted_to`.
fn two(status: &str, promoted_to: Option<&str>) -> String {
    let promoted = promoted_to.map(|c| format!("promoted_to: {c}\n")).unwrap_or_default();
    format!(
        "---\ntopic: two\nslug: two\nstatus: {status}\n{promoted}created: 2026-11-01\n---\n\n\
         # Discussion: two\n\n## Conclusion\n\n**Decision**: x\n"
    )
}

fn new_change_from(name: &str, from_discussion: Option<&str>) -> Command {
    Command::NewChange {
        name: name.to_string(),
        description: None,
        schema: None,
        agent: None,
        from_discussion: from_discussion.map(str::to_string),
        last: false,
        fields: Default::default(),
    }
}

fn archive_cmd(name: &str) -> Command {
    Command::Archive {
        change: Some(name.to_string()),
        skip_specs: false,
        no_validate: false,
        mark_tasks_complete: false,
        carry_review: false,
        carry_verify: false,
    }
}

fn conclude_two() -> Command {
    Command::DiscussConclude { slug: "two".to_string(), content: "結論：做。\n".to_string(), hold: false }
}

#[test]
fn new_change_from_a_discussion_also_reports_the_discussion_it_promoted() {
    let store = TestStore::with_live_discussion("two", &two("concluded", None));
    let (_, events) = ok(&store, new_change_from("add-two", Some("two")));
    assert_eq!(evs(&events), ["change-created(add-two)", "discussion-promoted(two, add-two)"]);

    let (_, events) = ok(&store, new_change_cmd("solo"));
    assert_eq!(evs(&events), ["change-created(solo)"], "no source discussion — the event is as before");
}

#[test]
fn archive_also_reports_each_discussion_it_archives_along() {
    let store = TestStore::with_meta("add-two", "schema: spec-driven\nfrom_discussion: two\n");
    store.put_artifact("add-two", "tasks.md", "- [x] 1.1 done\n");
    store.discussions.borrow_mut().insert("two".into(), two("promoted", Some("add-two")));
    let (_, events) = ok(&store, archive_cmd("add-two"));
    assert_eq!(evs(&events), ["change-archived(add-two)", "discussion-archived(two)"]);
    assert!(store.archived_discussion_exists("two"));
}

#[test]
fn archive_reports_no_discussion_that_another_change_keeps_live() {
    let store = TestStore::with_meta("add-two", "schema: spec-driven\nfrom_discussion: two\n");
    store.metas.borrow_mut().insert("add-three".into(), "schema: spec-driven\nfrom_discussion: two\n".into());
    store.put_artifact("add-two", "tasks.md", "- [x] 1.1 done\n");
    store.discussions.borrow_mut().insert("two".into(), two("promoted", Some("add-two, add-three")));
    let (_, events) = ok(&store, archive_cmd("add-two"));
    assert_eq!(evs(&events), ["change-archived(add-two)"]);
    assert!(store.live_discussion_exists("two"));
}

#[test]
fn discard_also_reports_each_discussion_it_unlinks() {
    // Spec scenario 廢棄變更時解開的討論有自己的事件.
    let store = TestStore::with_meta("add-two", "schema: spec-driven\nfrom_discussion: two\n");
    store.discussions.borrow_mut().insert("two".into(), two("promoted", Some("add-two")));
    let (_, events) = ok(&store, Command::Discard { change: "add-two".to_string(), force: false });
    assert_eq!(evs(&events), ["change-discarded(add-two)", "discussion-unlinked(two, add-two)"]);

    // Example row: no source discussion — one event, as before.
    let store = TestStore::with_meta("add-two", META);
    let (_, events) = ok(&store, Command::Discard { change: "add-two".to_string(), force: false });
    assert_eq!(evs(&events), ["change-discarded(add-two)"]);
}

#[test]
fn conclude_that_archives_the_record_also_reports_the_archive() {
    // Spec scenario 順手封存的結論回報封存事件: add-two is no longer active.
    let store = TestStore::with_live_discussion("two", &two("promoted", Some("add-two")));
    let (_, events) = ok(&store, conclude_two());
    assert_eq!(evs(&events), ["discussion-concluded(two)", "discussion-archived(two)"]);
    assert!(store.archived_discussion_exists("two"));
}

#[test]
fn reconclude_reports_only_the_changes_it_newly_flags() {
    // Spec scenario 重新結論只為新記上標記的變更回報.
    let store = TestStore::with_meta("add-two", "schema: spec-driven\nfrom_discussion: two\n");
    store.discussions.borrow_mut().insert("two".into(), two("promoted", Some("add-two")));
    let (_, events) = ok(&store, conclude_two());
    assert_eq!(evs(&events), ["discussion-concluded(two)", "change-provenance-changed(add-two)"]);

    let (outcome, events) = ok(&store, conclude_two());
    assert_eq!(evs(&events), ["discussion-concluded(two)"], "add-two already carries the flag");
    match outcome {
        CommandOutcome::DiscussConclude(o) => {
            assert_eq!(o.restale_flagged, ["add-two"], "restale_flagged keeps its meaning")
        }
        other => panic!("expected a conclude outcome, got {other:?}"),
    }
}

#[test]
fn link_and_seal_report_the_change_only_when_they_write_it() {
    // Spec scenario link 與 seal 只在改到變更時多回報.
    let store = TestStore::with_meta("add-two", "schema: spec-driven\nfrom_discussion: two\nrestale_from: two\n");
    store.metas.borrow_mut().insert("add-three".into(), META.into());
    store.discussions.borrow_mut().insert("two".into(), two("promoted", Some("add-two")));
    let link = || Command::DiscussLink { slug: "two".to_string(), change: "add-three".to_string() };
    let seal = || Command::DiscussSeal { slug: "two".to_string(), change: "add-two".to_string(), last: false };

    assert_eq!(evs(&ok(&store, link()).1), ["discussion-linked(two, add-three)", "change-provenance-changed(add-three)"]);
    assert_eq!(evs(&ok(&store, link()).1), ["discussion-linked(two, add-three)"]);
    assert_eq!(evs(&ok(&store, seal()).1), ["discussion-sealed(two, add-two)", "change-provenance-changed(add-two)"]);
    assert_eq!(evs(&ok(&store, seal()).1), ["discussion-sealed(two, add-two)"]);
}

#[test]
fn promote_keeps_its_two_events_in_their_order() {
    let store = TestStore::with_live_discussion("two", &two("concluded", None));
    let (_, events) = ok(
        &store,
        Command::DiscussPromote {
            slug: "two".to_string(),
            name: Some("add-two".to_string()),
            last: false,
            fields: Default::default(),
        },
    );
    assert_eq!(evs(&events), ["discussion-promoted(two, add-two)", "change-created(add-two)"]);
}

#[test]
fn every_reported_event_name_is_in_the_event_name_list() {
    // Spec scenario 回報的事件名稱都在清單裡.
    let store = TestStore::with_live_discussion("two", &two("concluded", None));
    let mut names = Vec::new();
    for cmd in [
        new_change_cmd("demo"),
        Command::NewArtifact {
            kind: "tasks".to_string(),
            capability: None,
            change: Some("demo".to_string()),
            content: Some("## 1. S\n\n- [ ] 1.1 a\n".to_string()),
            force: true,
            new_capability: false,
        },
        Command::TaskDone { task_id: "1".to_string(), change: Some("demo".to_string()), touched_files: None, head_commit: None },
        Command::DiscussPromote { slug: "two".to_string(), name: Some("add-two".to_string()), last: false, fields: Default::default() },
        Command::Discard { change: "add-two".to_string(), force: false },
    ] {
        names.extend(kinds(&ok(&store, cmd).1));
    }
    assert!(names.contains(&"discussion-unlinked"), "{names:?}");
    for name in &names {
        assert!(EVENT_NAMES.contains(name), "{name} is not in EVENT_NAMES");
    }
}

// --- TaskMove 經 gateway（spec「任務搬移端點與重編號效果」；design 決策 4）---

#[test]
fn task_move_rewrites_tasks_and_reports_task_moved_event() {
    let store = TestStore::with_meta("demo", META);
    store.put_artifact(
        "demo",
        "tasks.md",
        "## 1. 前段\n\n- [ ] 1.1 甲\n- [ ] 1.2 乙\n\n## 2. 後段\n\n- [ ] 2.1 丙\n",
    );
    let (outcome, events) = ok(
        &store,
        Command::TaskMove { change: "demo".to_string(), from: 1, to: 3, before: None },
    );
    match outcome {
        CommandOutcome::TaskMove(o) => {
            assert_eq!(o.change, "demo");
            assert_eq!(o.description, "2.2 甲", "outcome carries the post-move description");
        }
        other => panic!("expected a task-move outcome, got {other:?}"),
    }
    assert_eq!(kinds(&events), ["task-moved"]);
    match &events[0] {
        DomainEvent::TaskMoved { change, .. } => assert_eq!(change, "demo"),
        other => panic!("expected task-moved, got {other:?}"),
    }
    let text = store
        .artifacts
        .borrow()
        .get(&("demo".to_string(), "tasks.md".to_string()))
        .unwrap()
        .clone();
    assert!(text.contains("- [ ] 2.2 甲"), "moved line renumbered into group 2: {text}");
}

#[test]
fn task_move_out_of_range_refuses_without_writes_or_events() {
    const TASKS: &str = "- [ ] 1.1 a\n- [ ] 1.2 b\n- [ ] 1.3 c\n";
    let store = TestStore::with_meta("demo", META);
    store.put_artifact("demo", "tasks.md", TASKS);
    let err = execute(
        &store,
        &ExecutionContext::default(),
        Command::TaskMove { change: "demo".to_string(), from: 5, to: 1, before: None },
    )
    .expect_err("out-of-range move must refuse");
    assert!(err.message.contains("out of range"), "must name the refusal: {}", err.message);
    assert_eq!(
        store.artifacts.borrow().get(&("demo".to_string(), "tasks.md".to_string())).unwrap(),
        TASKS,
        "tasks.md byte-identical"
    );
    assert_eq!(*store.artifact_writes.borrow(), 0, "refusal must not write");
}

#[test]
fn task_move_missing_tasks_md_is_not_found() {
    let store = TestStore::with_meta("demo", META);
    let err = execute(
        &store,
        &ExecutionContext::default(),
        Command::TaskMove { change: "demo".to_string(), from: 1, to: 2, before: None },
    )
    .expect_err("move without tasks.md must refuse");
    assert_eq!(err.code, ErrorCode::NotFound);
    assert_eq!(err.message, "tasks.md not found for change 'demo'");
}

#[test]
fn event_kind_table_matches_the_spec_coverage_table() {
    // spec Example 變更型動詞與事件種類對應——18 列逐一斷言（含 execute 中
    // 無成功路徑的 change-claimed：對應表本身是契約）。
    let at = chrono::Utc::now();
    let s = |v: &str| v.to_string();
    let table: Vec<(DomainEvent, &str)> = vec![
        (DomainEvent::ChangeCreated { change: s("c"), occurred_at: at }, "change-created"),
        (
            DomainEvent::ArtifactCreated { change: s("c"), artifact: s("proposal"), occurred_at: at },
            "artifact-created",
        ),
        (
            DomainEvent::TaskCompleted {
                change: s("c"),
                task_id: s("tsk_1"),
                touched_files: Vec::new(),
                occurred_at: at,
            },
            "task-completed",
        ),
        (
            DomainEvent::TaskUncompleted { change: s("c"), task_id: s("tsk_1"), occurred_at: at },
            "task-uncompleted",
        ),
        (DomainEvent::TaskMoved { change: s("c"), occurred_at: at }, "task-moved"),
        (DomainEvent::ChangeClaimed { change: s("c"), occurred_at: at }, "change-claimed"),
        (DomainEvent::ChangeClaimReleased { change: s("c"), occurred_at: at }, "change-claim-released"),
        (
            DomainEvent::ChangeMarkedInProgress { change: s("c"), occurred_at: at },
            "change-marked-in-progress",
        ),
        (
            DomainEvent::ChangeInProgressRemoved { change: s("c"), occurred_at: at },
            "change-in-progress-removed",
        ),
        (
            DomainEvent::ChangeDependsChanged { change: s("c"), depends_on: vec![s("a")], occurred_at: at },
            "change-depends-changed",
        ),
        (
            DomainEvent::ChangeSchemaChanged { change: s("c"), schema: s("no-spec-change"), occurred_at: at },
            "change-schema-changed",
        ),
        (DomainEvent::ChangeRanked { change: s("c"), occurred_at: at }, "change-ranked"),
        (
            DomainEvent::ChangeFieldsChanged { change: s("c"), keys: vec![s("ticket")], occurred_at: at },
            "change-fields-changed",
        ),
        (
            DomainEvent::DiscussionFieldsChanged { slug: s("d"), keys: vec![s("owner")], occurred_at: at },
            "discussion-fields-changed",
        ),
        (
            DomainEvent::ChangeArchived { change: s("c"), dated_name: s("2026-07-12-c"), occurred_at: at },
            "change-archived",
        ),
        (DomainEvent::ChangeDiscarded { change: s("c"), occurred_at: at }, "change-discarded"),
        (DomainEvent::DiscussionCreated { slug: s("d"), occurred_at: at }, "discussion-created"),
        (
            DomainEvent::DiscussionContextSet { slug: s("d"), occurred_at: at },
            "discussion-context-set",
        ),
        (
            DomainEvent::DiscussionRoundAdded { slug: s("d"), round: 1, occurred_at: at },
            "discussion-round-added",
        ),
        (
            DomainEvent::DiscussionConcluded { slug: s("d"), occurred_at: at },
            "discussion-concluded",
        ),
        (
            DomainEvent::DiscussionPromoted { slug: s("d"), change: s("c"), occurred_at: at },
            "discussion-promoted",
        ),
        (
            DomainEvent::DiscussionLinked { slug: s("d"), change: s("c"), occurred_at: at },
            "discussion-linked",
        ),
        (
            DomainEvent::DiscussionSealed { slug: s("d"), change: s("c"), occurred_at: at },
            "discussion-sealed",
        ),
        (
            DomainEvent::DiscussionUnlinked { slug: s("d"), change: s("c"), occurred_at: at },
            "discussion-unlinked",
        ),
        (
            DomainEvent::ChangeProvenanceChanged { change: s("c"), occurred_at: at },
            "change-provenance-changed",
        ),
        (DomainEvent::DiscussionArchived { slug: s("d"), occurred_at: at }, "discussion-archived"),
        (DomainEvent::DiscussionRestored { slug: s("d"), occurred_at: at }, "discussion-restored"),
        (DomainEvent::DiscussionCutSet { slug: s("d"), cut: s("cut 1"), occurred_at: at }, "discussion-cut-set"),
        (DomainEvent::LanguageReplaced { occurred_at: at }, "language-replaced"),
        (DomainEvent::WorkflowConfigChanged { keys: vec![s("tdd")], occurred_at: at }, "workflow-config-changed"),
        (
            DomainEvent::DiscussionDiscarded { slug: s("d"), occurred_at: at },
            "discussion-discarded",
        ),
        (
            DomainEvent::ReviewRoundAdded { change: s("c"), round: 1, occurred_at: at },
            "review-round-added",
        ),
        (DomainEvent::ReviewStamped { change: s("c"), commit: None, occurred_at: at }, "review-stamped"),
        (DomainEvent::ReviewDiscarded { change: s("c"), occurred_at: at }, "review-discarded"),
        (
            DomainEvent::VerifyRoundAdded { change: s("c"), round: 1, occurred_at: at },
            "verify-round-added",
        ),
        (DomainEvent::VerifyStamped { change: s("c"), commit: None, occurred_at: at }, "verify-stamped"),
        (DomainEvent::VerifyDiscarded { change: s("c"), occurred_at: at }, "verify-discarded"),
        (
            DomainEvent::ChangeLanded { change: s("c"), commit: s("0123456"), branch: None, occurred_at: at },
            "change-landed",
        ),
        (
            DomainEvent::StampsCarried { change: s("c"), commit: s("0123456"), stations: vec![crate::station::StationId::Review], occurred_at: at },
            "stamps-carried",
        ),
    ];
    assert_eq!(table.len(), 39, "the coverage table has all 39 event kinds");
    for (event, kind) in &table {
        assert_eq!(event.kind(), *kind, "for {event:?}");
    }
}

// === ExecutionContext 由 Host 解析且不可覆寫（spec: command 無從攜帶 identity／本地 actor 語意不變） ===

#[test]
fn command_inputs_carry_no_actor_or_policy_fields() {
    // Command 封閉 enum 的完整欄位解構：任何 variant 若新增 actor 或
    // policy 欄位，這裡缺欄位的解構就編譯失敗——蓋章身分與政策只能
    // 來自 ExecutionContext，呼叫端與模型無從經 command 參數覆寫。
    let probe = list_cmd();
    match probe {
        Command::List { sort: _, specs: _, changes: _, worktrees: _, detail: _, archived: _ } => {}
        Command::Show { item: _, item_type: _ } => {}
        Command::Status { change: _, schema: _ } => {}
        Command::Instructions { artifact: _, change: _, schema: _ } => {}
        Command::Validate { item: _, all: _, changes: _, specs: _, strict: _ } => {}
        Command::Analyze { change: _ } => {}
        Command::Trace { capability: _ } => {}
        Command::Plan { ranks: _ } => {}
        Command::PlanStrict => {}
        Command::ArtifactCat { artifact: _, change: _ } => {}
        Command::EvidenceShow { change: _ } => {}
        Command::LanguageShow => {}
        Command::LanguageReplace { content: _ } => {}
        Command::DiscussList { archived: _ } => {}
        Command::DiscussShow { slug: _ } => {}
        Command::DiscussSearch { terms: _ } => {}
        Command::NewChange {
            name: _,
            description: _,
            schema: _,
            agent: _,
            from_discussion: _,
            last: _,
            fields: _,
        } => {}
        Command::NewArtifact { kind: _, capability: _, change: _, content: _, force: _, new_capability: _ } => {}
        Command::TaskDone { task_id: _, change: _, touched_files: _, head_commit: _ } => {}
        Command::TaskUndone { task_id: _, change: _ } => {}
        Command::TaskMove { change: _, from: _, to: _, before: _ } => {}
        Command::Claim { name: _ } => {}
        Command::ClaimRelease { name: _ } => {}
        Command::InProgressAdd { name: _, branch: _ } => {}
        Command::InProgressRemove { name: _ } => {}
        Command::ChangeDepends { name: _, on: _, remove: _ } => {}
        Command::ChangeSchema { name: _, schema: _ } => {}
        Command::ChangeRank { name: _, anchor: _, position: _, force: _ } => {}
        Command::ChangeFieldsEdit { name: _, set: _, unset: _ } => {}
        Command::DiscussFieldsEdit { slug: _, set: _, unset: _ } => {}
        Command::ChangeLanded { name: _, commit: _, branch: _ } => {}
        Command::Archive { change: _, skip_specs: _, no_validate: _, mark_tasks_complete: _, carry_review: _, carry_verify: _ } => {}
        Command::Discard { change: _, force: _ } => {}
        Command::DiscussNew { topic: _, slug: _, kind: _, fields: _ } => {}
        Command::DiscussContext { slug: _, content: _ } => {}
        Command::DiscussAddRound { slug: _, mode: _, content: _ } => {}
        Command::DiscussConclude { slug: _, content: _, hold: _ } => {}
        Command::DiscussPromote { slug: _, name: _, last: _, fields: _ } => {}
        Command::DiscussLink { slug: _, change: _ } => {}
        Command::DiscussSeal { slug: _, change: _, last: _ } => {}
        Command::DiscussArchive { slug: _ } => {}
        Command::DiscussRestore { slug: _ } => {}
        Command::DiscussSetCut { slug: _, cut: _, changes: _ } => {}
        Command::DiscussDiscard { slug: _, force: _ } => {}
        Command::ReviewAddRound { change: _, content: _ } => {}
        Command::ReviewShow { change: _ } => {}
        // `tool` 是工具名（CLI `--agent`，同 NewChange 的 agent），非身分；
        // 蓋章者身分仍只來自 ExecutionContext.actor。
        Command::ReviewStamp { change: _, accept: _, tool: _, head_commit: _, scope: _, missing: _ } => {}
        Command::ReviewDiscard { change: _ } => {}
        Command::VerifyAddRound { change: _, content: _ } => {}
        Command::VerifyShow { change: _ } => {}
        Command::VerifyStamp {
            change: _,
            accept: _,
            tool: _,
            head_commit: _,
            scope: _,
            missing: _,
        } => {}
        Command::VerifyDiscard { change: _ } => {}
        Command::StampCarry { change: _, head_commit: _, stations: _ } => {}
        Command::WorkflowConfigShow => {}
        Command::WorkflowConfigEdit { edit: _, dry_run: _ } => {}
        Command::WorkflowConfigReplace { content: _ } => {}
    }
}

fn actor_ctx(actor: Option<&str>) -> ExecutionContext {
    ExecutionContext {
        actor: actor.map(str::to_string),
        workspace: Some(ghost_ws()),
        ..Default::default()
    }
}

fn new_change_cmd(name: &str) -> Command {
    new_change_from(name, None)
}

#[test]
fn created_by_stamp_follows_context_actor_only() {
    // new change 的 created_by 章只隨 context actor 改變；無身分時
    // 沿用現行無章行為。
    let store = TestStore::default();
    execute(
        &store,
        &actor_ctx(Some("Ctx Actor <ctx@example.com>")),
        new_change_cmd("stamped"),
    )
    .expect("new change succeeds");
    assert!(
        store.meta("stamped").contains("created_by: Ctx Actor <ctx@example.com>\n"),
        "created_by follows the context actor, meta: {}",
        store.meta("stamped")
    );

    execute(&store, &actor_ctx(None), new_change_cmd("anon")).expect("new change succeeds");
    assert!(
        !store.meta("anon").contains("created_by:"),
        "anonymous context keeps the current no-stamp behavior, meta: {}",
        store.meta("anon")
    );
}

fn keyed_ctx(actor: &str, id: Option<&str>) -> ExecutionContext {
    ExecutionContext { actor_id: id.map(str::to_string), ..actor_ctx(Some(actor)) }
}

#[test]
fn new_change_and_discuss_promote_record_the_context_identifier() {
    // spec change-lifecycle「建立變更時記下建立者的識別」：經宿主套件建立、轉為變更都記下，
    // 沒有識別時不記。
    let store = TestStore::with_live_discussion("two", &two("concluded", None));
    execute(&store, &keyed_ctx("Ann", Some("u_1")), new_change_cmd("demo")).expect("new change succeeds");
    assert!(store.meta("demo").contains("created_by: Ann\ncreated_by_id: u_1\n"), "{}", store.meta("demo"));
    execute(&store, &keyed_ctx("Ann", None), new_change_cmd("local")).expect("new change succeeds");
    assert!(!store.meta("local").contains("created_by_id"), "{}", store.meta("local"));
    execute(
        &store,
        &keyed_ctx("Ann", Some("u_1")),
        Command::DiscussPromote {
            slug: "two".to_string(),
            name: Some("add-two".to_string()),
            last: false,
            fields: Default::default(),
        },
    )
    .expect("discuss promote succeeds");
    assert!(store.meta("add-two").contains("created_by_id: u_1\n"), "{}", store.meta("add-two"));
}

#[test]
fn discuss_new_records_the_context_identifier() {
    let store = TestStore::default();
    let new = |slug: &str| Command::DiscussNew {
        topic: "Identity probe".to_string(),
        slug: Some(slug.to_string()),
        kind: None,
        fields: Default::default(),
    };
    execute(&store, &keyed_ctx("Ann", Some("u_1")), new("keyed")).expect("discuss new succeeds");
    let text = store.read_live_discussion("keyed").expect("record stored");
    assert!(text.contains("created_by: Ann\ncreated_by_id: u_1\n"), "{text}");
    execute(&store, &keyed_ctx("Ann", None), new("plain")).expect("discuss new succeeds");
    assert!(!store.read_live_discussion("plain").expect("record stored").contains("created_by_id"));
}

#[test]
fn started_by_stamp_follows_context_actor_only() {
    let store = TestStore::with_meta("demo", META);
    execute(
        &store,
        &actor_ctx(Some("Ctx Actor <ctx@example.com>")),
        Command::InProgressAdd { name: "demo".to_string(), branch: None },
    )
    .expect("in-progress add succeeds");
    assert!(
        store.meta("demo").contains("started_by: Ctx Actor <ctx@example.com>\n"),
        "started_by follows the context actor, meta: {}",
        store.meta("demo")
    );
}

#[test]
fn discussion_created_by_follows_context_actor_only() {
    let store = TestStore::default();
    let (outcome, _) = execute(
        &store,
        &actor_ctx(Some("Ctx Actor <ctx@example.com>")),
        Command::DiscussNew { topic: "Identity probe".to_string(), slug: None, kind: None, fields: Default::default() },
    )
    .expect("discuss new succeeds");
    match outcome {
        CommandOutcome::DiscussNew(info) => assert_eq!(
            info.created_by.as_deref(),
            Some("Ctx Actor <ctx@example.com>"),
            "the discussion creator stamp follows the context actor"
        ),
        other => panic!("expected a discuss-new outcome, got {other:?}"),
    }
}

// === 沿用章的引擎命令（spec command-runtime「沿用章的引擎命令」；remote-stale-stamp-guard D5、D7） ===

mod stamp_carry {
    use super::*;
    use crate::station::{content_fingerprint, CarryFile, CarryState, CarryStatus, StationId, REVIEW_DOC, VERIFY_DOC};

    const HEAD: &str = "0123456789abcdef0123456789abcdef01234567";
    const APP: &str = "app.txt";
    const KEPT: &str = "src/kept.rs";

    fn old() -> String {
        content_fingerprint("stamped")
    }

    fn new() -> String {
        content_fingerprint("merged")
    }

    /// 兩站都有章，涵蓋 `app.txt` 與 `src/kept.rs`，指紋都是 [`old`]。
    fn stamped() -> TestStore {
        let hash = old();
        let block = |p: &str| {
            format!(
                "{p}_at: 2026-12-20T10:00:00+08:00\n{p}_by: R <r@example.com>\n{p}_tasks_total: 1\n{p}_rounds: 2\n\
                 {p}_scope:\n  - path: {APP}\n    hash: {hash}\n  - path: {KEPT}\n    hash: {hash}\n"
            )
        };
        let store = TestStore::with_meta("demo", &format!("{META}{}{}", block("reviewed"), block("verified")));
        store.put_artifact("demo", "tasks.md", "- [x] 1 a\n");
        store
    }

    /// [`stamped`] 而驗證站沒有章。
    fn review_stamped() -> TestStore {
        let store = stamped();
        let review_only = store.meta("demo").split("verified_at").next().unwrap().to_string();
        store.metas.borrow_mut().insert("demo".to_string(), review_only);
        store
    }

    fn add_round(store: &TestStore, doc: &str, scope: &str) {
        let st = if doc == REVIEW_DOC { &REVIEW } else { &VERIFY };
        crate::station::add_round(st, store, "demo", &format!("**Scope**: {scope}\n")).expect("a recheck round");
    }

    fn file(path: &str, status: CarryStatus, hash: Option<String>, recorded: Option<String>) -> CarryFile {
        CarryFile { path: path.to_string(), status, hash, recorded }
    }

    /// 一站的判定：`app.txt` 是 `app`，`src/kept.rs` 沒有變。
    fn station(id: StationId, app: CarryFile) -> StampVerdicts {
        let kept = file(KEPT, CarryStatus::Unchanged, Some(old()), Some(old()));
        StampVerdicts { station: id, ticket_rounds: None, files: vec![app, kept] }
    }

    fn same_edit() -> CarryFile {
        file(APP, CarryStatus::SameEdit, Some(new()), Some(old()))
    }

    fn both(app: CarryFile) -> Vec<StampVerdicts> {
        vec![station(StationId::Review, app.clone()), station(StationId::Verify, app)]
    }

    fn cmd(stations: Vec<StampVerdicts>) -> Command {
        Command::StampCarry { change: "demo".to_string(), head_commit: HEAD.to_string(), stations }
    }

    fn state_of(outcome: CommandOutcome) -> CarryState {
        StampCarryOutcome::try_from(outcome).expect("a stamp-carry outcome").state
    }

    /// 儲存裡會被沿用改到的全部文件，與寫入的次數。
    fn snapshot(store: &TestStore) -> (String, Option<String>, Option<String>, u32, u32) {
        (
            store.meta("demo"),
            store.read_artifact("demo", REVIEW_DOC),
            store.read_artifact("demo", VERIFY_DOC),
            *store.meta_writes.borrow(),
            *store.artifact_writes.borrow(),
        )
    }

    /// 拒絕的訊息：代碼是 `code`，什麼都沒寫。拒絕沒有事件：`execute` 的錯誤不帶事件。
    fn refused(store: &TestStore, cmd: Command, code: ErrorCode, what: &str) -> String {
        let before = snapshot(store);
        let err = execute(store, &ExecutionContext::default(), cmd).expect_err(what);
        assert_eq!(err.code, code, "{what}: {}", err.message);
        assert_eq!(snapshot(store), before, "{what}: nothing was written");
        err.message
    }

    #[test]
    fn a_carry_updates_both_stamps_and_reports_one_event() {
        // Scenario「沿用回報一筆事件」。
        let store = stamped();
        let (outcome, events) = ok(&store, cmd(both(same_edit())));
        assert_eq!(state_of(outcome), CarryState::Carried);
        match &events[..] {
            [DomainEvent::StampsCarried { change, commit, stations, .. }] => {
                assert_eq!((change.as_str(), commit.as_str()), ("demo", HEAD));
                assert_eq!(stations, &[StationId::Review, StationId::Verify]);
            }
            other => panic!("expected one stamps-carried event, got {other:?}"),
        }
        let meta = crate::model::ChangeMeta::from_text(Some(&store.meta("demo"))).expect("meta parses");
        for st in [&REVIEW, &VERIFY] {
            let stamp = meta.stamp(st);
            let scope: Vec<_> = stamp.scope.iter().map(|e| (e.path.as_str(), e.hash.clone())).collect();
            assert_eq!(scope, [(APP, new()), (KEPT, old())], "{}", st.noun);
            assert_eq!(stamp.commit, Some(HEAD), "{}", st.noun);
            assert!(stamp.carried_at.is_some(), "{}", st.noun);
            // 當初那次檢查的事實不變。
            assert_eq!((stamp.by, stamp.tasks_total, stamp.rounds), (Some("R <r@example.com>"), Some(1), Some(2)));
        }
    }

    #[test]
    fn a_recheck_ticket_is_consumed_and_only_the_stamped_station_is_named() {
        let store = review_stamped();
        add_round(&store, REVIEW_DOC, &format!("{APP}, src/fix.rs"));
        let mut review = station(StationId::Review, file(APP, CarryStatus::Rechecked, Some(new()), Some(old())));
        review.ticket_rounds = Some(1);
        // 檔案的順序不影響寫下的章：一律照路徑排。
        review.files.insert(0, file("src/fix.rs", CarryStatus::Rechecked, Some(new()), None));
        let (outcome, events) = ok(&store, cmd(vec![review]));
        assert_eq!(state_of(outcome), CarryState::Carried);
        assert!(!store.artifact_exists("demo", REVIEW_DOC), "the ticket is consumed");
        assert!(matches!(&events[..], [DomainEvent::StampsCarried { stations, .. }] if *stations == [StationId::Review]));
        let meta = crate::model::ChangeMeta::from_text(Some(&store.meta("demo"))).expect("meta parses");
        let paths: Vec<_> = meta.reviewed_scope.iter().map(|e| e.path.as_str()).collect();
        assert_eq!(paths, [APP, "src/fix.rs", KEPT]);
        assert_eq!(meta.reviewed_rounds, Some(3));
    }

    #[test]
    fn nothing_to_carry_and_a_file_to_recheck_write_nothing_and_report_no_event() {
        let unchanged = file(APP, CarryStatus::Unchanged, Some(old()), Some(old()));
        let changed = file(APP, CarryStatus::Changed, Some(new()), Some(old()));
        // 合併後才多出來的檔：章與工單都沒有涵蓋它。
        let mut outside = both(changed.clone());
        outside[1].files.push(file("src/y.rs", CarryStatus::Changed, Some(new()), None));
        for (stations, state) in [
            (both(unchanged), CarryState::Unchanged),
            (both(changed), CarryState::NeedsRecheck),
            (outside, CarryState::NeedsRecheck),
        ] {
            let store = stamped();
            let before = snapshot(&store);
            let (outcome, events) = ok(&store, cmd(stations));
            assert_eq!(state_of(outcome), state);
            assert!(events.is_empty(), "{state:?}: {events:?}");
            assert_eq!(snapshot(&store), before, "{state:?}");
        }
    }

    #[test]
    fn what_the_local_command_refuses_is_refused_with_the_same_message() {
        type Break = fn(&TestStore);
        let breaks: [(&str, Break); 5] = [
            ("no stamp", |store| {
                store.metas.borrow_mut().insert("demo".to_string(), META.to_string());
            }),
            ("an open code task", |store| store.put_artifact("demo", "tasks.md", "- [ ] 1 a\n")),
            ("another task count", |store| store.put_artifact("demo", "tasks.md", "- [x] 1 a\n- [x] 2 b\n")),
            ("a must-fix finding", |store| {
                add_round(store, VERIFY_DOC, &format!("{APP}\n\n- [WARNING] {APP} — fragile"));
            }),
            ("a ticket that does not parse", |store| store.put_artifact("demo", REVIEW_DOC, "# Review — demo\n")),
        ];
        for (what, break_it) in breaks {
            let store = stamped();
            break_it(&store);
            let local = crate::station::carry_gate(&store, "demo").err().expect(what).to_string();
            assert_eq!(refused(&store, cmd(both(same_edit())), ErrorCode::Refused, what), local, "{what}");
        }
        let ghost = Command::StampCarry { change: "ghost".into(), head_commit: HEAD.into(), stations: both(same_edit()) };
        assert!(refused(&stamped(), ghost, ErrorCode::NotFound, "no such change").contains("ghost"));
    }

    #[test]
    fn verdicts_of_other_stamps_or_another_ticket_are_refused_with_zero_writes() {
        // Scenario「判定對不上目前的章」與 D5 的 409 各列。每一則都請呼叫端重跑。
        let stale = file(APP, CarryStatus::SameEdit, Some(new()), Some(content_fingerprint("an older stamp")));
        let unseen = file(APP, CarryStatus::SameEdit, Some(new()), Some(old()));
        let mut missing_file = both(same_edit());
        missing_file[0].files.pop();
        let mut extra_file = both(same_edit());
        extra_file[1].files.push(file("src/y.rs", CarryStatus::SameEdit, Some(new()), Some(old())));
        // 章裡沒有 src/y.rs，判定卻看到它的指紋：判定之後章被重蓋過。
        let mut dropped_file = both(file(APP, CarryStatus::Changed, Some(new()), Some(old())));
        dropped_file[0].files.push(file("src/y.rs", CarryStatus::Changed, Some(new()), Some(old())));
        let mut seen_ticket = both(same_edit());
        seen_ticket[0].ticket_rounds = Some(1);
        let cases = [
            ("a station is missing", vec![station(StationId::Review, same_edit())], "verify"),
            ("no station at all", vec![], "review"),
            ("another fingerprint", both(stale), APP),
            ("a covered file has no verdict", missing_file, KEPT),
            ("a file nothing covers", extra_file, "src/y.rs"),
            ("a file the stamp dropped", dropped_file, "src/y.rs"),
            ("a ticket that is gone", seen_ticket, "ticket"),
        ];
        for (what, stations, named) in cases {
            let message = refused(&stamped(), cmd(stations), ErrorCode::Refused, what);
            assert!(message.contains(named), "{what}: {message}");
            assert!(message.contains("nothing was carried over"), "{what}: {message}");
            assert!(message.contains("speclink review carry"), "{what}: {message}");
        }
        // 只有一站有章時，多送一站。
        let store = review_stamped();
        refused(&store, cmd(both(same_edit())), ErrorCode::Refused, "one station too many");
        // 判定之後別人開了工單，或同一張工單多了一輪：範圍一樣也不能消耗它。
        let store = stamped();
        add_round(&store, VERIFY_DOC, APP);
        refused(&store, cmd(both(unseen)), ErrorCode::Refused, "a ticket nobody read");
        add_round(&store, VERIFY_DOC, APP);
        let mut one_round = both(same_edit());
        one_round[1].ticket_rounds = Some(1);
        let message = refused(&store, cmd(one_round), ErrorCode::Refused, "another round");
        assert!(message.contains("2 round(s)"), "{message}");
    }

    #[test]
    fn verdicts_that_contradict_themselves_are_invalid_argv_with_zero_writes() {
        // D5 的 400 各列。
        let hash = |text: &str| Some(text.to_string());
        let mut twice = both(same_edit());
        twice[0].files.push(same_edit());
        let station_twice = [both(same_edit()), both(same_edit())].concat();
        let cases = [
            ("unchanged with another fingerprint", both(file(APP, CarryStatus::Unchanged, Some(new()), Some(old())))),
            ("unchanged and gone", both(file(APP, CarryStatus::Unchanged, None, Some(old())))),
            ("the same edit and gone", both(file(APP, CarryStatus::SameEdit, None, Some(old())))),
            ("rechecked with no ticket", both(file(APP, CarryStatus::Rechecked, Some(new()), Some(old())))),
            ("one path twice", twice),
            ("one station twice", station_twice),
            ("a short fingerprint", both(file(APP, CarryStatus::SameEdit, hash("abc123"), Some(old())))),
            ("an upper-case fingerprint", both(file(APP, CarryStatus::SameEdit, Some(new().to_uppercase()), Some(old())))),
            ("a fingerprint with a newline", both(file(APP, CarryStatus::Changed, Some(format!("{}\n", new())), Some(old())))),
        ];
        for (what, stations) in cases {
            refused(&stamped(), cmd(stations), ErrorCode::InvalidArgv, what);
        }
        // 不在工單裡的檔說自己複查過：工單在，但沒有看過它。
        let store = stamped();
        add_round(&store, REVIEW_DOC, KEPT);
        let mut claimed = both(same_edit());
        claimed[0] = station(StationId::Review, file(APP, CarryStatus::Rechecked, Some(new()), Some(old())));
        claimed[0].ticket_rounds = Some(1);
        let message = refused(&store, cmd(claimed), ErrorCode::InvalidArgv, "a recheck nobody did");
        assert!(message.contains(APP), "{message}");

        for commit in ["", "abc12", "not-a-commit", "0123456789\nowner: me"] {
            let bad = Command::StampCarry { change: "demo".into(), head_commit: commit.into(), stations: both(same_edit()) };
            refused(&stamped(), bad, ErrorCode::InvalidArgv, commit);
        }
    }

    #[test]
    fn a_metadata_that_does_not_parse_is_invalid_config() {
        let store = stamped();
        store.metas.borrow_mut().insert("demo".to_string(), "schema: [\n".to_string());
        refused(&store, cmd(both(same_edit())), ErrorCode::InvalidConfig, "a corrupt metadata");
    }
}
