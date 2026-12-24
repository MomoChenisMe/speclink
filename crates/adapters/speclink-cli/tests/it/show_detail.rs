//! `show --json --detail` (verb-contract「單筆變更的詳細輸出」): a stamped
//! station also carries the scope its stamp recorded. Each set of documents
//! runs in a local project and against a real server (`pair`), and the two
//! runs must print the same bytes; the fake server answers only the case of a
//! server that reports no station.

use crate::fake_server::Fake;
use crate::remote_read_verbs::{json_of, pair, stderr_of, stdout_of, Pair, TempProject, BINDING};

const HASH_A: &str = "0f1e2d3c4b5a69788796a5b4c3d2e1f00f1e2d3c4b5a69788796a5b4c3d2e1f0";
const HASH_B: &str = "a1b2c3d4e5f60718293a4b5c6d7e8f90a1b2c3d4e5f60718293a4b5c6d7e8f90";

/// demo: the review is stamped over `src/b.rs` then `src/a.rs` (the record is
/// not in path order, so an output in path order would show); the verify has
/// an open ticket. checked: only the verify is stamped. auth is a spec.
fn stamped_docs() -> Vec<(&'static str, String)> {
    let demo = format!(
        "schema: spec-driven\ncreated: 2026-11-01\nreviewed_at: 2026-11-02T10:00:00+08:00\n\
reviewed_by: Rev <r@example.com>\nreviewed_tasks_total: 1\nreviewed_rounds: 2\n\
reviewed_scope:\n  - path: src/b.rs\n    hash: {HASH_B}\n  - path: src/a.rs\n    hash: {HASH_A}\n"
    );
    let checked = format!(
        "schema: spec-driven\ncreated: 2026-11-01\nverified_at: 2026-11-03T10:00:00+08:00\n\
verified_tasks_total: 1\nverified_rounds: 1\nverified_scope:\n  - path: src/a.rs\n    hash: {HASH_A}\n"
    );
    vec![
        ("changes/demo/.meta.yaml", demo),
        ("changes/demo/proposal.md", "## Why\n\nA reason.\n".to_string()),
        ("changes/demo/tasks.md", "- [x] 1.1 done\n".to_string()),
        ("changes/demo/verify.md", "# Verify — demo\n\n## Round 1\n\n**Scope**: src/a.rs\n".to_string()),
        ("changes/checked/.meta.yaml", checked),
        ("changes/checked/proposal.md", "## Why\n\nAnother reason.\n".to_string()),
        ("changes/checked/tasks.md", "- [x] 1.1 done\n".to_string()),
        ("specs/auth/spec.md", "# auth\n".to_string()),
    ]
}

fn stamped_pair(tag: &str) -> Pair {
    let docs = stamped_docs();
    let refs: Vec<(&str, &str)> = docs.iter().map(|(k, v)| (*k, v.as_str())).collect();
    pair(tag, &refs)
}

#[test]
fn show_detail_prints_the_scope_of_each_stamp_alike_in_both_modes() {
    let p = stamped_pair("show-detail");
    let before = p.fs.contents();

    let demo = json_of(&p.same_ok(&["show", "demo", "--json", "--detail"]));
    assert_eq!(demo["review"]["state"], "stamped");
    assert_eq!(
        demo["review"]["scope"],
        serde_json::json!([{ "path": "src/b.rs", "hash": HASH_B }, { "path": "src/a.rs", "hash": HASH_A }]),
        "the order of the record, not path order"
    );
    for entry in demo["review"]["scope"].as_array().expect("scope array") {
        let keys: Vec<&str> = entry.as_object().unwrap().keys().map(String::as_str).collect();
        assert_eq!(keys, ["hash", "path"], "{entry}");
        assert!(entry["path"].is_string() && entry["hash"].is_string(), "{entry}");
    }
    // archived-list-and-detail-reads: an open station carries its ticket's rounds with --detail.
    assert_eq!(demo["verify"], serde_json::json!({ "state": "inProgress", "rounds": 1 }));
    let plain = json_of(&p.same_ok(&["show", "demo", "--json"]));
    assert_eq!(plain["verify"], serde_json::json!({ "state": "inProgress" }), "no rounds without --detail");

    // verify-station「帶 --detail 時帶出蓋章時的指紋」.
    let checked = json_of(&p.same_ok(&["show", "checked", "--json", "--detail"]));
    assert_eq!(checked["verify"]["state"], "stamped");
    assert_eq!(checked["verify"]["scope"], serde_json::json!([{ "path": "src/a.rs", "hash": HASH_A }]));
    assert!(checked.get("review").is_none(), "{checked}");

    assert_eq!(p.fs.contents(), before, "the flag writes no file");
}

