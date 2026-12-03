//! Remote workflow policy reads and CAS writes. The server owns both
//! authorization and validation: a reader cannot bypass the desktop, invalid
//! YAML never lands, and a stale revision leaves the winner untouched.

use crate::common;

use serde_json::{json, Value};
use speclink_protocol::error::{ErrorReason, ErrorResponse};
use speclink_server::audit::AuditActor;
use speclink_server::identity::MembershipRole;
use speclink_server::state::AppState;

const INITIAL: &str = "schema: spec-driven\nlocale: en\n";
const WINNER: &str = "schema: spec-driven\nlocale: tw\ntdd: true\n";

struct Fixture {
    base: String,
    store: common::TestStore,
    editor_pat: String,
    reader_pat: String,
}

fn fixture() -> Fixture {
    let store = common::TestStore::memory();
    store.put("demo", "backend", &[("config.yaml", INITIAL)]);

    let state = common::state_with(store.shared());
    let (editor_pat, _editor_id) = common::seed_named_pat(
        &state.identity,
        "editor@example.com",
        "Editor",
        &["demo"],
    );
    let (reader_pat, reader_id) = common::seed_named_pat(
        &state.identity,
        "reader@example.com",
        "Reader",
        &["demo"],
    );
    state
        .identity
        .admin_set_membership(
            &AuditActor::system_cli(),
            &reader_id,
            "demo",
            MembershipRole::Reader,
            true,
        )
        .expect("set reader role");

    Fixture {
        base: common::start(AppState { ..state }),
        store,
        editor_pat,
        reader_pat,
    }
}

fn project_url(f: &Fixture, tail: &str) -> String {
    format!(
        "{}/api/speclink/v1/projects/demo/{tail}",
        f.base
    )
}

fn request(method: &str, f: &Fixture, pat: &str, tail: &str) -> ureq::Request {
    ureq::request(method, &project_url(f, tail))
        .set("Authorization", &format!("Bearer {pat}"))
        .set("X-Speclink-Api-Version", speclink_protocol::API_VERSION)
        .set("X-Speclink-Repo", "backend")
}

fn get_json(f: &Fixture, pat: &str, tail: &str) -> (Value, Option<String>) {
    let response = request("GET", f, pat, tail).call().expect("GET succeeds");
    let etag = response.header("ETag").map(str::to_string);
    let body = response.into_json::<Value>().expect("JSON body");
    (body, etag)
}

fn put_config(
    f: &Fixture,
    pat: &str,
    content: &str,
    expected_revision: u64,
) -> Result<ureq::Response, ureq::Error> {
    request("PUT", f, pat, "config").send_json(json!({
        "content": content,
        "expectedRevision": expected_revision,
    }))
}

fn protocol_error(result: Result<ureq::Response, ureq::Error>) -> (u16, ErrorResponse) {
    match result {
        Ok(response) => panic!("expected protocol error, got {}", response.status()),
        Err(ureq::Error::Status(status, response)) => {
            let body = response.into_string().unwrap_or_default();
            let error = serde_json::from_str(&body)
                .unwrap_or_else(|_| panic!("expected ErrorResponse, got {body:?}"));
            (status, error)
        }
        Err(error) => panic!("transport error: {error}"),
    }
}

fn stored_policy(f: &Fixture) -> (String, u64) {
    let document = f.store.doc("demo", "backend", "config.yaml").expect("policy exists");
    (document.content, document.version)
}

#[test]
fn config_read_returns_content_revision_and_same_etag_to_both_roles() {
    let f = fixture();
    for pat in [&f.editor_pat, &f.reader_pat] {
        let (config, etag) = get_json(&f, pat, "config");
        assert_eq!(config["schema"], "spec-driven");
        assert_eq!(config["content"], INITIAL);
        let revision = config["revision"].as_u64().expect("numeric revision");
        let expected_etag = format!("\"{revision}\"");
        assert_eq!(
            etag.as_deref(),
            Some(expected_etag.as_str()),
            "revision equals ETag",
        );
    }
}

