//! remote workspace 的 handshake 與資料面三類矩陣（規格「handshake 成功後才
//! 建立 remote session」「capability 驅動停用且不偽造缺口」；design「決策 1：
//! RemoteDataSource 的三類覆蓋矩陣」「決策 2：capability 描述隨 session 建立
//! 產生」「決策 6：極簡開啟入口與 handshake fail-closed」）。
//!
//! in-process speclink-server：open_workspace 以 project[/repo] 識別
//! handshake——成功回 project/repo 顯示名與 capability 描述、403/404/多義
//! 原樣回錯不建 runtime；直達類逐方法回 server 真值；組合類 set_tasks 中途
//! 失敗中止並回報筆數；不支援類回拒絕錯誤。

use crate::common;

use chrono::{Duration, Utc};
use crate::common::Harness;
use speclink_remote::credentials::{CredentialKind, CredentialStore, MemoryCredentialStore};
use speclink_desktop_lib::remote::{self, RemoteWorkspace, TokenManager};
use speclink_remote::RemoteError;
use speclink_desktop_core::query::PLAN_FIELDS;
use speclink_protocol::query::ChangeSummary;
use speclink_server::identity::{IdentityStore, NewInvitation};
use speclink_store_port::StorePort;
use std::sync::Arc;

const FOUR_TASKS: &str = "- [ ] 1.1 First\n- [ ] 1.2 Second\n- [ ] 1.3 Third\n- [ ] 1.4 Fourth\n";

/// 一條 PAT 憑證入 in-memory store，回傳 (credentials, manager)。
fn runtime(h: &Harness) -> (MemoryCredentialStore, Arc<TokenManager>) {
    let store = MemoryCredentialStore::new();
    store
        .set(&h.origin, CredentialKind::Pat, &common::pat_of(h))
        .expect("set pat");
    let manager = Arc::new(TokenManager::new(&h.origin));
    (store, manager)
}

/// handshake 成功開出 workspace。
fn open(
    h: &Harness,
    credentials: &MemoryCredentialStore,
    manager: &Arc<TokenManager>,
) -> RemoteWorkspace {
    let (workspace, _info) =
        remote::open_workspace(&h.origin, "demo", manager, credentials).expect("open workspace");
    workspace
}

/// 種一個討論文件（concluded fixture 格式）進 demo/backend scope。
fn seed_discussion(store: &dyn StorePort, slug: &str, topic: &str) {
    let doc = format!(
        "---\ntopic: {topic}\nslug: {slug}\nstatus: concluded\ncreated: 2026-01-02\n---\n\n\
         # Discussion: {topic}\n\n\
         ## Context\n\nFixture context.\n\n\
         ## Rounds\n\n### Round 1 — assumptions (2026-01-02)\n\n**Focus**: scope\n\n\
         ## Conclusion\n\n**Decision**: do it\n"
    );
    common::put(store, &common::scope(), &[(&format!("discussions/{slug}.md"), &doc)]);
}

// --- 看板欄位由生命週期標記驅動（spec desktop-app）---

/// 只有欄位判定讀到的欄位有值的清單項（其餘取空）。
fn stage_summary(started_at: Option<&str>, completed: usize, total: usize, stage: Option<&str>) -> ChangeSummary {
    ChangeSummary {
        name: "demo".into(),
        summary: String::new(),
        status: "in-progress".into(),
        completed_tasks: completed,
        total_tasks: total,
        restale_from: Vec::new(),
        meta_error: None,
        repo: None,
        lifecycle: None,
        claimed_by: None,
        claimed_by_id: None,
        claimed_at: None,
        started_at: started_at.map(str::to_string),
        created_by: None,
        created: None,
        from_discussions: Vec::new(),
        delta_capabilities: Vec::new(),
        modified_at: None,
        review: None,
        verify: None,
        branch: None,
        landed_commit: None,
        fields: Default::default(),
        why_excerpt: None,
        stage: stage.map(str::to_string),
        created_by_id: None,
        ready_at: None,
        open_questions: None,
    }
}

#[test]
fn change_stage_matrix_follows_the_lifecycle_markers() {
    // spec「欄位判定矩陣」Example：0=提案中、1=進行中、2=已就緒。
    let summary = |started, completed, total| stage_summary(started, completed, total, None);
    let cases: [(Option<&str>, usize, usize, u8); 7] = [
        (None, 0, 0, 0),
        (None, 0, 28, 0),
        (None, 3, 28, 1),
        (Some("2026-07-30"), 0, 28, 1),
        (Some("2026-07-30"), 13, 28, 1),
        (None, 28, 28, 2),
        (Some("2026-07-30"), 28, 28, 2),
    ];
    for (started, completed, total, want) in cases {
        assert_eq!(
            remote::change_stage(&summary(started, completed, total)),
            want,
            "started={started:?} progress={completed}/{total}"
        );
    }
}

#[test]
fn change_stage_takes_the_listed_stage_and_derives_without_a_known_one() {
    // spec desktop-app「看板欄位以清單帶的階段為準」：回應帶 stage 時以它為準；
    // 不認得的值視同沒有，照引擎的階段函式推導。
    assert_eq!(remote::change_stage(&stage_summary(None, 1, 3, Some("ready"))), 2, "stage ready 以清單為準");
    assert_eq!(remote::change_stage(&stage_summary(None, 0, 3, Some("paused"))), 0, "不認得的值照推導");
    assert_eq!(remote::change_stage(&stage_summary(Some("2026-07-30"), 0, 3, Some("paused"))), 1);
}

#[test]
fn started_at_rides_the_remote_change_list_payload() {
    // in-progress 蓋章後 startedAt 隨清單 payload 進桌面（系統匣與看板同源）。
    let h = common::harness();
    common::seed_change(h.store.as_ref(), FOUR_TASKS);
    seed_docs(
        h.store.as_ref(),
        &[(
            change_meta("started-zero"),
            "schema: spec-driven\ncreated: 2026-07-29\nstarted_at: 2026-07-30\nstarted_by: Momo <m@example.com>\n",
        )],
    );
    let (credentials, manager) = runtime(&h);
    let ws = open(&h, &credentials, &manager);

    let changes = ws.list_changes(&credentials, None).expect("list changes").changes;
    let started = changes
        .iter()
        .find(|c| c.summary.name == "started-zero")
        .expect("started change listed");
    assert_eq!(
        started.summary.started_at.as_deref(),
        Some("2026-07-30"),
        "startedAt comes from the server meta"
    );
    assert_eq!(
        remote::change_stage(&started.summary),
        1,
        "帶 startedAt 且完成數 0 判為進行中"
    );
    let unstarted = changes.iter().find(|c| c.summary.name == "demo").expect("demo listed");
    assert_eq!(unstarted.summary.started_at, None, "未開工 change 不帶 startedAt");
    assert_eq!(remote::change_stage(&unstarted.summary), 0, "未開工零進度停在提案中");
}

#[test]
fn the_remote_list_items_carry_the_new_summary_fields_to_the_front_end() {
    // client-protocol「變更、討論與已封存清單的回應帶識別、階段與時間欄位」Scenario
    // 「遠端專案的卡片有描述列」的資料面：清單項把 ChangeSummary 攤平給前端。
    let h = common::harness();
    common::seed_change(h.store.as_ref(), FOUR_TASKS);
    seed_docs(
        h.store.as_ref(),
        &[
            (
                change_meta("ready"),
                "schema: spec-driven\ncreated: 2026-11-24\ncreated_by: Ann\ncreated_by_id: u_1\nready_at: 2026-11-25T09:00:00+08:00\n",
            ),
            ("changes/ready/proposal.md".to_string(), "## Why\n\nThe card shows this line.\n"),
            ("changes/ready/tasks.md".to_string(), "- [x] 1.1 a\n"),
        ],
    );
    let (credentials, manager) = runtime(&h);
    let ws = open(&h, &credentials, &manager);
    let list = ws.list_changes(&credentials, None).expect("list changes");
    let item = |name: &str| {
        let item = list.changes.iter().find(|c| c.summary.name == name).unwrap_or_else(|| panic!("{name} listed"));
        serde_json::to_value(item).unwrap()
    };
    let ready = item("ready");
    assert_eq!(ready["whyExcerpt"], "The card shows this line.", "{ready}");
    assert_eq!(ready["stage"], "ready");
    assert_eq!(ready["createdById"], "u_1");
    assert_eq!(ready["readyAt"], "2026-11-25");
    let demo = item("demo");
    assert_eq!(demo["stage"], "proposed", "{demo}");
    for key in ["whyExcerpt", "createdById", "readyAt"] {
        assert!(demo.get(key).is_none(), "{key}: {demo}");
    }

    // A response without the fields (an older server): no key, no made-up value.
    let mut old = list.changes.iter().find(|c| c.summary.name == "ready").unwrap().clone();
    (old.summary.why_excerpt, old.summary.stage, old.summary.created_by_id, old.summary.ready_at) = (None, None, None, None);
    let old = serde_json::to_value(&old).unwrap();
    for key in ["whyExcerpt", "stage", "createdById", "readyAt"] {
        assert!(old.get(key).is_none(), "{key}: {old}");
    }
}