#[test]
fn show_json_carries_the_stage_and_the_why_line_alike_in_both_modes() {
    // verb-contract「清單的詳細輸出與 show 帶說明、階段與時間」：兩種模式從同一份全文算出。
    let p = stamped_pair("show-fields");
    let demo = json_of(&p.same_ok(&["show", "demo", "--json"]));
    assert_eq!(demo["stage"], "ready");
    assert_eq!(demo["whyExcerpt"], "A reason.");
    assert!(demo.get("readyAt").is_none(), "no ready time is recorded: {demo}");
    let detailed = json_of(&p.same_ok(&["show", "demo", "--json", "--detail"]));
    assert_eq!((&detailed["stage"], &detailed["whyExcerpt"]), (&demo["stage"], &demo["whyExcerpt"]));
}

#[test]
fn show_json_gives_the_task_counts_of_list_json_alike_in_both_modes() {
    // verb-contract「show 帶任務數」Scenario「進行中的變更帶出任務數」：5 個任務、3 個已勾，
    // 與 `list --json` 裡這一項的值相同。
    let p = pair(
        "show-task-counts",
        &[
            ("changes/demo/.meta.yaml", "schema: spec-driven\ncreated: 2026-11-01\n"),
            ("changes/demo/tasks.md", "- [x] 1.1 a\n- [x] 1.2 b\n- [ ] 1.3 c\n- [x] 1.4 d\n- [ ] 1.5 e\n"),
        ],
    );
    let shown = json_of(&p.same_ok(&["show", "demo", "--json"]));
    assert_eq!((&shown["completedTasks"], &shown["totalTasks"]), (&serde_json::json!(3), &serde_json::json!(5)));
    for project in [&p.fs, &p.remote] {
        let listed = project.run(&["list", "--json"]);
        assert!(listed.status.success(), "stderr: {}", stderr_of(&listed));
        let listed = json_of(&listed);
        let demo = &listed["changes"][0];
        assert_eq!(demo["name"], "demo", "{listed}");
        assert_eq!((&demo["completedTasks"], &demo["totalTasks"]), (&shown["completedTasks"], &shown["totalTasks"]));
    }
}

#[test]
fn remote_show_detail_sends_the_requests_show_sends() {
    let p = stamped_pair("show-detail-requests");
    assert!(p.remote.run(&["show", "demo", "--json"]).status.success());
    let plain = p.door.verb_calls();
    assert!(p.remote.run(&["show", "demo", "--json", "--detail"]).status.success());
    assert_eq!(p.door.verb_calls()[plain.len()..], plain[..], "the flag adds no request");
}

#[test]
fn show_and_list_without_the_flag_print_no_scope() {
    let p = stamped_pair("show-detail-plain");
    let shown = json_of(&p.same_ok(&["show", "demo", "--json"]));
    assert_eq!(shown["review"]["state"], "stamped");
    assert!(shown["review"].get("scope").is_none(), "{shown}");
    assert!(shown["verify"].get("scope").is_none(), "{shown}");

    let listed = p.fs.run(&["list", "--json", "--detail"]);
    assert!(listed.status.success(), "stderr: {}", stderr_of(&listed));
    for item in json_of(&listed)["changes"].as_array().expect("changes") {
        for station in ["review", "verify"] {
            assert!(item.get(station).is_none_or(|s| s.get("scope").is_none()), "{item}");
        }
    }
}

#[test]
fn the_recorded_facts_of_a_stamp_print_alike_in_both_modes() {
    // verb-contract Scenario「連到遠端的 CLI 輸出相同」：殘留數、帶時間的蓋章時間與已不在的檔。
    let mut docs = stamped_docs();
    docs[0].1.push_str("reviewed_outstanding: 2\nreviewed_missing:\n  - src/old.rs\n");
    let refs: Vec<(&str, &str)> = docs.iter().map(|(k, v)| (*k, v.as_str())).collect();
    let p = pair("show-detail-facts", &refs);
    let detailed = json_of(&p.same_ok(&["show", "demo", "--json", "--detail"]));
    let review = &detailed["review"];
    assert_eq!(review["outstanding"], serde_json::json!(2), "{review}");
    assert_eq!(review["stampedAtTime"], "2026-11-02T10:00:00+08:00", "{review}");
    assert_eq!(review["missing"], serde_json::json!(["src/old.rs"]), "{review}");
    let plain = json_of(&p.same_ok(&["show", "demo", "--json"]));
    assert_eq!((&plain["review"]["outstanding"], &plain["review"]["stampedAtTime"]), (&review["outstanding"], &review["stampedAtTime"]));
    assert!(plain["review"].get("missing").is_none(), "{plain}");
    // The listed review is the same object in both modes, without `missing`.
    let listed = |out: &std::process::Output| {
        let list = json_of(out);
        list["changes"].as_array().unwrap().iter().find(|c| c["name"] == "demo").expect("demo is listed")["review"].clone()
    };
    let local = listed(&p.fs.run(&["list", "--json", "--detail"]));
    assert_eq!(local, listed(&p.remote.run(&["list", "--json", "--detail"])));
    assert_eq!(local, plain["review"]);
}