#[test]
fn put_advances_revision_and_stale_expected_revision_has_no_side_effect() {
    let f = fixture();
    let (before, _) = get_json(&f, &f.editor_pat, "config");
    let revision = before["revision"].as_u64().expect("revision");

    let winner = put_config(&f, &f.editor_pat, WINNER, revision).expect("winner succeeds");
    let winner_body = winner.into_json::<Value>().expect("winner JSON");
    let next = winner_body["revision"].as_u64().expect("new revision");
    assert!(next > revision, "a successful write advances revision");
    let (after, etag) = get_json(&f, &f.editor_pat, "config");
    assert_eq!(after["content"], WINNER);
    assert_eq!(after["revision"], next);
    let expected_etag = format!("\"{next}\"");
    assert_eq!(etag.as_deref(), Some(expected_etag.as_str()));

    let (status, error) = protocol_error(put_config(
        &f,
        &f.editor_pat,
        "schema: spec-driven\nlocale: ja\n",
        revision,
    ));
    assert_eq!(status, 409);
    assert_eq!(error.reason, ErrorReason::RevisionConflict);
    assert_eq!(stored_policy(&f), (WINNER.to_string(), next));
}

#[test]
fn invalid_yaml_and_missing_expected_revision_are_rejected_without_writes() {
    let f = fixture();
    let (before, _) = get_json(&f, &f.editor_pat, "config");
    let revision = before["revision"].as_u64().expect("revision");

    let (status, error) = protocol_error(put_config(
        &f,
        &f.editor_pat,
        "schema: [unterminated",
        revision,
    ));
    assert_eq!(status, 422);
    assert_eq!(error.reason, ErrorReason::InvalidConfig);
    assert!(!error.message.is_empty(), "the parse error is explained");
    assert_eq!(stored_policy(&f), (INITIAL.to_string(), revision));

    let missing = request("PUT", &f, &f.editor_pat, "config")
        .send_json(json!({ "content": WINNER }))
        .expect_err("expectedRevision is mandatory");
    let status = match missing {
        ureq::Error::Status(status, _) => status,
        other => panic!("unexpected transport error: {other}"),
    };
    assert!((400..500).contains(&status), "missing CAS input is rejected");
    assert_eq!(stored_policy(&f), (INITIAL.to_string(), revision));
}

#[test]
fn invalid_content_wins_over_a_stale_expected_revision() {
    // Spec workflow-config「Server 的整份寫入經同一個命令」：內容無法解析與預期版本
    // 不符同時成立時回 invalid_config。
    let f = fixture();
    let (before, _) = get_json(&f, &f.editor_pat, "config");
    let revision = before["revision"].as_u64().expect("revision");

    let (status, error) = protocol_error(put_config(
        &f,
        &f.editor_pat,
        "schema: [unterminated",
        revision + 7,
    ));
    assert_eq!(status, 422);
    assert_eq!(error.reason, ErrorReason::InvalidConfig);
    assert_eq!(stored_policy(&f), (INITIAL.to_string(), revision));
}

#[test]
fn a_write_of_the_same_content_keeps_the_revision() {
    // workflow-config-commands D7：內容沒有變動的寫入不提交，回應的版本等於寫入前的版本。
    let f = fixture();
    let (before, _) = get_json(&f, &f.editor_pat, "config");
    let revision = before["revision"].as_u64().expect("revision");

    let same = put_config(&f, &f.editor_pat, INITIAL, revision).expect("the write succeeds");
    let etag = same.header("ETag").map(str::to_string);
    let body = same.into_json::<Value>().expect("JSON body");
    assert_eq!(body["revision"], revision, "nothing was committed");
    assert_eq!(etag, Some(format!("\"{revision}\"")));
    assert_eq!(stored_policy(&f), (INITIAL.to_string(), revision));

    // 版本沒有前進，所以同一個預期版本還能再寫一次。
    let winner = put_config(&f, &f.editor_pat, WINNER, revision).expect("a real change still lands");
    let next = winner.into_json::<Value>().expect("JSON body")["revision"].as_u64().expect("revision");
    assert!(next > revision);
    assert_eq!(stored_policy(&f), (WINNER.to_string(), next));
}