// --- 開啟入口：handshake fail-closed ---

#[test]
fn open_handshakes_and_returns_identity_and_capability_description() {
    let h = common::harness();
    common::seed_change(h.store.as_ref(), FOUR_TASKS);
    let (credentials, manager) = runtime(&h);

    // 單 repo 的 project：省略 repo 由 server 自動綁定。
    let (_, info) =
        remote::open_workspace(&h.origin, "demo", &manager, &credentials).expect("open");
    assert_eq!(info.project_key, "demo");
    assert_eq!(info.project_name, "Demo", "handshake 回的 project 顯示名");
    assert_eq!(info.repo_key, "backend", "單 repo 自動綁定");
    assert_eq!(info.repo_name, "backend");

    // 顯式 project/repo 形式同樣成立。
    let (_, info2) =
        remote::open_workspace(&h.origin, "demo/backend", &manager, &credentials).expect("open");
    assert_eq!(info2.repo_key, "backend");

    // capability 描述：直達／組合類為真、不支援類為假（決策 1 矩陣）。
    let caps = &info.capabilities;
    for (name, on) in [
        ("listChanges", caps.list_changes),
        ("listSpecs", caps.list_specs),
        ("status", caps.status),
        ("getDocument", caps.get_document),
        ("setTaskDone", caps.set_task_done),
        ("setAllTasks", caps.set_all_tasks),
        ("archive", caps.archive),
        ("listDiscussions", caps.list_discussions),
        ("getDiscussionDocument", caps.get_discussion_document),
        ("promoteDiscussion", caps.promote_discussion),
        ("archiveDiscussion", caps.archive_discussion),
        ("listArchived", caps.list_archived),
        ("getArchivedDocument", caps.get_archived_document),
        ("archivedCapabilities", caps.archived_capabilities),
        ("searchWorkspace", caps.search_workspace),
        ("getSpecDocument", caps.get_spec_document),
        // remote-verb-parity：動詞端點直達，editor handshake 四欄全真。
        ("validate", caps.validate),
        ("analyze", caps.analyze),
        ("deleteChange", caps.delete_change),
        ("moveTask", caps.move_task),
        // remote-board-order：看板拖排直達 board resource，editor 為真。
        ("reorderCard", caps.reorder_card),
        // remote-read-parity：change 詮釋資料與 capability 清單以 status
        // payload 既有欄位映射——資料已在 wire 上，capability 為真。
        ("changeMeta", caps.change_meta),
        ("changeCapabilities", caps.change_capabilities),
        // remote-claim-ownership：editor handshake 的認領面為真。
        ("claim", caps.claim),
    ] {
        assert!(on, "{name} 是直達／組合／payload 映射類，capability 應為真");
    }
    assert!(
        caps.live_updates,
        "handshake 宣告了 SSE 與 polling——事件能力為真"
    );
}

#[test]
fn open_fails_closed_on_403_404_and_ambiguity() {
    let h = common::harness();
    common::seed_change(h.store.as_ref(), FOUR_TASKS);

    // 403：有效 token、非成員——server 拒絕原樣呈現。
    let stranger_invite = h
        .identity
        .create_invitation(NewInvitation {
            email: "stranger@example.com".to_string(),
            display: "Stranger".to_string(),
            memberships: vec![],
            admin: false,
            expires_at: Utc::now() + Duration::days(1),
        })
        .expect("invite");
    let stranger_id = h
        .identity
        .accept_invitation(&stranger_invite, "pw-stranger")
        .expect("accept");
    let (_, stranger_pat) = h
        .identity
        .create_pat(&stranger_id, "test", None)
        .expect("pat");
    let credentials = MemoryCredentialStore::new();
    credentials
        .set(&h.origin, CredentialKind::Pat, &stranger_pat)
        .expect("set");
    let manager = Arc::new(TokenManager::new(&h.origin));
    let err = remote::open_workspace(&h.origin, "demo", &manager, &credentials)
        .expect_err("非成員 fail-closed");
    assert_eq!(err.status, Some(403), "403 原樣回錯：{}", err.message);

    // 404：不存在的 project。
    let (credentials, manager) = runtime(&h);
    let err = remote::open_workspace(&h.origin, "nope", &manager, &credentials)
        .expect_err("不存在的 project fail-closed");
    assert_eq!(err.status, Some(404));
    assert!(
        err.message.contains("nope"),
        "server 錯誤原樣呈現：{}",
        err.message
    );

    // 多義：multi 有兩個 repo、未指定——server 的 refused 原樣呈現。
    let err = remote::open_workspace(&h.origin, "multi", &manager, &credentials)
        .expect_err("多 repo 未指定 fail-closed");
    assert_eq!(err.status, Some(409));
    assert!(
        err.message.contains("web") && err.message.contains("api"),
        "多義拒絕帶候選清單：{}",
        err.message
    );
}

#[test]
fn remote_open_failure_serializes_machine_readable_fields_without_credentials() {
    let cases = [
        ("transport", None, None),
        ("unauthorized", Some("permission_denied"), Some(401)),
        ("forbidden", Some("permission_denied"), Some(403)),
        ("missing", Some("not_found"), Some(404)),
        ("unknown", Some("future_reason"), Some(599)),
    ];

    for (message, reason, status) in cases {
        let failure = remote::RemoteOpenFailure::from(RemoteError {
            message: message.to_string(),
            reason: reason.map(str::to_string),
            status,
            evidence: None,
        });
        let value = serde_json::to_value(failure).expect("serialize remote_open failure");
        let object = value.as_object().expect("failure is an object");

        assert_eq!(object.len(), 3, "failure payload 只允許三個公開欄位");
        assert_eq!(object.get("message").and_then(|v| v.as_str()), Some(message));
        assert_eq!(object.get("reason").and_then(|v| v.as_str()), reason);
        assert_eq!(object.get("status").and_then(|v| v.as_u64()), status.map(u64::from));
        for forbidden in [
            "token",
            "accessToken",
            "refreshCredential",
            "pat",
            "authorization",
            "keychain",
        ] {
            assert!(!object.contains_key(forbidden), "不得序列化 {forbidden}");
        }
    }
}

// --- 遠端規格清單項帶摘要與佔位標記（spec client-protocol「正式規格清單回應的摘要欄位」）---

#[test]
fn remote_spec_items_carry_the_summary_and_the_placeholder_flag() {
    let h = common::harness();
    let placeholder =
        format!("{} change 'demo'. Update Purpose after archive.", speclink_core::model::PURPOSE_TBD_PREFIX);
    seed_docs(
        h.store.as_ref(),
        &[
            (
                spec("auth"),
                "## Purpose\n\n登入與工作階段的行為契約。\n\n## Requirements\n\n### Requirement: 登入\n\n### Requirement: 單一登入\n",
            ),
            (spec("legacy"), &format!("## Purpose\n\n{placeholder}\n\n## Requirements\n\n### Requirement: a\n")),
        ],
    );
    let (credentials, manager) = runtime(&h);
    let ws = open(&h, &credentials, &manager);

    let listed = serde_json::to_value(ws.list_specs(&credentials).expect("list specs")).expect("json");
    let item = |id: &str| {
        listed["specs"].as_array().expect("specs").iter().find(|s| s["id"] == id).cloned().expect("listed")
    };

    let auth = item("auth");
    assert_eq!(auth["purposeExcerpt"], "登入與工作階段的行為契約。");
    assert_eq!(auth["requirementCount"], 2);
    assert_eq!(auth["purposeTbd"], false);
    let legacy = item("legacy");
    assert_eq!(legacy["purposeExcerpt"], placeholder.as_str());
    assert_eq!(legacy["requirementCount"], 1);
    assert_eq!(legacy["purposeTbd"], true);
}