#[test]
fn a_carried_stamp_prints_its_time_alike_in_both_modes() {
    // verb-contract「已蓋章關卡的沿用時間」：show 帶不帶 --detail、list --detail 都有。
    let mut docs = stamped_docs();
    docs[0].1.push_str("reviewed_carried_at: 2026-12-24T10:00:00+08:00\n");
    let refs: Vec<(&str, &str)> = docs.iter().map(|(k, v)| (*k, v.as_str())).collect();
    let p = pair("show-carried", &refs);
    let commands = [&["show", "demo", "--json"][..], &["show", "demo", "--json", "--detail"], &["list", "--json", "--detail"]];
    for args in commands {
        for project in [&p.fs, &p.remote] {
            let out = project.run(args);
            assert!(out.status.success(), "{args:?}: {}", stderr_of(&out));
            let value = json_of(&out);
            let demo = match value.get("changes") {
                Some(changes) => changes.as_array().unwrap().iter().find(|c| c["name"] == "demo").expect("listed"),
                None => &value,
            };
            assert_eq!(demo["review"]["carriedAt"], "2026-12-24T10:00:00+08:00", "{args:?}: {demo}");
            assert_eq!(demo["review"]["stampedAt"], "2026-11-02", "{args:?}: {demo}");
            assert!(demo["verify"].get("carriedAt").is_none(), "{args:?}: {demo}");
        }
    }
}

#[test]
fn show_detail_without_json_is_a_usage_error_in_both_modes() {
    let p = stamped_pair("show-detail-usage");
    let out = p.same(&["show", "demo", "--detail"]);
    assert!(!out.status.success());
    assert!(stderr_of(&out).contains("--json"), "{}", stderr_of(&out));
    assert!(out.stdout.is_empty(), "{}", stdout_of(&out));
}

#[test]
fn show_detail_of_a_spec_prints_what_show_prints() {
    let p = stamped_pair("show-detail-spec");
    let detailed = p.same_ok(&["show", "auth", "--item-type", "spec", "--json", "--detail"]);
    let plain = p.same_ok(&["show", "auth", "--item-type", "spec", "--json"]);
    assert_eq!(stdout_of(&detailed), stdout_of(&plain));
}

// --- a server that reports no station, and no server ---