#[test]
fn expected_revision_is_the_scope_revision_not_the_document_revision() {
    // 線上協定不變：預期版本是整個 scope 的版本。別的文件在流程設定之後寫入時，
    // 流程設定這份文件自己的版本落後於 scope 版本——用 scope 版本寫入仍要成功，
    // 用文件自己的舊版本則是衝突。
    let f = fixture();
    let (_, document_revision) = stored_policy(&f);
    f.store.put("demo", "backend", &[("LANGUAGE.md", "# Vocabulary\n")]);
    let (config, _) = get_json(&f, &f.editor_pat, "config");
    let scope_revision = config["revision"].as_u64().expect("revision");
    assert!(scope_revision > document_revision, "the scope moved past the config document");

    let (status, error) =
        protocol_error(put_config(&f, &f.editor_pat, WINNER, document_revision));
    assert_eq!(status, 409);
    assert_eq!(error.reason, ErrorReason::RevisionConflict);
    assert!(
        error.message.contains(&format!(
            "expected scope revision {document_revision}, actual {scope_revision}"
        )),
        "{}",
        error.message
    );

    let ok = put_config(&f, &f.editor_pat, WINNER, scope_revision).expect("the scope revision is accepted");
    let next = ok.into_json::<Value>().expect("JSON body")["revision"].as_u64().expect("revision");
    assert!(next > scope_revision);
    assert_eq!(stored_policy(&f), (WINNER.to_string(), next));
}

#[test]
fn a_config_write_that_lands_after_the_revision_check_is_a_conflict() {
    // 兩個寫入帶同一個預期版本：後到的那個通過版本比對之後、讀取流程設定之前，
    // 先到的那個提交了。後到的不得讀到新內容再覆寫——要回 409，先到的內容留著。
    let inner = common::TestStore::memory();
    let revision = inner.put("demo", "backend", &[("config.yaml", INITIAL)]);
    let racing = common::Racing::after_the_first_read(&inner, move |store| {
        store.put("demo", "backend", &[("config.yaml", WINNER)]);
    });
    let state = common::state_with(racing.shared());
    let (editor_pat, _) =
        common::seed_named_pat(&state.identity, "editor@example.com", "Editor", &["demo"]);
    let f = Fixture { base: common::start(state), store: inner, editor_pat, reader_pat: String::new() };

    let (status, error) = protocol_error(put_config(
        &f,
        &f.editor_pat,
        "schema: spec-driven\nlocale: ja\n",
        revision,
    ));

    assert_eq!(status, 409);
    assert_eq!(error.reason, ErrorReason::RevisionConflict);
    assert_eq!(stored_policy(&f).0, WINNER, "the first writer's content stands");
}

#[test]
fn invalid_locale_value_is_rejected_without_writes() {
    // Spec scenario 非法 locale 值不落盤（workflow-config-locale-validation）：
    // 可解析但 locale 值域外的文件不得落盤，沿用 invalid_config 家族。
    let f = fixture();
    let (before, _) = get_json(&f, &f.editor_pat, "config");
    let revision = before["revision"].as_u64().expect("revision");

    let (status, error) = protocol_error(put_config(
        &f,
        &f.editor_pat,
        "schema: spec-driven\nlocale: 繁體中文\n",
        revision,
    ));
    assert_eq!(status, 422);
    assert_eq!(error.reason, ErrorReason::InvalidConfig, "existing reason family, no new wire shape");
    for needle in ["locale", "tw", "ja", "en"] {
        assert!(
            error.message.contains(needle),
            "message names the field and codes ({needle}): {}",
            error.message
        );
    }
    assert_eq!(stored_policy(&f), (INITIAL.to_string(), revision), "nothing lands");

    let (status, error) = protocol_error(put_config(
        &f,
        &f.editor_pat,
        "schema: spec-driven\nspec_locale: zh-Hant\n",
        revision,
    ));
    assert_eq!(status, 422);
    assert_eq!(error.reason, ErrorReason::InvalidConfig);
    assert!(error.message.contains("auto"), "spec_locale codes include auto: {}", error.message);
    assert_eq!(stored_policy(&f), (INITIAL.to_string(), revision));

    // 合法代碼（WINNER 為 locale: tw）照常成功並前進 revision。
    let ok = put_config(&f, &f.editor_pat, WINNER, revision).expect("valid codes succeed");
    let body = ok.into_json::<Value>().expect("JSON body");
    assert!(body["revision"].as_u64().expect("new revision") > revision);
}