#[test]
fn remote_spec_items_of_an_old_server_have_the_name_only() {
    // 舊版 Server 的回應只有 `id` 與 `path`：清單項不帶 `purposeTbd`，清單照常載入。
    let old = serde_json::from_str(r#"{"specs":[{"id":"auth","path":"specs/auth"}]}"#).expect("an old response");
    let listed = serde_json::to_value(remote::spec_list_items(old)).expect("json");
    assert_eq!(listed, serde_json::json!({ "specs": [{ "id": "auth", "path": "specs/auth" }] }));

    // A requirement count alone is a response with the summary: the flag is there.
    let counted =
        serde_json::from_str(r#"{"specs":[{"id":"bare","path":"specs/bare","requirementCount":0}]}"#).expect("a response");
    let listed = serde_json::to_value(remote::spec_list_items(counted)).expect("json");
    assert_eq!(
        listed,
        serde_json::json!({ "specs": [{ "id": "bare", "path": "specs/bare", "requirementCount": 0, "purposeTbd": false }] })
    );
}

// --- 直達類：逐方法回 server 真值 ---

#[test]
fn changes_specs_and_artifacts_read_server_truth() {
    let h = common::harness();
    common::seed_change(h.store.as_ref(), FOUR_TASKS);
    seed_docs(h.store.as_ref(), &[(spec("auth"), "## Purpose\n\nAuth canon.\n")]);
    let (credentials, manager) = runtime(&h);
    let ws = open(&h, &credentials, &manager);

    let changes = ws.list_changes(&credentials, None).expect("list changes");
    assert_eq!(changes.changes.len(), 1);
    assert_eq!(changes.changes[0].summary.name, "demo");
    assert_eq!(changes.changes[0].summary.total_tasks, 4, "任務數是 server 真值");

    let specs = ws.list_specs(&credentials).expect("list specs");
    assert!(
        specs.specs.iter().any(|s| s.summary.id == "auth"),
        "正式規格清單：{:?}",
        specs.specs
    );

    let status = ws.change_status(&credentials, "demo").expect("status");
    assert_eq!(status.change_name, "demo");
    assert_eq!(status.schema_name, "spec-driven");
    assert!(
        status.artifacts.iter().any(|a| a.id == "tasks"),
        "artifact 狀態來自 server"
    );

    let doc = ws
        .document(&credentials, "demo", "tasks")
        .expect("document");
    assert!(
        doc.content.contains("- [ ] 1.1 First"),
        "artifact 內文是 server 真值"
    );

    // SpeclinkDataSource 的定址是檔名（proposal.md、tasks.md、specs/{cap}/spec.md）
    // ——server 端點吃 artifact id；runtime 單點正規化，UI 檔名不得漏成 400。
    let doc = ws
        .document(&credentials, "demo", "tasks.md")
        .expect("檔名定址同樣成立");
    assert!(doc.content.contains("- [ ] 1.1 First"));
    let err = ws
        .document(&credentials, "demo", "proposal.md")
        .expect_err("不存在的 artifact 是 404");
    assert_eq!(
        err.status,
        Some(404),
        "檔名正規化後缺席是 not_found、不是 invalid_argument"
    );
}

#[test]
fn archived_spec_document_and_search_reads_reach_server_truth() {
    let h = common::harness();
    common::seed_change(h.store.as_ref(), FOUR_TASKS);
    seed_discussion(h.store.as_ref(), "search-talk", "RemoteNeedle discussion");
    let dated_name = "2026-07-19-old-feature";
    seed_docs(
        h.store.as_ref(),
        &[
            (spec("auth"), "# auth Specification\n\nRemote canonical truth.\n"),
            (artifact("demo", "proposal.md"), "## Why\n\nRemoteNeedle in a change.\n"),
            (
                archived(dated_name, ".openspec.yaml"),
                "schema: spec-driven\ncreated_by: Creator\nfrom_discussion: source-talk\n",
            ),
            (archived(dated_name, "proposal.md"), "## Why\n\nRemote archived truth.\n"),
            (archived(dated_name, "tasks.md"), "- [x] 1.1 Done\n"),
            (
                archived(dated_name, "specs/auth/spec.md"),
                "## ADDED Requirements\n\n### Requirement: Login\n",
            ),
        ],
    );

    let (credentials, manager) = runtime(&h);
    let ws = open(&h, &credentials, &manager);
    assert_eq!(
        ws.spec_document(&credentials, "auth")
            .expect("spec document")
            .content,
        "# auth Specification\n\nRemote canonical truth.\n"
    );

    let archived = ws.list_archived(&credentials).expect("archived list");
    let entry = archived
        .archived
        .iter()
        .find(|entry| entry.item.dated_name == dated_name)
        .expect("archived item");
    let item = &entry.item;
    assert_eq!(item.tasks_done, Some(1));
    assert_eq!(item.spec_count, 1);
    assert_eq!(item.created_by.as_deref(), Some("Creator"));
    assert_eq!(item.from_discussions, ["source-talk"]);
    // 沒有章也沒有化石工單：兩個關卡的結局都是 none。
    assert_eq!((entry.review_status, entry.verify_status), (Some("none"), Some("none")));
    // client-protocol「已封存清單回應的說明欄位」：回應的 `whyExcerpt`（提案 Why 的第一行）
    // 原樣帶到清單項，前端的已封存卡片用它顯示描述列。
    assert_eq!(item.why_excerpt.as_deref(), Some("Remote archived truth."));
    let payload = serde_json::to_value(&archived).expect("serialize archived list");
    let listed = payload["archived"]
        .as_array()
        .and_then(|items| items.iter().find(|item| item["datedName"] == dated_name))
        .expect("archived item in the payload");
    assert_eq!(listed["whyExcerpt"], "Remote archived truth.", "{listed}");
    assert_eq!(
        ws.archived_document(&credentials, dated_name, "proposal.md")
            .expect("archived document")
            .content,
        "## Why\n\nRemote archived truth.\n"
    );
    assert_eq!(
        ws.archived_capabilities(&credentials, dated_name)
            .expect("archived capabilities"),
        ["auth"]
    );

    let search = ws
        .search_workspace(&credentials, "remoteneedle")
        .expect("search");
    assert_eq!(search.hits.len(), 2);
    assert!(search.hits.iter().any(|hit| hit.kind == "change"));
    assert!(search.hits.iter().any(|hit| hit.kind == "discussion"));
}

#[test]
fn task_flips_claim_and_archive_write_through() {
    let h = common::harness();
    common::seed_change(h.store.as_ref(), FOUR_TASKS);
    // 一個 delta spec 讓 archive 有 capability 可折入正典。
    seed_docs(
        h.store.as_ref(),
        &[(
            artifact("demo", "specs/auth/spec.md"),
            // 新開 capability 的 delta 自帶合格 Purpose，否則封存被 Purpose 守門擋下
            // （spec archive-merge「新 capability 的 Purpose 自 delta 帶入」）。
            "## Purpose\n\n本 capability 負責使用者登入與登出的可觀察行為，涵蓋工作階段的建立、續期與撤銷三段流程。\n\n\
             ## ADDED Requirements\n\n### Requirement: Login\n\nUsers SHALL log in.\n\n\
             #### Scenario: ok\n\n- **WHEN** login\n- **THEN** ok\n",
        )],
    );
    let (credentials, manager) = runtime(&h);
    let ws = open(&h, &credentials, &manager);

    ws.set_task_done(&credentials, "demo", "1", true)
        .expect("task done");
    let doc = ws
        .document(&credentials, "demo", "tasks")
        .expect("document");
    assert!(
        doc.content.contains("- [x] 1.1 First"),
        "勾選寫穿 server：{}",
        doc.content
    );

    ws.set_task_done(&credentials, "demo", "1", false)
        .expect("task undone");
    let doc = ws
        .document(&credentials, "demo", "tasks")
        .expect("document");
    assert!(
        doc.content.contains("- [ ] 1.1 First"),
        "取消勾選寫穿 server"
    );

    let claim = ws.claim(&credentials, "demo").expect("claim");
    assert_eq!(
        claim.claimed_by.as_deref(),
        Some(common::ACTOR_IDENTITY),
        "claim 回實際 actor"
    );

    // 封存前補完任務——單筆封存的任務完成度守門（archive-readiness-gating）
    // 一體適用 server 通道，未完成 change 會被拒絕。
    for task in ["1", "2", "3", "4"] {
        ws.set_task_done(&credentials, "demo", task, true)
            .expect("complete before archive");
    }

    let archived = ws.archive(&credentials, "demo", false, false).expect("archive");
    assert_eq!(archived.specs.len(), 1, "delta spec 折入正典");
    assert_eq!(archived.specs[0].capability, "auth");
    let changes = ws.list_changes(&credentials, None).expect("list changes");
    assert!(changes.changes.is_empty(), "archive 後不在 active 清單");
}

// --- spec desktop-app「remote 專案的審查與驗證標示」（station-status-and-landing D7）---

const ONE_TASK_DONE: &str = "- [x] 1.1 Only\n";
const REVIEW_TICKET: &str = "# Review — demo\n\n## Round 1\n\n**Scope**: src/a.rs\n";
const VERIFY_TICKET: &str = "# Verify — demo\n\n## Round 1\n\n**Scope**: src/a.rs\n";

/// 變更產出的鍵。
fn artifact(change: &str, artifact: &str) -> String {
    format!("changes/{change}/{artifact}")
}

/// 正式規格的鍵。
fn spec(capability: &str) -> String {
    format!("specs/{capability}/spec.md")
}

/// 已封存變更的文件的鍵。
fn archived(dated_name: &str, doc: &str) -> String {
    format!("archive/changes/{dated_name}/{doc}")
}

/// 看板順序的鍵。
fn board_order() -> String {
    "board/order".to_string()
}

/// 一份已審查的 meta：任務錨 `tasks_total`、scope 是 `src/a.rs`（內容 `fn a() {}`）。
fn reviewed_meta(tasks_total: usize) -> String {
    reviewed_meta_at(tasks_total, None)
}

/// 同上，章另外記下蓋章時的 commit。
fn reviewed_meta_at(tasks_total: usize, commit: Option<&str>) -> String {
    let hash = speclink_core::station::content_fingerprint("fn a() {}\n");
    let commit = commit.map(|c| format!("reviewed_commit: \"{c}\"\n")).unwrap_or_default();
    format!(
        "schema: spec-driven\ncreated: 2026-11-01\nreviewed_at: 2026-11-02T10:00:00+08:00\n\
         reviewed_by: Rev <r@example.com>\nreviewed_tasks_total: {tasks_total}\nreviewed_rounds: 1\n{commit}\
         reviewed_scope:\n  - path: src/a.rs\n    hash: {hash}\n"
    )
}

fn git_in(dir: &std::path::Path, args: &[&str]) -> String {
    let out = std::process::Command::new("git").args(args).current_dir(dir).output().expect("run git");
    assert!(out.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&out.stderr));
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

/// 清單 payload 裡名為 `name` 的那一項（序列化後，即前端看到的形狀）。
fn listed(list: &remote::RemoteChangeList, name: &str) -> serde_json::Value {
    let payload = serde_json::to_value(list).expect("serialize list");
    payload["changes"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["name"] == name)
        .unwrap_or_else(|| panic!("{name} in {payload}"))
        .clone()
}

#[test]
fn the_remote_list_carries_the_station_statuses_the_board_reads() {
    // Scenarios「remote 看板顯示審查中」「沒有 checkout 時只看任務數」：鍵與本機清單項相同。
    let h = common::harness();
    seed_docs(
        h.store.as_ref(),
        &[
            (change_meta("in-review"), "schema: spec-driven\ncreated: 2026-11-01\n"),
            (artifact("in-review", "tasks.md"), ONE_TASK_DONE),
            (artifact("in-review", "review.md"), REVIEW_TICKET),
            (change_meta("reviewed"), &reviewed_meta(1)),
            (artifact("reviewed", "tasks.md"), ONE_TASK_DONE),
            (artifact("reviewed", "verify.md"), VERIFY_TICKET),
            (change_meta("recounted"), &reviewed_meta(3)),
            (artifact("recounted", "tasks.md"), ONE_TASK_DONE),
            (change_meta("plain"), "schema: spec-driven\ncreated: 2026-11-01\n"),
        ],
    );
    let (credentials, manager) = runtime(&h);
    let ws = open(&h, &credentials, &manager);
    let list = ws.list_changes(&credentials, None).expect("list changes");

    let in_review = listed(&list, "in-review");
    assert_eq!(in_review["reviewStatus"], "inReview", "{in_review}");
    assert_eq!(in_review["verifyStatus"], "none");
    assert!(in_review.get("reviewedAt").is_none(), "a ticket carries no stamp fields");

    let reviewed = listed(&list, "reviewed");
    assert_eq!(reviewed["reviewStatus"], "reviewed", "the task count matches: {reviewed}");
    assert_eq!(reviewed["reviewedAt"], "2026-11-02");
    assert_eq!(reviewed["reviewedBy"], "Rev <r@example.com>");
    assert_eq!(reviewed["verifyStatus"], "inVerify", "the two stations are judged apart");

    let recounted = listed(&list, "recounted");
    assert_eq!(recounted["reviewStatus"], "reviewedStale", "stamped over 3 tasks, 1 now: {recounted}");

    let plain = listed(&list, "plain");
    assert_eq!((&plain["reviewStatus"], &plain["verifyStatus"]), (&serde_json::json!("none"), &serde_json::json!("none")));
}

#[test]
fn a_checkout_turns_a_stamp_stale_when_a_scope_file_differs() {
    // Scenario「有 checkout 時偵測其後有變動」：任務數相符的已蓋章變更，再拿單筆回應
    // 的 scope 比 checkout 裡檔案的現值。
    // checkout 是一個 git repo，章記下的 commit 就是它的 HEAD——checkout 握有蓋章的那一版。
    let checkout = tempfile::tempdir().expect("checkout dir");
    for args in [&["init", "-q", "-b", "main"][..], &["config", "user.name", "T"], &["config", "user.email", "t@example.com"], &["config", "commit.gpgsign", "false"]] {
        git_in(checkout.path(), args);
    }
    std::fs::create_dir_all(checkout.path().join("src")).unwrap();
    let file = checkout.path().join("src").join("a.rs");
    std::fs::write(&file, "fn a() {}\n").unwrap();
    git_in(checkout.path(), &["add", "src/a.rs"]);
    git_in(checkout.path(), &["commit", "-q", "-m", "init"]);
    let head = git_in(checkout.path(), &["rev-parse", "HEAD"]);

    let h = common::harness();
    seed_docs(
        h.store.as_ref(),
        &[
            (change_meta("demo"), &reviewed_meta_at(1, Some(&head))),
            (artifact("demo", "tasks.md"), ONE_TASK_DONE),
            // 章蓋在這個 checkout 沒有的 commit 上：不比檔案。
            (change_meta("elsewhere"), &reviewed_meta_at(1, Some("0123456789abcdef0123456789abcdef01234567"))),
            (artifact("elsewhere", "tasks.md"), ONE_TASK_DONE),
        ],
    );
    let (credentials, manager) = runtime(&h);
    let ws = open(&h, &credentials, &manager);
    let status = |ws: &RemoteWorkspace| {
        listed(&ws.list_changes(&credentials, Some(checkout.path())).expect("list changes"), "demo")["reviewStatus"]
            .clone()
    };

    std::fs::write(&file, "fn a() {}\n").unwrap();
    assert_eq!(status(&ws), "reviewed", "the checkout holds the stamped content");
    std::fs::write(&file, "fn a() { changed(); }\n").unwrap();
    assert_eq!(status(&ws), "reviewedStale", "the file changed after the stamp");
    let elsewhere = listed(&ws.list_changes(&credentials, Some(checkout.path())).unwrap(), "elsewhere");
    assert_eq!(elsewhere["reviewStatus"], "reviewed", "stamped on a commit this checkout does not hold");
    std::fs::remove_file(&file).unwrap();
    assert_eq!(status(&ws), "reviewedStale", "a scope file that is gone reads as changed");
    // 沒有 checkout：只比任務數。
    let unbound = ws.list_changes(&credentials, None).expect("list changes");
    assert_eq!(listed(&unbound, "demo")["reviewStatus"], "reviewed");
}

#[test]
fn archiving_a_remote_change_in_review_carries_the_ticket_when_told_to() {
    // Scenario「封存審查中的 remote 變更」：不帶旗標被拒；帶上保留審查工單的旗標後封存，
    // 已封存清單顯示曾審查未通過。
    let h = common::harness();
    seed_docs(
        h.store.as_ref(),
        &[
            (change_meta("demo"), "schema: spec-driven\ncreated: 2026-11-01\n"),
            (artifact("demo", "tasks.md"), ONE_TASK_DONE),
            (artifact("demo", "review.md"), REVIEW_TICKET),
        ],
    );
    let (credentials, manager) = runtime(&h);
    let ws = open(&h, &credentials, &manager);

    let refused = ws.archive(&credentials, "demo", false, false).expect_err("an open ticket refuses the archive");
    assert!(refused.message.contains("review ticket"), "{}", refused.message);

    ws.archive(&credentials, "demo", true, false).expect("archive carrying the review ticket");
    let archived = ws.list_archived(&credentials).expect("archived list");
    let entry = archived.archived.iter().find(|e| e.item.name == "demo").expect("archived demo");
    assert_eq!(entry.review_status, Some("reviewedNotPassed"));
    assert_eq!(entry.verify_status, Some("none"));
    let payload = serde_json::to_value(&archived).expect("serialize archived list");
    assert_eq!(payload["archived"][0]["reviewStatus"], "reviewedNotPassed", "{payload}");
}

#[test]
fn discarding_a_remote_ticket_lets_the_archive_go_on() {
    // 三選項對話框的「放棄審查」在 remote 也作用：工單刪掉後一般封存放行。
    let h = common::harness();
    seed_docs(
        h.store.as_ref(),
        &[
            (change_meta("demo"), "schema: spec-driven\ncreated: 2026-11-01\n"),
            (artifact("demo", "tasks.md"), ONE_TASK_DONE),
            (artifact("demo", "verify.md"), VERIFY_TICKET),
        ],
    );
    let (credentials, manager) = runtime(&h);
    let ws = open(&h, &credentials, &manager);
    ws.discard_station(&credentials, "demo", "verify").expect("discard the verify ticket");
    assert_eq!(listed(&ws.list_changes(&credentials, None).unwrap(), "demo")["verifyStatus"], "none");
    ws.archive(&credentials, "demo", false, false).expect("archive");
}

#[test]
fn board_reorder_writes_the_board_resource_only_and_meta_is_untouched() {
    // 規格「board resource 為 scope 單文件且 server 不解析」Scenario「拖排不動
    // 卡片文件」＋「看板卡片順序以 board_rank 欄位為真相」修訂後的 remote 不寫
    // meta 斷言：拖排後只有 board resource 產生新 revision。
    let h = common::harness();
    common::seed_named_change(h.store.as_ref(), "alpha", FOUR_TASKS);
    common::seed_named_change(h.store.as_ref(), "bravo", FOUR_TASKS);
    common::seed_named_change(h.store.as_ref(), "carol", FOUR_TASKS);
    let (credentials, manager) = runtime(&h);
    let ws = open(&h, &credentials, &manager);

    let read_meta = |name: &str| {
        common::doc(h.store.as_ref(), &common::scope(), &change_meta(name)).expect("meta exists")
    };
    let before: Vec<_> = ["alpha", "bravo", "carol"].map(read_meta).into();

    ws.reorder_card(&credentials, "change", "carol", None, Some("alpha"))
        .expect("reorder lands");

    common::doc(h.store.as_ref(), &common::scope(), &board_order())
        .expect("board resource created by the first reorder");
    for (name, was) in ["alpha", "bravo", "carol"].iter().zip(before) {
        let now = read_meta(name);
        assert_eq!(now.content, was.content, "{name} 的 meta 內容不變");
        assert_eq!(now.version, was.version, "{name} 的 meta revision 不變");
    }

    // 清單 overlay 反映新序：carol 移到欄頂（alpha 之前），跨讀取持久。
    let changes = ws.list_changes(&credentials, None).expect("list changes");
    let names: Vec<&str> = changes.changes.iter().map(|c| c.summary.name.as_str()).collect();
    let pos = |n: &str| names.iter().position(|x| *x == n).expect("card present");
    assert!(pos("carol") < pos("alpha"), "拖排後 carol 在 alpha 前：{names:?}");
}

// --- 規格「remote 變更清單的排程欄位」「remote 排序 overlay 與本地語意同構」---

/// 一次 commit 新建多份文件進 demo/backend scope。
fn seed_docs(store: &dyn StorePort, docs: &[(String, &str)]) {
    let docs: Vec<(&str, &str)> = docs.iter().map(|(key, content)| (key.as_str(), *content)).collect();
    common::put(store, &common::scope(), &docs);
}

/// 變更 metadata 的鍵。
fn change_meta(name: &str) -> String {
    format!("changes/{name}/.meta.yaml")
}

#[test]
fn change_list_follows_the_plan_order_and_carries_the_schedule_fields() {
    // Scenario「remote 清單帶排程欄位」＋「變更卡依 plan 配置順序」：board 的
    // rank 讓 add-b 在前，但 add-b 依賴 add-a——清單照 plan 排成 add-a、add-b。
    let h = common::harness();
    seed_docs(
        h.store.as_ref(),
        &[
            (change_meta("add-a"), "schema: spec-driven\ncreated: 2026-09-01\n"),
            (
                change_meta("add-b"),
                "schema: spec-driven\ncreated: 2026-09-02\ndepends_on: add-a\n",
            ),
            (
                board_order(),
                r#"{"changes":{"add-b":"b","add-a":"f"},"discussions":{"beta":"b","alpha":"f"}}"#,
            ),
        ],
    );
    seed_discussion(h.store.as_ref(), "alpha", "Alpha");
    seed_discussion(h.store.as_ref(), "beta", "Beta");
    let (credentials, manager) = runtime(&h);
    let ws = open(&h, &credentials, &manager);

    let list = ws.list_changes(&credentials, None).expect("list changes");
    let names: Vec<&str> = list.changes.iter().map(|c| c.summary.name.as_str()).collect();
    assert_eq!(names, ["add-a", "add-b"], "plan order, not the board overlay");
    assert_eq!(list.plan_error, None);
    let payload = serde_json::to_value(&list).expect("serialize list");
    assert_eq!(payload["planError"], serde_json::Value::Null, "planError always travels");
    assert_eq!(payload["changes"][0]["wave"], 1);
    assert_eq!(payload["changes"][0]["blockedBy"], serde_json::json!([]));
    assert_eq!(payload["changes"][1]["name"], "add-b");
    assert_eq!(payload["changes"][1]["wave"], 2);
    assert_eq!(payload["changes"][1]["blockedBy"], serde_json::json!(["add-a"]));
    assert_eq!(payload["changes"][1]["dependsOn"], serde_json::json!(["add-a"]));
    assert_eq!(payload["changes"][1]["overlaps"], serde_json::json!([]));
    assert_eq!(payload["changes"][1]["totalTasks"], 0, "ChangeSummary fields stay flat");

    // 討論卡仍照 board resource overlay。
    let discussions = ws.list_discussions(&credentials).expect("list discussions");
    let slugs: Vec<&str> = discussions.active.iter().map(|d| d.slug.as_str()).collect();
    assert_eq!(slugs, ["beta", "alpha"]);
}

#[test]
fn merge_plan_carries_six_plan_fields() {
    // Scenario「remote 清單帶排程欄位」：add-b 依賴 add-a，add-b 與 add-c MODIFIED
    // 同一個 requirement；board 的 rank 讓 add-c 配置在 add-b 前——server 的 plan
    // 帶來的排程欄位全部疊到 add-b 上，archiveAfter 為 ["add-c"]。
    let h = common::harness();
    let modified = |change: &str| artifact(change, "specs/desktop-app/spec.md");
    let delta = "## MODIFIED Requirements\n\n### Requirement: 看板與任務\n\nbody\n";
    seed_docs(
        h.store.as_ref(),
        &[
            (change_meta("add-a"), "schema: spec-driven\ncreated: 2026-09-01\n"),
            (
                change_meta("add-b"),
                "schema: spec-driven\ncreated: 2026-09-02\ndepends_on: add-a\n",
            ),
            (change_meta("add-c"), "schema: spec-driven\ncreated: 2026-09-03\n"),
            (modified("add-b"), delta),
            (modified("add-c"), delta),
            (board_order(), r#"{"changes":{"add-b":"b","add-c":"c","add-a":"f"}}"#),
        ],
    );
    let (credentials, manager) = runtime(&h);
    let ws = open(&h, &credentials, &manager);

    let list = ws.list_changes(&credentials, None).expect("list changes");
    let names: Vec<&str> = list.changes.iter().map(|c| c.summary.name.as_str()).collect();
    assert_eq!(names, ["add-c", "add-a", "add-b"], "plan order");
    let payload = serde_json::to_value(&list).expect("serialize list");
    let add_b = &payload["changes"][2];
    assert_eq!(add_b["wave"], 2, "{add_b}");
    assert_eq!(add_b["blockedBy"], serde_json::json!(["add-a"]), "{add_b}");
    assert_eq!(add_b["dependsOn"], serde_json::json!(["add-a"]), "{add_b}");
    assert_eq!(
        add_b["overlaps"],
        serde_json::json!([{ "change": "add-c", "capabilities": ["desktop-app"] }]),
        "{add_b}"
    );
    assert_eq!(
        add_b["requirementOverlap"],
        serde_json::json!([{
            "change": "add-c",
            "capability": "desktop-app",
            "requirement": "看板與任務",
            "ownOperation": "MODIFIED",
            "otherOperation": "MODIFIED",
            "conflict": false,
        }]),
        "{add_b}"
    );
    assert_eq!(add_b["archiveAfter"], serde_json::json!(["add-c"]), "{add_b}");
    // 配置在前的 add-c 不必等任何人封存。
    assert_eq!(payload["changes"][0]["archiveAfter"], serde_json::json!([]));
}

#[test]
fn a_plan_cycle_falls_back_to_the_board_overlay_with_the_cycle_message() {
    // Scenario「remote 成環退回」：plan 回 409 → board overlay 序、排程欄位缺席、
    // planError 為訊息。
    let h = common::harness();
    seed_docs(
        h.store.as_ref(),
        &[
            (
                change_meta("add-a"),
                "schema: spec-driven\ncreated: 2026-09-01\ndepends_on: add-b\n",
            ),
            (
                change_meta("add-b"),
                "schema: spec-driven\ncreated: 2026-09-02\ndepends_on: add-a\n",
            ),
            (board_order(), r#"{"changes":{"add-b":"b","add-a":"f"}}"#),
        ],
    );
    let (credentials, manager) = runtime(&h);
    let ws = open(&h, &credentials, &manager);

    let list = ws.list_changes(&credentials, None).expect("a cycle still lists");
    let names: Vec<&str> = list.changes.iter().map(|c| c.summary.name.as_str()).collect();
    assert_eq!(names, ["add-b", "add-a"], "board overlay order");
    assert_eq!(
        list.plan_error.as_deref(),
        Some("dependency cycle: add-b -> add-a -> add-b")
    );
    let payload = serde_json::to_value(&list).expect("serialize list");
    for item in payload["changes"].as_array().expect("changes") {
        for field in PLAN_FIELDS {
            assert!(item.get(field).is_none(), "{field} is absent on a cycle: {item}");
        }
    }
}

#[test]
fn a_remote_drag_across_a_declared_dependency_sends_no_put() {
    // change-plan Scenario「remote 拖排違反依賴不發 PUT」：add-b 依賴 add-a，把
    // add-b 拖到 add-a 之前——單行錯誤、board resource 的內容與 revision 皆不變。
    let h = common::harness();
    seed_docs(
        h.store.as_ref(),
        &[
            (change_meta("add-a"), "schema: spec-driven\ncreated: 2026-09-01\n"),
            (
                change_meta("add-b"),
                "schema: spec-driven\ncreated: 2026-09-02\ndepends_on: add-a\n",
            ),
            (board_order(), r#"{"changes":{"add-a":"f","add-b":"n"},"discussions":{}}"#),
        ],
    );
    let (credentials, manager) = runtime(&h);
    let ws = open(&h, &credentials, &manager);
    let board = || {
        common::doc(h.store.as_ref(), &common::scope(), &board_order()).map(|doc| (doc.content, doc.version))
    };
    let before = board();

    let error = ws
        .reorder_card(&credentials, "change", "add-b", None, Some("add-a"))
        .expect_err("crossing a declared dependency is refused");
    assert_eq!(error.message, "cannot move 'add-b' there: it depends on add-a");
    assert_eq!(board(), before, "no PUT reached the board resource");

    // 不跨依賴的拖排照常落地。
    ws.reorder_card(&credentials, "change", "add-a", None, Some("add-b"))
        .expect("a legal move lands");
    assert_ne!(board(), before, "the legal move rewrote the board resource");
}

#[test]
fn discussion_flow_reads_and_writes_through() {
    let h = common::harness();
    common::seed_change(h.store.as_ref(), FOUR_TASKS);
    seed_discussion(h.store.as_ref(), "rate-limiting", "Rate limiting");
    seed_discussion(h.store.as_ref(), "old-topic", "Old topic");
    let (credentials, manager) = runtime(&h);
    let ws = open(&h, &credentials, &manager);

    let lists = ws.list_discussions(&credentials).expect("list discussions");
    assert!(
        lists.active.iter().any(|d| d.slug == "rate-limiting"),
        "active 清單是 server 真值"
    );
    assert!(lists.archived.is_empty(), "尚無 archived 討論");

    let shown = ws
        .discussion_document(&credentials, "rate-limiting")
        .expect("show")
        .expect("found");
    assert!(shown.content.contains("topic: Rate limiting"));
    assert!(
        shown.content.contains("**Decision**: do it"),
        "討論內文是 server 真值"
    );
    assert!(shown.cuts.is_empty(), "結論沒有刀");
    assert!(
        ws.discussion_document(&credentials, "no-such-topic").expect("404 is not an error").is_none(),
        "不存在的討論回 None"
    );

    let promoted = ws
        .promote_discussion(&credentials, "rate-limiting", None)
        .expect("promote");
    assert!(!promoted.change.is_empty(), "promote 回新 change 名");
    let changes = ws.list_changes(&credentials, None).expect("list changes");
    assert!(
        changes.changes.iter().any(|c| c.summary.name == promoted.change),
        "promote 產生的 change 出現在清單"
    );

    let archived = ws
        .archive_discussion(&credentials, "old-topic")
        .expect("archive discussion");
    assert!(
        archived.archived_to.contains("old-topic"),
        "封存路徑回真值：{}",
        archived.archived_to
    );
    let lists = ws.list_discussions(&credentials).expect("list discussions");
    assert!(
        !lists.active.iter().any(|d| d.slug == "old-topic"),
        "封存後離開 active"
    );
    assert!(
        lists.archived.iter().any(|d| d.slug == "old-topic"),
        "出現在 archived"
    );
}

// --- 組合類：set_tasks 中途失敗中止並回報筆數 ---

#[test]
fn composed_set_tasks_aborts_midway_and_reports_the_completed_count() {
    let h = common::harness();
    common::seed_change(h.store.as_ref(), FOUR_TASKS);
    let (credentials, manager) = runtime(&h);
    let ws = open(&h, &credentials, &manager);

    // 「99」不存在：前兩筆成功、第三筆失敗即中止，第四筆不得執行。
    let ids: Vec<String> = ["1", "2", "99", "4"]
        .iter()
        .map(|s| s.to_string())
        .collect();
    let failure = ws
        .set_tasks(&credentials, "demo", &ids, true)
        .expect_err("中途失敗即中止");
    assert_eq!(failure.completed, 2, "回報已完成筆數");

    let doc = ws
        .document(&credentials, "demo", "tasks")
        .expect("document");
    assert_eq!(
        doc.content.matches("- [x]").count(),
        2,
        "恰好前兩筆落地：{}",
        doc.content
    );
    assert!(doc.content.contains("- [ ] 1.4 Fourth"), "中止後不再前進");

    // set_all_tasks 走 server 的任務清單組合——把剩餘任務補完。
    let completed = ws
        .set_all_tasks(&credentials, "demo", true)
        .expect("set all");
    assert_eq!(completed, 2, "剩餘兩筆由組合實作補完");
    let doc = ws
        .document(&credentials, "demo", "tasks")
        .expect("document");
    assert_eq!(
        doc.content.matches("- [x]").count(),
        4,
        "全數完成：{}",
        doc.content
    );
}

// --- 不支援類：回拒絕錯誤 ---

#[test]
fn unsupported_operations_are_refused_with_a_zh_tw_message() {
    let err = remote::unsupported("全文搜尋");
    assert_eq!(
        err.reason.as_deref(),
        Some("unsupported"),
        "機讀 reason 固定"
    );
    assert!(
        err.message.contains("全文搜尋"),
        "訊息點名操作：{}",
        err.message
    );
    assert!(
        err.message.contains("尚未提供"),
        "繁中說明缺口來自 server：{}",
        err.message
    );
}

// --- 認領：capability 位依 role（remote-workspace-data「認領操作與認領人呈現」）---

#[test]
fn claim_capability_follows_the_membership_role() {
    let h = common::harness();
    common::seed_change(h.store.as_ref(), FOUR_TASKS);

    let (credentials, manager) = runtime(&h);
    let (_, editor) =
        remote::open_workspace(&h.origin, "demo", &manager, &credentials).expect("editor opens");
    assert!(editor.capabilities.claim, "editor 可認領");

    let invite = h
        .identity
        .create_invitation(NewInvitation {
            email: "reader@example.com".to_string(),
            display: "Reader".to_string(),
            memberships: vec!["demo".to_string()],
            admin: false,
            expires_at: Utc::now() + Duration::days(1),
        })
        .expect("invite reader");
    let reader_id = h
        .identity
        .accept_invitation(&invite, "pw-reader")
        .expect("accept");
    h.identity
        .admin_set_membership(
            &speclink_server::audit::AuditActor::system_cli(),
            &reader_id,
            "demo",
            speclink_server::identity::MembershipRole::Reader,
            true,
        )
        .expect("demote to reader");
    let (_, reader_pat) = h.identity.create_pat(&reader_id, "test", None).expect("pat");
    let reader_credentials = MemoryCredentialStore::new();
    reader_credentials
        .set(&h.origin, CredentialKind::Pat, &reader_pat)
        .expect("set reader pat");
    let reader_manager = Arc::new(TokenManager::new(&h.origin));
    let (_, reader) =
        remote::open_workspace(&h.origin, "demo", &reader_manager, &reader_credentials)
            .expect("reader opens");
    assert!(!reader.capabilities.claim, "reader 的認領面停用");
}

#[test]
fn station_ticket_maps_404_to_none_and_200_to_rounds() {
    // spec desktop-app「詳情抽屜的工單分頁」Scenario「遠端工單 404 顯示空態」：
    // 無工單時 GET /changes/{name}/{station} 是 404 → None（不是錯誤）；工單種下
    // 後回結構化 rounds，serde 序列化即 D1 形狀（camelCase、patchHash）。兩站
    // 互不混入：review 工單在，verify 仍是 None。
    let h = common::harness();
    common::seed_change(h.store.as_ref(), FOUR_TASKS);
    let (credentials, manager) = runtime(&h);
    let ws = open(&h, &credentials, &manager);

    assert!(
        ws.station_ticket(&credentials, "demo", "review")
            .expect("404 is the plain no-ticket branch, not an error")
            .is_none()
    );
    assert!(
        ws.station_ticket(&credentials, "ghost", "review")
            .expect("unknown change is 404 as well")
            .is_none()
    );

    let ticket_text = format!(
        "# Review — demo\n\n## Round 1\n\n**Phase**: discovery\n**Patch**: sha256:{}\n**Rules**: replace\n**Rule**: WARNING 新增的公開 API 要有對應的測試\n**Scope**: src/lib.rs\n\n- [WARNING] src/lib.rs — possible smell\n",
        "a".repeat(64)
    );
    seed_docs(h.store.as_ref(), &[(artifact("demo", "review.md"), ticket_text.as_str())]);

    let ticket = ws
        .station_ticket(&credentials, "demo", "review")
        .expect("200")
        .expect("ticket present");
    assert_eq!(ticket.rounds.len(), 1);
    assert_eq!(ticket.rounds[0].index, 1);
    assert_eq!(ticket.rounds[0].phase.as_deref(), Some("discovery"));
    assert_eq!(ticket.rounds[0].scope, ["src/lib.rs"]);
    assert_eq!(ticket.rounds[0].findings[0].severity, "WARNING");
    assert_eq!(ticket.rounds[0].findings[0].text, "possible smell");
    let json = serde_json::to_value(&ticket.rounds).expect("rounds serialize");
    assert!(
        json[0].get("patchHash").is_some() && json[0].get("patch_hash").is_none(),
        "D1 shape is camelCase: {json}"
    );
    // 遠端活工單交給與本機同一個組裝函式（D5）：payload 與本機解析同一份原文逐項相同，
    // 含 rules 與 reviewBaselineSmells。
    assert_eq!(
        remote::station_ticket_payload(ticket.clone()),
        speclink_desktop_core::query::ticket_json_from_text("review", &ticket_text),
        "remote live payload matches the local parse"
    );
    // server 比這支 desktop 新、帶來不認得的 baseline：比照封存原文解析失敗回 None
    // （空態），不畫成 replace 的套用規則列。
    let mut newer = ticket.clone();
    newer.rounds[0].rules.as_mut().expect("rules carried").baseline = "strict".into();
    assert_eq!(remote::station_ticket_payload(newer), None, "unknown baseline reads as no ticket");
    assert!(
        ws.station_ticket(&credentials, "demo", "verify")
            .expect("404")
            .is_none(),
        "the review ticket must not leak into the verify station"
    );
}

#[test]
fn archived_station_ticket_text_parses_into_the_d1_shape() {
    // spec desktop-app Scenario「遠端封存工單原文解析」：封存端點只給原文——
    // GET /archived/{dated}/artifacts/verify.md 取回後交引擎解析（desktop core 的
    // `ticket_json_from_text`），形狀與本機相同：rounds[].index／phase／patchHash／
    // scope／findings[].severity／path／text。未帶走的站（review.md 缺席）是 404，
    // 對應指令回 null。
    let h = common::harness();
    common::seed_change(h.store.as_ref(), FOUR_TASKS);
    let dated_name = "2026-07-19-carried-verify";
    let hash = "c".repeat(64);
    let ticket_text = format!(
        "# Verify — demo\n\n## Round 1\n\n**Phase**: discovery\n**Patch**: sha256:{hash}\n**Scope**: src/lib.rs\n\n- [WARNING] src/lib.rs — Correctness: scenario uncovered\n"
    );
    let archived = |doc: &str| archived(dated_name, doc);
    seed_docs(
        h.store.as_ref(),
        &[
            (archived(".openspec.yaml"), "schema: spec-driven\n"),
            (archived("verify.md"), ticket_text.as_str()),
        ],
    );

    let (credentials, manager) = runtime(&h);
    let ws = open(&h, &credentials, &manager);
    let document = ws
        .archived_document(&credentials, dated_name, "verify.md")
        .expect("carried verify.md is served as raw text");
    let ticket =
        speclink_desktop_core::query::ticket_json_from_text("verify", &document.content)
            .expect("raw text parses through the engine");
    assert_eq!(
        ticket,
        serde_json::json!({
            "rounds": [{
                "index": 1,
                "phase": "discovery",
                "patchHash": format!("sha256:{hash}"),
                "rules": null,
                "scope": ["src/lib.rs"],
                "findings": [{
                    "severity": "WARNING",
                    "path": "src/lib.rs",
                    "text": "Correctness: scenario uncovered",
                }],
            }],
            "reviewBaselineSmells": speclink_core::skills::REVIEW_BASELINE_SMELLS,
        })
    );
    let missing = ws
        .archived_document(&credentials, dated_name, "review.md")
        .err()
        .expect("review.md was not carried");
    assert_eq!(missing.status, Some(404), "{}", missing.message);
}

#[test]
fn live_ticket_json_matches_the_local_parse() {
    // spec desktop-app「詳情頁的工單分頁」：遠端活工單的前端資料與本機解析同一份原文
    // 相同；沒有工單是 None，不是錯誤。
    let h = common::harness();
    common::seed_change(h.store.as_ref(), FOUR_TASKS);
    let (credentials, manager) = runtime(&h);
    let ws = open(&h, &credentials, &manager);
    assert_eq!(ws.live_ticket_json(&credentials, "demo", "review").expect("404 is no ticket"), None);

    seed_docs(h.store.as_ref(), &[(artifact("demo", "review.md"), REVIEW_TICKET)]);

    let local = speclink_desktop_core::query::ticket_json_from_text("review", REVIEW_TICKET);
    assert!(local.is_some(), "the fixture parses");
    assert_eq!(ws.live_ticket_json(&credentials, "demo", "review").expect("200"), local);
    assert_eq!(
        ws.live_ticket_json(&credentials, "demo", "verify").expect("404 is no ticket"),
        None,
        "the review ticket must not leak into the verify station"
    );
}

#[test]
fn archived_ticket_json_reads_missing_and_broken_text_as_none() {
    // spec desktop-app Scenario「遠端封存工單原文解析」：有帶走的工單與本機解析相同；沒帶走
    // （404）與解析不了的原文都是 None。
    let h = common::harness();
    common::seed_change(h.store.as_ref(), FOUR_TASKS);
    let (carried, broken) = ("2026-07-19-carried-verify", "2026-07-20-broken-verify");
    seed_docs(
        h.store.as_ref(),
        &[
            (archived(carried, ".openspec.yaml"), "schema: spec-driven\n"),
            (archived(carried, "verify.md"), VERIFY_TICKET),
            (archived(broken, ".openspec.yaml"), "schema: spec-driven\n"),
            (archived(broken, "verify.md"), "# Verify — demo\n"),
        ],
    );
    let (credentials, manager) = runtime(&h);
    let ws = open(&h, &credentials, &manager);

    let local = speclink_desktop_core::query::ticket_json_from_text("verify", VERIFY_TICKET);
    assert!(local.is_some(), "the fixture parses");
    assert_eq!(ws.archived_ticket_json(&credentials, carried, "verify").expect("carried"), local);
    assert_eq!(ws.archived_ticket_json(&credentials, carried, "review").expect("404 is no ticket"), None);

    ws.archived_document(&credentials, broken, "verify.md").expect("the broken text is served, not a 404");
    assert_eq!(ws.archived_ticket_json(&credentials, broken, "verify").expect("broken text is no ticket"), None);
}

#[test]
fn an_unknown_station_sends_no_request() {
    // 這個 workspace 沒有任何憑證：認得的站別一送請求就是憑證錯誤，兩個讀取都照傳、不讀成
    // 「沒有工單」。
    let origin = "http://server.test";
    let credentials = MemoryCredentialStore::new();
    let manager = Arc::new(TokenManager::new(origin));
    let ws = RemoteWorkspace::at(origin, "demo", "backend", &manager);
    let live = ws.live_ticket_json(&credentials, "demo", "review").expect_err("a known station asks the server");
    assert!(live.message.contains("重新登入"), "{}", live.message);
    let archived = ws
        .archived_ticket_json(&credentials, "2026-07-19-demo", "verify")
        .expect_err("a known station asks the server");
    assert!(archived.message.contains("重新登入"), "{}", archived.message);
    // 上面的呼叫讓連線進入需要重新登入，寫入從此一問就被拒：下面 `discard_station` 回的是
    // 「不認得的站別」，才證明它先認站別、再檢查可不可以寫入。
    assert_eq!(manager.connection_state(), remote::ConnectionState::NeedsReauth);

    // `quality` 之外的值會拼成別的網址，或只差大小寫：一樣不認得。
    for station in ["quality", "", "Review", "review/../verify"] {
        assert_eq!(ws.live_ticket_json(&credentials, "demo", station).expect("no request"), None, "{station:?}");
        assert_eq!(
            ws.archived_ticket_json(&credentials, "2026-07-19-demo", station).expect("no request"),
            None,
            "{station:?}"
        );
        let error = ws.discard_station(&credentials, "demo", station).expect_err("nothing to discard");
        assert_eq!(error.message, format!("unknown station: {station}"));
    }
}

// --- remote 專案的技能檔：基準是 Server 提供的技能（remote-skill-delivery D6） ---

#[test]
fn a_remote_checkout_is_probed_and_updated_from_what_the_server_gives() {
    use speclink_core::init::{managed_skills, ASSET_VERSION};
    use speclink_core::skills::{RenderTarget, SpecLocation, Tool};

    let h = common::harness();
    let (credentials, manager) = runtime(&h);
    let ws = open(&h, &credentials, &manager);
    let dir = tempfile::tempdir().expect("tempdir");
    let url = format!("{}/api/speclink/v1/projects/demo", h.origin);
    speclink_core::init::init_remote(dir.path(), &[Tool::Claude], true, &url, Some("backend")).expect("checkout");
    let propose = dir.path().join(".claude").join("skills").join("speclink-propose").join("SKILL.md");
    let probe = || ws.probe_assets(&credentials, dir.path()).expect("probe").expect("the server declares skills");

    // 這台 server 與 app 同版、流程設定沒有開啟 worktree：剛產生的技能檔就是它提供的。
    let current = probe();
    assert_eq!(current["status"], "current", "{current}");
    assert_eq!(current["serverVersion"], ASSET_VERSION);
    assert_eq!(current["appOlderThanServer"], false);

    // 改壞一支：過期，並列出那個檔案。
    std::fs::write(&propose, "edited by hand\n").expect("edit");
    let stale = probe();
    assert_eq!(stale["status"], "stale", "{stale}");
    assert_eq!(stale["differingFiles"], serde_json::json!([".claude/skills/speclink-propose/SKILL.md"]));

    // 更新：寫回 Server 的全文。
    let outcome = ws
        .skills_to_install(&credentials, dir.path())
        .expect("the server's texts")
        .install(dir.path())
        .expect("update");
    assert_eq!(outcome["updated"], serde_json::json!(["claude"]), "{outcome}");
    let served = managed_skills(
        RenderTarget::Builtin(Tool::Claude),
        false,
        speclink_core::workspace::DEFAULT_SPEC_DIR,
        SpecLocation::Elsewhere,
    );
    let (_, expected) = served.iter().find(|(dir, _)| dir == "speclink-propose").expect("propose is served");
    assert_eq!(&std::fs::read_to_string(&propose).expect("read"), expected);
    assert_eq!(probe()["status"], "current");
}

#[test]
fn a_remote_checkout_without_a_tool_has_nothing_to_probe() {
    let h = common::harness();
    let (credentials, manager) = runtime(&h);
    let ws = open(&h, &credentials, &manager);
    let dir = tempfile::tempdir().expect("tempdir");
    let url = format!("{}/api/speclink/v1/projects/demo", h.origin);
    std::fs::write(dir.path().join(".speclink.yaml"), format!("remote:\n  url: {url}\n")).expect("config");
    assert_eq!(ws.probe_assets(&credentials, dir.path()).expect("probe"), None);
}

/// 一台固定回應的假 server：`/binding` 回 `binding`，`/skills` 回 `skills`；記下每個請求的
/// 「METHOD 路徑」與內容。回傳 (origin, 請求記錄)。
fn skills_fake(
    binding: String,
    skills: &'static str,
) -> (Arc<tiny_http::Server>, String, Arc<std::sync::Mutex<Vec<(String, String)>>>) {
    let server = Arc::new(tiny_http::Server::http("127.0.0.1:0").expect("bind"));
    let origin = format!("http://{}", server.server_addr());
    let asked: Arc<std::sync::Mutex<Vec<(String, String)>>> = Arc::default();
    let (looper, log) = (server.clone(), asked.clone());
    std::thread::spawn(move || {
        for mut req in looper.incoming_requests() {
            let mut body = String::new();
            let _ = req.as_reader().read_to_string(&mut body);
            let path = req.url().to_string();
            log.lock().unwrap().push((format!("{} {path}", req.method()), body));
            let answer = if path.ends_with("/binding") { binding.clone() } else { skills.to_string() };
            let _ = req.respond(tiny_http::Response::from_string(answer));
        }
    });
    (server, origin, asked)
}

fn fake_binding(capabilities: &str) -> String {
    format!(
        r#"{{"actor":{{"id":"u_1","name":"Tester"}},"project":{{"id":"prj_demo","key":"demo","name":"Demo"}},"repo":{{"id":"repo_backend","key":"backend","name":"Backend"}},"apiVersion":"1","engineVersion":"0.12.0","capabilities":{capabilities}}}"#
    )
}

/// 連到 `origin` 的 claude checkout 與它的 workspace 把手。
fn fake_checkout(origin: &str) -> (tempfile::TempDir, MemoryCredentialStore, RemoteWorkspace) {
    let dir = tempfile::tempdir().expect("tempdir");
    let url = format!("{origin}/api/speclink/v1/projects/demo");
    let claude = [speclink_core::skills::Tool::Claude];
    speclink_core::init::init_remote(dir.path(), &claude, true, &url, Some("backend")).expect("checkout");
    let credentials = MemoryCredentialStore::new();
    credentials.set(origin, CredentialKind::Pat, "spk_pat_test").expect("set pat");
    let workspace = RemoteWorkspace::at(origin, "demo", "backend", &Arc::new(TokenManager::new(origin)));
    (dir, credentials, workspace)
}

#[test]
fn an_archived_item_of_a_server_that_sends_no_why_excerpt_has_no_key_and_the_list_loads() {
    // client-protocol「已封存清單回應的說明欄位」Scenario「桌面連到舊版 Server 時清單照常載入」：
    // 回應的項目沒有 `whyExcerpt`，清單項沒有這個鍵，名稱、日期與任務數照常。
    const OLD: &str = r#"{"archived":[{"datedName":"2026-11-22-add-two","date":"2026-11-22","name":"add-two","tasksTotal":3,"tasksDone":3,"specCount":1,"fromDiscussions":[]}]}"#;
    let (server, origin, _) = skills_fake(fake_binding("{}"), OLD);
    let (_dir, credentials, ws) = fake_checkout(&origin);

    let archived = ws.list_archived(&credentials).expect("the list loads");

    assert_eq!(archived.archived.len(), 1);
    assert_eq!(archived.archived[0].item.why_excerpt, None);
    let payload = serde_json::to_value(&archived).expect("serialize archived list");
    let item = &payload["archived"][0];
    assert!(item.get("whyExcerpt").is_none(), "{item}");
    assert_eq!(
        (&item["name"], &item["date"], &item["tasksDone"], &item["tasksTotal"]),
        (&serde_json::json!("add-two"), &serde_json::json!("2026-11-22"), &serde_json::json!(3), &serde_json::json!(3))
    );
    server.unblock();
}

#[test]
fn a_server_that_declares_no_skills_gives_nothing_to_probe_and_is_not_asked_for_skills() {
    let (server, origin, asked) = skills_fake(fake_binding("{}"), "{}");
    let (dir, credentials, ws) = fake_checkout(&origin);

    assert_eq!(ws.probe_assets(&credentials, dir.path()).expect("probe"), None);
    let calls: Vec<String> = asked.lock().unwrap().iter().map(|(call, _)| call.clone()).collect();
    assert_eq!(calls, ["GET /api/speclink/v1/projects/demo/binding"], "the handshake, and no skills request");
    assert!(ws.skills_to_install(&credentials, dir.path()).is_err(), "nothing to install either");
    server.unblock();
}

#[test]
fn a_probe_asks_for_digests_only() {
    let skills = r#"{"version":"v1.58.0","targets":[{"tool":"claude","skills":[{"name":"apply","digest":"sha256:00"}]}]}"#;
    let (server, origin, asked) = skills_fake(fake_binding(r#"{"skills":{"version":"v1.58.0"}}"#), skills);
    let (dir, credentials, ws) = fake_checkout(&origin);

    let probe = ws.probe_assets(&credentials, dir.path()).expect("probe").expect("the server declares skills");
    assert_eq!(probe["serverVersion"], "v1.58.0");
    assert_eq!(probe["status"], "stale", "the checkout holds the local templates: {probe}");
    let sent = asked.lock().unwrap().clone();
    let (call, body) = sent.last().expect("a skills request");
    assert_eq!(call, "POST /api/speclink/v1/projects/demo/skills");
    assert_eq!(body, r#"{"targets":[{"tool":"claude"}]}"#, "no `contents`: the texts are not downloaded");
    server.unblock();
}