#[test]
fn remote_show_detail_against_a_server_without_stations_succeeds_with_no_station() {
    let fake = Fake::new();
    let at = |suffix: &str| format!("/api/speclink/v1/projects/demo{suffix}");
    fake.route(&at("/binding"), 200, BINDING)
        .route(&at("/specs"), 200, r#"{"specs":[]}"#)
        .route(
            &at("/changes"),
            200,
            r#"{"changes":[{"name":"demo","status":"in-progress","completedTasks":1,"totalTasks":1}]}"#,
        )
        .route(
            &at("/changes/demo"),
            200,
            r#"{"changeName":"demo","schemaName":"spec-driven","isComplete":false,"applyRequires":["tasks"],"artifacts":[],"created":"2026-11-01"}"#,
        );
    let p = TempProject::remote("show-detail-old-server", &fake.project_url());
    let out = p.run(&["show", "demo", "--json", "--detail"]);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    let shown = json_of(&out);
    assert!(shown.get("review").is_none() && shown.get("verify").is_none(), "{shown}");
    // change-and-discussion-list-fields: a server that reports no record gives no key for it.
    for key in ["createdBy", "createdById", "startedAt", "readyAt"] {
        assert!(shown.get(key).is_none(), "{key}: {shown}");
    }
}

#[test]
fn remote_show_detail_against_a_server_without_the_recorded_facts_leaves_their_keys_out() {
    // verb-contract Scenario「舊版 Server 不回報時鍵不出現」。
    let fake = Fake::new();
    let at = |suffix: &str| format!("/api/speclink/v1/projects/demo{suffix}");
    fake.route(&at("/binding"), 200, BINDING)
        .route(&at("/specs"), 200, r#"{"specs":[]}"#)
        .route(
            &at("/changes"),
            200,
            r#"{"changes":[{"name":"demo","status":"in-progress","completedTasks":1,"totalTasks":1}]}"#,
        )
        .route(
            &at("/changes/demo"),
            200,
            r#"{"changeName":"demo","schemaName":"spec-driven","isComplete":false,"applyRequires":["tasks"],"artifacts":[],"created":"2026-11-01",
                "review":{"state":"stamped","stampedAt":"2026-11-02","rounds":1,"tasksTotal":1,"scope":[{"path":"src/a.rs","hash":"aa"}]}}"#,
        );
    let p = TempProject::remote("show-detail-old-server-facts", &fake.project_url());
    let out = p.run(&["show", "demo", "--json", "--detail"]);
    assert!(out.status.success(), "stderr: {}", stderr_of(&out));
    let review = json_of(&out)["review"].clone();
    assert_eq!(review["state"], "stamped", "{review}");
    assert_eq!(review["scope"], serde_json::json!([{ "path": "src/a.rs", "hash": "aa" }]), "{review}");
    for key in ["outstanding", "stampedAtTime", "missing", "carriedAt"] {
        assert!(review.get(key).is_none(), "{key}: {review}");
    }
}

#[test]
fn a_ticket_that_does_not_read_as_text_still_counts_as_open() {
    // The ticket is there, so the station is in progress, as `archive` judges
    // it; its rounds cannot be counted, so there is no `rounds`.
    let docs = stamped_docs();
    let refs: Vec<(&str, &str)> = docs.iter().map(|(k, v)| (*k, v.as_str())).collect();
    let p = TempProject::local("show-unreadable-ticket", &refs);
    std::fs::write(p.spec_file("changes/demo/verify.md"), [0xff, 0xfe, 0x00]).expect("write the ticket");
    let open = serde_json::json!({ "state": "inProgress" });
    for args in [&["show", "demo", "--json"][..], &["show", "demo", "--json", "--detail"]] {
        assert_eq!(json_of(&p.run(args))["verify"], open, "{args:?}");
    }
    let listed = json_of(&p.run(&["list", "--json", "--detail"]));
    let demo = listed["changes"].as_array().unwrap().iter().find(|c| c["name"] == "demo").expect("demo is listed");
    assert_eq!(demo["verify"], open);
}

#[test]
fn remote_show_detail_offline_fails_as_show_does() {
    let port = {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("probe port");
        listener.local_addr().expect("addr").port()
    }; // the listener is dropped: the port now refuses connections
    let url = format!("http://127.0.0.1:{port}/api/speclink/v1/projects/demo");
    let p = TempProject::remote("show-detail-offline", &url);
    let detailed = p.run(&["show", "demo", "--json", "--detail"]);
    let plain = p.run(&["show", "demo", "--json"]);
    assert!(!detailed.status.success());
    assert_eq!(detailed.status.code(), plain.status.code());
    assert_eq!(stderr_of(&detailed), stderr_of(&plain));
    assert!(detailed.stdout.is_empty(), "{}", stdout_of(&detailed));
}

/// verb-contract「show 與清單的詳細輸出帶待決問題數」Scenario「輸出不隨語言改變」.
#[test]
fn show_json_gives_the_same_open_questions_under_every_locale() {
    let design = "## Context\n\n背景。\n\n## Open Questions\n\n- 匯出要不要分頁？\n- 權限跟誰走？\n";
    let outputs: Vec<String> = [Some("tw"), Some("ja"), Some("en"), None]
        .into_iter()
        .map(|locale| {
            let config = locale.map(|locale| format!("schema: spec-driven\nlocale: {locale}\n"));
            let mut docs = vec![
                ("changes/add-demo/.meta.yaml", "schema: spec-driven\ncreated: 2026-11-01\n"),
                ("changes/add-demo/proposal.md", "## Why\n\nA reason.\n"),
                ("changes/add-demo/design.md", design),
            ];
            if let Some(config) = &config {
                docs.push(("config.yaml", config));
            }
            let p = TempProject::local(&format!("show-open-questions-{}", locale.unwrap_or("unset")), &docs);
            let out = p.run(&["show", "add-demo", "--json"]);
            assert!(out.status.success(), "locale {locale:?}: {}", stderr_of(&out));
            stdout_of(&out)
        })
        .collect();
    assert!(outputs[0].contains("\"openQuestions\": 2"), "{}", outputs[0]);
    for output in &outputs[1..] {
        assert_eq!(output, &outputs[0], "the output does not follow the locale");
    }
}