#[test]
fn invalid_conversation_value_is_rejected_without_writes() {
    // Spec scenario 非法的對話用語值不落盤：沿用 invalid_config 的 envelope，訊息點名
    // 欄位與合法值；值域檢查先於版本比對，和壞 YAML 一樣。
    let f = fixture();
    let (before, _) = get_json(&f, &f.editor_pat, "config");
    let revision = before["revision"].as_u64().expect("revision");

    for expected in [revision, revision + 7] {
        let (status, error) = protocol_error(put_config(
            &f,
            &f.editor_pat,
            "schema: spec-driven\nconversation: casual\n",
            expected,
        ));
        assert_eq!(status, 422, "expected revision {expected}");
        assert_eq!(error.reason, ErrorReason::InvalidConfig, "existing reason family, no new wire shape");
        assert_eq!(
            error.message, "Value for 'conversation' must be one of plain, technical (got 'casual')",
            "expected revision {expected}"
        );
        assert_eq!(stored_policy(&f), (INITIAL.to_string(), revision), "nothing lands");
    }
}

#[test]
fn an_unchanged_out_of_set_value_does_not_block_a_write() {
    // Spec scenario 未變動的值域外值不擋寫入：值域檢查只及於與 store 現行內容不同的政策
    // 值，locale 同一條規則；改成另一個值域外的值照樣被拒，而且仍先於版本比對。
    let f = fixture();
    let held = "schema: spec-driven\nlocale: 繁體中文\nconversation: casual\n";
    f.store.put("demo", "backend", &[("config.yaml", held)]);
    let (before, _) = get_json(&f, &f.editor_pat, "config");
    let revision = before["revision"].as_u64().expect("revision");

    let kept = "schema: spec-driven\nlocale: 繁體中文\ntdd: true\nconversation: casual\n";
    let ok = put_config(&f, &f.editor_pat, kept, revision).expect("the unchanged values are not checked");
    let next = ok.into_json::<Value>().expect("JSON body")["revision"].as_u64().expect("new revision");
    assert!(next > revision);
    let (after, _) = get_json(&f, &f.editor_pat, "config");
    assert_eq!(after["content"], kept);

    for (content, message) in [
        (
            "schema: spec-driven\nlocale: 繁體中文\ntdd: true\nconversation: chatty\n",
            "Value for 'conversation' must be one of plain, technical (got 'chatty')",
        ),
        (
            "schema: spec-driven\nlocale: zh\ntdd: true\nconversation: casual\n",
            "Value for 'locale' must be one of tw, ja, en (got 'zh')",
        ),
    ] {
        for expected in [next, next + 7] {
            let (status, error) = protocol_error(put_config(&f, &f.editor_pat, content, expected));
            assert_eq!(status, 422, "expected revision {expected}");
            assert_eq!(error.reason, ErrorReason::InvalidConfig);
            assert_eq!(error.message, message, "expected revision {expected}");
            let (now, _) = get_json(&f, &f.editor_pat, "config");
            assert_eq!((now["content"].as_str(), now["revision"].as_u64()), (Some(kept), Some(next)), "nothing lands");
        }
    }
}

#[test]
fn valid_conversation_value_lands_with_a_new_revision() {
    // Spec scenario 合法的對話用語值照常寫入。
    let f = fixture();
    let (before, _) = get_json(&f, &f.editor_pat, "config");
    let revision = before["revision"].as_u64().expect("revision");
    let content = "schema: spec-driven\nlocale: en\nconversation: technical\n";

    let ok = put_config(&f, &f.editor_pat, content, revision).expect("a valid value lands");
    let next = ok.into_json::<Value>().expect("JSON body")["revision"].as_u64().expect("new revision");
    assert!(next > revision);
    let (after, _) = get_json(&f, &f.editor_pat, "config");
    assert_eq!(after["content"], content);
}

#[test]
fn conversation_writes_follow_roles_revisions_and_authentication() {
    // Spec scenario 對話用語寫入的權限與連線狀況。
    let f = fixture();
    let (before, _) = get_json(&f, &f.editor_pat, "config");
    let revision = before["revision"].as_u64().expect("revision");
    let content = "schema: spec-driven\nlocale: en\nconversation: technical\n";

    let (status, error) = protocol_error(put_config(&f, &f.reader_pat, content, revision));
    assert_eq!(status, 403);
    assert_eq!(error.reason, ErrorReason::PermissionDenied);
    assert_eq!(stored_policy(&f), (INITIAL.to_string(), revision), "a reader does not touch the document");

    let (status, error) = protocol_error(put_config(&f, &f.editor_pat, content, revision + 7));
    assert_eq!(status, 409);
    assert_eq!(error.reason, ErrorReason::RevisionConflict);
    assert_eq!(stored_policy(&f), (INITIAL.to_string(), revision), "a stale revision leaves it unchanged");

    let (status, _) = protocol_error(put_config(&f, "spk_not_a_real_token", content, revision));
    assert_eq!(status, 401, "an invalid token gets the existing authentication error");
    assert_eq!(stored_policy(&f), (INITIAL.to_string(), revision), "nothing lands");
}

#[test]
fn review_block_typo_is_rejected_without_writes() {
    // Spec scenario remote 寫入以同一解析拒收（review-rules-config）：review 底下的
    // 未知子鍵 critcal 由同一引擎解析擋下，文件與 revision 皆不變。
    let f = fixture();
    let (before, _) = get_json(&f, &f.editor_pat, "config");
    let revision = before["revision"].as_u64().expect("revision");

    let (status, error) = protocol_error(put_config(
        &f,
        &f.editor_pat,
        "schema: spec-driven\nreview:\n  critcal:\n    - x\n",
        revision,
    ));
    assert_eq!(status, 422);
    assert_eq!(error.reason, ErrorReason::InvalidConfig);
    assert!(error.message.contains("critcal"), "message names the key: {}", error.message);
    assert_eq!(stored_policy(&f), (INITIAL.to_string(), revision), "nothing lands");
}

#[test]
fn subagent_model_block_typo_is_rejected_without_writes() {
    // Spec scenario remote 寫入以同一解析拒收（station-subagent-model）：subagent_model
    // 底下的未知子鍵 reveiw 由同一引擎解析擋下，文件與 revision 皆不變。
    let f = fixture();
    let (before, _) = get_json(&f, &f.editor_pat, "config");
    let revision = before["revision"].as_u64().expect("revision");

    let (status, error) = protocol_error(put_config(
        &f,
        &f.editor_pat,
        "schema: spec-driven\nsubagent_model:\n  reveiw:\n    claude: opus\n",
        revision,
    ));
    assert_eq!(status, 422);
    assert_eq!(error.reason, ErrorReason::InvalidConfig);
    assert!(error.message.contains("reveiw"), "message names the key: {}", error.message);
    assert_eq!(stored_policy(&f), (INITIAL.to_string(), revision), "nothing lands");
}

#[test]
fn reader_write_is_forbidden_and_binding_capability_follows_role() {
    let f = fixture();
    let (config, _) = get_json(&f, &f.reader_pat, "config");
    let revision = config["revision"].as_u64().expect("revision");

    let (status, error) = protocol_error(put_config(&f, &f.reader_pat, WINNER, revision));
    assert_eq!(status, 403);
    assert_eq!(error.reason, ErrorReason::PermissionDenied);
    assert_eq!(stored_policy(&f), (INITIAL.to_string(), revision));

    let (editor_binding, _) = get_json(&f, &f.editor_pat, "binding");
    let (reader_binding, _) = get_json(&f, &f.reader_pat, "binding");
    assert_eq!(editor_binding["capabilities"]["policyWrite"], true);
    assert_eq!(reader_binding["capabilities"]["policyWrite"], false);
}
