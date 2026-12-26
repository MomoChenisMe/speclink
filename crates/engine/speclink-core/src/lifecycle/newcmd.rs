//! `new change` and `new artifact`.

use crate::capname::{self, Source};
use crate::command::{CommandError, ErrorCode, InvalidContent};
use crate::model::{self, Change};
use crate::schema::Schema;
use crate::store::Store;
use crate::util;
use anyhow::{bail, Result};
use std::path::PathBuf;

/// Who creates a change or a discussion: the display identity the Host
/// resolved (written as `created_by`) and the caller's stable identifier when
/// the entry point has one — the host kit (written as `created_by_id`). A
/// missing value writes no line; both missing is an anonymous creation.
#[derive(Debug, Clone, Copy, Default)]
pub struct Creator<'a> {
    pub name: Option<&'a str>,
    pub id: Option<&'a str>,
}

/// Create a new change with its metadata document, stamped with `creator`.
/// `fields` are the free fields the change starts with: they are part of the
/// one document written here, and a field outside the rules creates nothing.
#[allow(clippy::too_many_arguments)]
pub fn new_change(
    store: &dyn Store,
    name: &str,
    _description: Option<&str>,
    schema: &str,
    agent: Option<&str>,
    from_discussion: Option<&str>,
    creator: Creator<'_>,
    fields: &crate::fields::Fields,
) -> Result<PathBuf> {
    check_change_name(name).map_err(anyhow::Error::msg)?;
    if store.change_exists(name) {
        bail!("Change '{name}' already exists.");
    }
    crate::fields::check(fields)?;
    let created = util::now_rfc3339();
    let mut meta = format!("schema: {schema}\ncreated: {created}\n");
    if let Some(name) = creator.name {
        meta.push_str(&format!("created_by: {name}\n"));
    }
    if let Some(id) = creator.id {
        meta.push_str(&format!("created_by_id: {}\n", util::yaml_roundtrip_scalar(id)));
    }
    if let Some(agent) = agent {
        meta.push_str(&format!("created_with: {agent}\n"));
    }
    if let Some(slug) = from_discussion {
        meta.push_str(&format!("from_discussion: {slug}\n"));
    }
    meta.push_str(&crate::fields::block_text(fields));
    store.create_change(name, &meta)
}

/// The failure of `new artifact spec` with no capability.
const CAPABILITY_REQUIRED: &str = "Capability name is required for spec type. Usage: speclink new artifact spec <capability> --change <name>";

/// The failure of `new artifact` with a type that does not exist.
pub(crate) fn unknown_type(kind: &str) -> CommandError {
    CommandError::new(
        ErrorCode::InvalidArgv,
        format!("Unknown artifact type '{kind}'. Valid types: proposal, design, tasks, spec"),
    )
}

/// Resolve the artifact type token to (artifact_id, relative_output_path).
pub fn resolve_output(kind: &str, capability: Option<&str>) -> Result<(String, String)> {
    match kind {
        "proposal" => Ok(("proposal".into(), "proposal.md".into())),
        "design" => Ok(("design".into(), "design.md".into())),
        "tasks" => Ok(("tasks".into(), "tasks.md".into())),
        "spec" => {
            let cap = capability.ok_or_else(|| anyhow::anyhow!(CAPABILITY_REQUIRED))?;
            Ok(("specs".into(), format!("specs/{cap}/spec.md")))
        }
        other => Err(unknown_type(other).into()),
    }
}

/// Create (write) an artifact for a change. `new_capability` is the `--new`
/// confirmation: a spec whose capability the canonical specs do not carry is
/// refused unless it is set (capability-naming-guard 主閘). `schema` is the
/// change's resolved schema; `None` (it did not resolve) keeps the best-effort
/// path — the artifact is written with an empty template (frozen behavior).
pub fn new_artifact(
    store: &dyn Store,
    change: &Change,
    schema: Option<&Schema>,
    kind: &str,
    capability: Option<&str>,
    content: Option<&str>,
    force: bool,
    new_capability: bool,
) -> Result<(String, PathBuf)> {
    // Fail-closed gate: corrupt metadata must not be read as the default
    // schema and produce an artifact from its templates.
    crate::model::require_valid_meta(store, change)?;
    let (artifact_id, rel) = resolve_output(kind, capability)?;
    // 沒有 specs 的 schema 不收 delta（change-schema-verb design D6）：在命名主閘之前，
    // 讓訊息指向切換，而不是指向 capability 名稱。
    if let Some(schema) = schema.filter(|s| artifact_id == "specs" && !s.has_specs()) {
        return Err(crate::command::Refusal(format!(
            "change '{}' uses schema '{}', which has no specs — switch it first: \
             speclink change schema {} spec-driven",
            change.name, schema.name, change.name
        ))
        .into());
    }
    // 命名主閘（capability-naming-guard design D1/D2）：路徑解析後、任何寫入
    // 前，正典未收錄的 spec capability 未經 --new 顯性宣告即拒絕。閘門條件是
    // 二元事實（正典有無收錄）；近似名只進建議、不進判斷。兩側判定都走清單
    // 逐字比對、不走檔案系統存在性——大小寫不敏感的 fs 會讓 `Auth` 冒充
    // `auth` 靜默放行。本 change 已有同名 delta（曾以 --new 宣告過）時重寫
    // 放行，交給下游既有的覆寫保護。
    if artifact_id == "specs" && !new_capability {
        let cap = capability.expect("resolve_output guarantees a capability for specs");
        let in_canon = store.list_canonical_capabilities().iter().any(|c| c == cap);
        let declared = store.delta_capabilities(&change.name).iter().any(|c| c == cap);
        if !in_canon && !declared {
            return Err(crate::command::Refusal(naming_gate_message(store, cap)).into());
        }
    }
    if store.artifact_exists(&change.name, &rel) && !force {
        // The display path is joined component-by-component so the native
        // separator is used throughout (matches the created file's path).
        let out_path = rel.split('/').fold(change.dir.clone(), |p, c| p.join(c));
        bail!("Artifact already exists: {}. Use --force to overwrite", out_path.to_string_lossy());
    }

    let body = match content {
        Some(c) => c.to_string(),
        // Template from the schema; a missing template file (or an artifact the schema doesn't
        // define) yields an empty file (frozen behavior).
        None => schema
            .and_then(|s| s.artifact(&artifact_id))
            .and_then(|a| a.template.clone())
            .unwrap_or_default(),
    };

    // Validate supplied content structurally (only when content is provided).
    if content.is_some() {
        validate_artifact_content(&artifact_id, &rel, &body)?;
    }

    // Engine-produced tasks carry stable IDs on every task line (spec task-identity).
    let body = if artifact_id == "tasks" { crate::tasks::stamp_all(&body) } else { body };

    let out_path = store.write_artifact(&change.name, &rel, &body)?;
    Ok((artifact_id, out_path))
}

/// Caller-supplied content gate; failures carry the [`InvalidContent`] marker
/// so every entry point classifies them `invalid_argv`.
fn validate_artifact_content(artifact_id: &str, rel: &str, body: &str) -> Result<()> {
    match artifact_id {
        "proposal" => {
            let ok = ["## Why", "## Problem", "## Summary"]
                .iter()
                .any(|h| body.lines().any(|l| l.trim_end() == *h || l.trim_start().starts_with(&format!("{h} "))));
            if !ok {
                bail!(InvalidContent("Proposal must contain a ## Why, ## Problem, or ## Summary section".into()));
            }
        }
        "design" => {
            if !body.contains("## Context") {
                bail!(InvalidContent("Design must contain a ## Context section".into()));
            }
        }
        "tasks" => {
            // At least one INCOMPLETE checkbox is required.
            let ok = body
                .lines()
                .any(|l| l.trim_start().starts_with("- [ ] "));
            if !ok {
                bail!(InvalidContent("Tasks must contain at least one checkbox (- [ ])".into()));
            }
        }
        "specs" => {
            let _ = rel;
            if !model::has_delta_operation(body) {
                bail!(InvalidContent("Delta spec parse error: Invalid format: Delta spec must contain at least one operation (ADDED, MODIFIED, REMOVED, or RENAMED)".into()));
            }
        }
        _ => {}
    }
    Ok(())
}

/// 主閘拒絕訊息：近似建議（至多三筆，各附來源標注與 Purpose 首行）＋兩條
/// 指引。無近似時略去清單，指引恆在。與候選完全同名的 in-flight delta 不算
/// 「相似名」——「沿用其確切名稱」的指引對它是死路（名字已經一樣），改以
/// 獨立句點名該 change 並指路 --new。
fn naming_gate_message(store: &dyn Store, cap: &str) -> String {
    let suggestions = capname::suggest(cap, &capname::suggestion_pool(store));
    let mut msg = format!("Capability '{cap}' is not in the canonical specs.\n");
    let (same_name, similar): (Vec<_>, Vec<_>) =
        suggestions.into_iter().partition(|k| k.name == cap);
    if let Some(k) = same_name.first() {
        if let Source::InFlight(other) = &k.source {
            msg.push_str(&format!(
                "It is already opened by in-flight change '{other}' — the same capability \
keeps this exact name; re-run with --new to add this change's delta for it.\n"
            ));
        }
    }
    if !similar.is_empty() {
        msg.push_str(&capname::suggestion_block(&similar));
    }
    msg.push_str(
        "To modify an existing capability, reuse its exact name.\n\
If this really is a new capability, re-run with --new.",
    );
    msg
}

/// The name check of `new change`, for every verb that takes a change name
/// that may not exist yet: `Err` is the message for a name that is not kebab-case.
pub(crate) fn check_change_name(name: &str) -> Result<(), String> {
    if is_kebab_case(name) {
        Ok(())
    } else {
        Err(format!("Invalid change name '{name}'. Must be kebab-case (e.g., 'add-feature')."))
    }
}

/// Whether a change name is valid kebab-case (lowercase alphanumerics with single hyphens).
fn is_kebab_case(s: &str) -> bool {
    !s.is_empty()
        && !s.starts_with('-')
        && !s.ends_with('-')
        && !s.contains("--")
        && s.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

/// Convenience: find or error for an active change by name.
pub fn require_change(store: &dyn Store, name: &str) -> Result<Change> {
    model::find_change(store, name).ok_or_else(|| anyhow::anyhow!("Change '{name}' not found."))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::teststore::TestStore;

    // --- ExecutionContext 由 Host 解析且不可覆寫：new change 收明確 actor ---

    #[test]
    fn new_change_stamps_the_injected_actor_only() {
        let store = TestStore::default();
        new_change(&store, "with-actor", None, "spec-driven", None, None, Creator { name: Some("Alice <a@example.com>"), id: None }, &Default::default())
            .expect("new change succeeds");
        assert!(
            store.meta("with-actor").contains("created_by: Alice <a@example.com>\n"),
            "created_by is the injected actor, meta: {}",
            store.meta("with-actor")
        );
    }

    #[test]
    fn new_change_writes_created_as_an_offset_stamp() {
        // spec「新變更寫入時戳」：created 為帶偏移量、秒精度的 RFC 3339。
        let store = TestStore::default();
        new_change(&store, "stamped", None, "spec-driven", None, None, Creator::default(), &Default::default())
            .expect("new change succeeds");
        let meta = store.meta("stamped");
        let created = util::offset_stamp_line(&meta, "created");
        let parsed = model::ChangeMeta::from_text(Some(&meta)).expect("meta parses");
        assert_eq!(parsed.created.as_deref(), Some(&created[..10]), "outputs keep the date part");
    }

    #[test]
    fn new_change_writes_the_creator_identifier_after_created_by() {
        // spec change-lifecycle「建立變更時記下建立者的識別」。
        let store = TestStore::default();
        new_change(&store, "keyed", None, "spec-driven", None, None, Creator { name: Some("Ann"), id: Some("u_1") }, &Default::default())
            .expect("new change succeeds");
        assert!(store.meta("keyed").contains("created_by: Ann\ncreated_by_id: u_1\n"), "{}", store.meta("keyed"));
        // No identifier, no line; created_by is written as before.
        new_change(&store, "plain", None, "spec-driven", None, None, Creator { name: Some("Ann"), id: None }, &Default::default())
            .expect("new change succeeds");
        assert!(store.meta("plain").contains("created_by: Ann\n"), "{}", store.meta("plain"));
        assert!(!store.meta("plain").contains("created_by_id"), "{}", store.meta("plain"));
    }

    #[test]
    fn a_creator_identifier_yaml_gives_a_meaning_reads_back_the_same() {
        let store = TestStore::default();
        let cases = [
            ("colon", "auth0|abc:123"),
            ("quote", "say \"hi\""),
            ("digits", "12345"),
            // change-and-discussion-list-fields D11：YAML 會讀成別種值的字。
            ("null-id", "null"),
            ("tilde-id", "~"),
            ("true-id", "true"),
            ("number-id", "123"),
        ];
        for (name, id) in cases {
            new_change(&store, name, None, "spec-driven", None, None, Creator { name: None, id: Some(id) }, &Default::default())
                .expect("new change succeeds");
            let meta = model::ChangeMeta::from_text(Some(&store.meta(name))).expect("meta parses");
            assert_eq!(meta.created_by_id.as_deref(), Some(id), "{}", store.meta(name));
        }
        assert!(store.meta("null-id").contains("created_by_id: \"null\"\n"), "{}", store.meta("null-id"));
    }

    #[test]
    fn new_change_without_actor_stamps_no_created_by() {
        // 無身分：沿用現行無章行為（同今日無 git／未設 user.name）。
        let store = TestStore::default();
        new_change(&store, "anon", None, "spec-driven", None, None, Creator::default(), &Default::default())
            .expect("new change succeeds");
        assert!(
            !store.meta("anon").contains("created_by:"),
            "anonymous stays unstamped, meta: {}",
            store.meta("anon")
        );
    }

    // --- capability 命名主閘（capability-naming-guard「建立點主閘」）---

    /// 一份合法的 delta 內容（含操作區塊與合格 Purpose——新 capability 的
    /// Purpose 早檢查在 validate，這裡只需通過格式驗證）。
    const DELTA: &str = "## Purpose\n\n測試用。\n\n## ADDED Requirements\n\n### Requirement: R1\n\nIt SHALL work.\n";
    const CANON_AUTH: &str = "# auth Specification\n\n## Purpose\n\nAuth session lifecycle.\n第二行不入建議。\n\n## Requirements\n";

    fn store_with_change(name: &str) -> TestStore {
        TestStore::with_meta(name, "schema: spec-driven\ncreated: 2026-08-20\n")
    }

    fn spec_artifact(
        store: &TestStore,
        change_name: &str,
        cap: &str,
        new_capability: bool,
    ) -> Result<(String, PathBuf)> {
        let change = model::find_change(store, change_name).expect("change resolves");
        new_artifact(
            store,
            &change,
            Some(&crate::schema::spec_driven()),
            "spec",
            Some(cap),
            Some(DELTA),
            false,
            new_capability,
        )
    }

    // --- 沒有 specs 的 schema 拒絕寫 delta（change-schema-verb design D6）---

    #[test]
    fn a_schema_without_specs_refuses_a_delta_and_writes_nothing() {
        // spec Scenario「不改規格變更寫 delta 被拒」：帶內容、--force、--new 都一樣被拒，
        // 而且拒絕在命名主閘之前（auth 不在正典也是同一句）。spec-driven 照常寫入由
        // `gate_passes_a_canonical_capability_unchanged` 釘住。
        let store = TestStore::with_meta("tidy", "schema: no-spec-change\ncreated: 2026-10-01\n");
        let change = model::find_change(&store, "tidy").expect("change resolves");
        let schema = crate::schema::builtin("no-spec-change").expect("built-in");
        for (content, force, new_capability) in
            [(Some(DELTA), false, false), (Some(DELTA), true, false), (None, false, true)]
        {
            let err = new_artifact(&store, &change, Some(&schema), "spec", Some("auth"), content, force, new_capability)
                .expect_err("a schema without specs refuses a delta");
            assert!(err.downcast_ref::<crate::command::Refusal>().is_some(), "a refusal: {err}");
            assert_eq!(
                err.to_string(),
                "change 'tidy' uses schema 'no-spec-change', which has no specs — switch it first: \
                 speclink change schema tidy spec-driven"
            );
        }
        assert_eq!(*store.artifact_writes.borrow(), 0, "zero writes");
        assert!(store.delta_capabilities("tidy").is_empty(), "no specs/ appears");
    }

    #[test]
    fn an_unresolved_schema_keeps_the_best_effort_write() {
        // 解析不到的 schema（None）不套 D6：照舊寫入，沒有範本時是空檔（frozen behavior）。
        let store = TestStore::with_meta("demo", "schema: gone-flow\ncreated: 2026-10-01\n");
        store.canonical.borrow_mut().insert("auth".into(), CANON_AUTH.into());
        let change = model::find_change(&store, "demo").expect("change resolves");
        new_artifact(&store, &change, None, "spec", Some("auth"), Some(DELTA), false, false)
            .expect("an unresolved schema still writes the delta");
        assert_eq!(store.read_artifact("demo", "specs/auth/spec.md").as_deref(), Some(DELTA));
        new_artifact(&store, &change, None, "proposal", None, None, false, false)
            .expect("an unresolved schema still writes the proposal");
        assert_eq!(store.read_artifact("demo", "proposal.md").as_deref(), Some(""), "no template");
    }

    #[test]
    fn gate_refuses_an_unlisted_capability_and_writes_nothing() {
        // spec Scenario「未收錄名稱未帶 --new 遭拒且不落盤」。
        let store = store_with_change("demo");
        store.canonical.borrow_mut().insert("auth".into(), CANON_AUTH.into());
        let err = spec_artifact(&store, "demo", "authentication", false)
            .expect_err("unlisted capability must refuse");
        assert!(
            err.downcast_ref::<crate::command::Refusal>().is_some(),
            "refusal 標記使 runtime 分類為 refused: {err}"
        );
        let msg = err.to_string();
        assert!(msg.contains("auth"), "訊息含近似建議: {msg}");
        assert!(msg.contains("Auth session lifecycle."), "建議附 Purpose 首行: {msg}");
        assert!(!msg.contains("第二行"), "只取 Purpose 首行: {msg}");
        assert!(msg.contains("--new"), "指引指路 --new 重跑: {msg}");
        assert!(msg.contains("exact name"), "指引指路沿用既有名: {msg}");
        assert_eq!(*store.artifact_writes.borrow(), 0, "拒絕不落盤");
        assert!(!store.artifact_exists("demo", "specs/authentication/spec.md"));
    }

    #[test]
    fn gate_passes_a_canonical_capability_unchanged() {
        // spec Scenario「命中正式規格名稱照常放行」：行為與輸出維持現狀。
        let store = store_with_change("demo");
        store.canonical.borrow_mut().insert("auth".into(), CANON_AUTH.into());
        let (artifact_id, path) =
            spec_artifact(&store, "demo", "auth", false).expect("canonical name passes");
        assert_eq!(artifact_id, "specs");
        assert_eq!(path, PathBuf::from("changes/demo/specs/auth/spec.md"));
        assert_eq!(store.read_artifact("demo", "specs/auth/spec.md").as_deref(), Some(DELTA));
    }

    #[test]
    fn gate_passes_with_the_new_confirmation() {
        // spec Scenario「帶 --new 建立新 capability 成功」。
        let store = store_with_change("demo");
        spec_artifact(&store, "demo", "token-rotation", true)
            .expect("--new declares the new capability");
        assert!(store.artifact_exists("demo", "specs/token-rotation/spec.md"));
    }

    #[test]
    fn the_confirmation_does_not_waive_delta_format_validation() {
        // spec Scenario「--new 不豁免 delta 格式驗證」：無操作區塊照拒。
        let store = store_with_change("demo");
        let change = model::find_change(&store, "demo").expect("change resolves");
        let err = new_artifact(
            &store,
            &change,
            Some(&crate::schema::spec_driven()),
            "spec",
            Some("token-rotation"),
            Some("## Purpose\n\n沒有操作區塊。\n"),
            false,
            true,
        )
        .expect_err("format validation still applies");
        assert!(err.to_string().contains("at least one operation"), "既有格式錯誤不變: {err}");
        assert_eq!(*store.artifact_writes.borrow(), 0, "拒絕不落盤");
    }

    #[test]
    fn in_flight_deltas_of_other_changes_appear_in_the_suggestions() {
        // spec Scenario「進行中 change 的 delta 出現在名單」。
        let store = store_with_change("demo");
        store.metas.borrow_mut().insert(
            "add-sso".into(),
            "schema: spec-driven\ncreated: 2026-08-20\n".into(),
        );
        store.put_artifact(
            "add-sso",
            "specs/user-auth/spec.md",
            "## Purpose\n\n使用者驗證。\n\n## ADDED Requirements\n\n### Requirement: R1\n\nIt SHALL work.\n",
        );
        let err = spec_artifact(&store, "demo", "user-authentication", false)
            .expect_err("unlisted capability must refuse");
        let msg = err.to_string();
        assert!(msg.contains("user-auth"), "in-flight delta 進名單: {msg}");
        assert!(msg.contains("add-sso"), "標注來源 change: {msg}");
        assert!(msg.contains("使用者驗證。"), "附 delta 的 Purpose 首行: {msg}");
    }

    #[test]
    fn a_declared_delta_rewrites_without_repeating_the_new_flag() {
        // --new 宣告過一次（本 change 已有同名 delta）後，重寫不再過閘：
        // 未帶 --force 得回既有的 already-exists 錯誤（恢復其可達性），
        // 帶 --force 照現行流程覆寫。
        let store = store_with_change("demo");
        store.put_artifact("demo", "specs/token-rotation/spec.md", DELTA);
        let err = spec_artifact(&store, "demo", "token-rotation", false)
            .expect_err("existing artifact without --force still errors");
        assert!(
            err.to_string().contains("already exists"),
            "回到既有覆寫保護而非主閘: {err}"
        );
        let change = model::find_change(&store, "demo").expect("change resolves");
        new_artifact(
            &store,
            &change,
            Some(&crate::schema::spec_driven()),
            "spec",
            Some("token-rotation"),
            Some(DELTA),
            true,
            false,
        )
        .expect("--force rewrite passes without --new");
    }

    #[test]
    fn a_case_variant_of_a_canonical_name_is_refused_with_the_suggestion() {
        // 收錄與否是正典清單的逐字比對——`Auth` 不等於 `auth`，即使大小寫
        // 不敏感的檔案系統說同一個檔案存在；建議端折疊大小寫，auth 要出現。
        let store = store_with_change("demo");
        store.canonical.borrow_mut().insert("auth".into(), CANON_AUTH.into());
        let err = spec_artifact(&store, "demo", "Auth", false)
            .expect_err("case variant is not the canonical name");
        let msg = err.to_string();
        assert!(msg.contains("'Auth' is not in the canonical specs"), "逐字比對拒絕: {msg}");
        assert!(msg.contains("auth (canonical)"), "折疊後建議正典名: {msg}");
    }

    #[test]
    fn a_same_named_in_flight_delta_gets_the_dedicated_guidance() {
        // 與候選完全同名的 in-flight delta 不是「相似名」——指引沿用確切
        // 名稱對它是死路，訊息改點名該 change 並指路 --new。
        let store = store_with_change("demo");
        store.metas.borrow_mut().insert(
            "add-sso".into(),
            "schema: spec-driven\ncreated: 2026-08-20\n".into(),
        );
        store.put_artifact("add-sso", "specs/user-auth/spec.md", DELTA);
        let err = spec_artifact(&store, "demo", "user-auth", false)
            .expect_err("cross-change same-name still refuses");
        let msg = err.to_string();
        assert!(
            msg.contains("already opened by in-flight change 'add-sso'"),
            "點名開立它的 change: {msg}"
        );
        assert!(msg.contains("--new"), "指路 --new: {msg}");
        assert!(!msg.contains("Similar existing names"), "同名不列進相似清單: {msg}");
    }

    #[test]
    fn a_gate_refusal_without_near_names_keeps_the_guidance() {
        // spec Scenario「無近似名仍拒絕」：只少建議清單，兩條指引仍在。
        let store = store_with_change("demo");
        store.canonical.borrow_mut().insert("auth".into(), CANON_AUTH.into());
        let err = spec_artifact(&store, "demo", "zzz-unrelated", false)
            .expect_err("no similarity still refuses");
        let msg = err.to_string();
        assert!(!msg.contains("auth"), "無近似不列建議: {msg}");
        assert!(msg.contains("--new") && msg.contains("exact name"), "兩條指引仍在: {msg}");
    }

    // --- 整份寫回（skills-verbs-first-wave 1.2）：`new artifact --force` 何時被拒 ---

    const STARTED_META: &str =
        "schema: spec-driven\ncreated: 2026-11-01\nstarted_at: 2026-11-02T09:00:00+08:00\n";

    fn force_write(store: &TestStore, kind: &str, cap: Option<&str>, body: &str) -> Result<(String, PathBuf)> {
        let change = model::find_change(store, "demo").expect("change resolves");
        new_artifact(store, &change, Some(&crate::schema::spec_driven()), kind, cap, Some(body), true, false)
    }

    #[test]
    fn force_write_back_replaces_an_existing_proposal_and_design() {
        let store = store_with_change("demo");
        store.put_artifact("demo", "proposal.md", "## Why\n\nold.\n");
        store.put_artifact("demo", "design.md", "## Context\n\nold.\n");
        force_write(&store, "proposal", None, "## Why\n\nnew.\n").expect("proposal write-back succeeds");
        force_write(&store, "design", None, "## Context\n\nnew.\n").expect("design write-back succeeds");
        assert_eq!(store.read_artifact("demo", "proposal.md").as_deref(), Some("## Why\n\nnew.\n"));
        assert_eq!(store.read_artifact("demo", "design.md").as_deref(), Some("## Context\n\nnew.\n"));
    }

    #[test]
    fn force_write_back_keeps_checked_task_lines_and_their_ids() {
        let store = TestStore::with_meta("demo", STARTED_META);
        let done = "- [x] 1.1 done <!-- speclink-task:tsk_01AAAAAAAAAAAAAAAAAAAAAAAA -->";
        let open = "- [ ] 1.2 open <!-- speclink-task:tsk_01BBBBBBBBBBBBBBBBBBBBBBBB -->";
        store.put_artifact("demo", "tasks.md", &format!("## 1. Work\n\n{done}\n{open}\n"));
        let written = format!("## 1. Work\n\n{done}\n{open}\n- [ ] 1.3 new\n");
        force_write(&store, "tasks", None, &written).expect("a partly checked list writes back");
        let after = store.read_artifact("demo", "tasks.md").expect("tasks written");
        let lines: Vec<&str> = after.lines().collect();
        assert_eq!(lines[2], done, "the checked line and its ID pass through unchanged");
        assert_eq!(lines[3], open, "the open line and its ID pass through unchanged");
        assert!(
            lines[4].starts_with("- [ ] 1.3 new <!-- speclink-task:tsk_"),
            "only the new line gets a fresh ID: {}",
            lines[4]
        );
    }

    #[test]
    fn force_write_back_refuses_a_fully_checked_task_list() {
        let store = TestStore::with_meta("demo", STARTED_META);
        let before = "## 1. Work\n\n- [x] 1.1 done <!-- speclink-task:tsk_01AAAAAAAAAAAAAAAAAAAAAAAA -->\n";
        store.put_artifact("demo", "tasks.md", before);
        let err = force_write(&store, "tasks", None, before).expect_err("a list with no open box is refused");
        assert!(err.downcast_ref::<InvalidContent>().is_some(), "classified as invalid content: {err}");
        assert_eq!(err.to_string(), "Tasks must contain at least one checkbox (- [ ])");
        assert_eq!(store.read_artifact("demo", "tasks.md").as_deref(), Some(before), "nothing written");
    }

    /// workflow-schemas「寫入不檢查標題與段落」：「二級標題不翻譯」只是指引。沒有 Open Questions、
    /// 把 Decisions 寫成中文的設計文件照樣寫入，validate 與 analyze 都不為此回報；既有的 Context 檢查不變。
    #[test]
    fn writing_a_design_does_not_check_open_questions_or_heading_language() {
        let store = store_with_change("demo");
        let schema = crate::schema::spec_driven();
        let change = model::find_change(&store, "demo").expect("change resolves");
        store.put_artifact("demo", "proposal.md", "## Why\n\n示範。\n");
        let design = "## Context\n\n背景。\n\n## 決策\n\n用既有的函式。\n";
        new_artifact(&store, &change, Some(&schema), "design", None, Some(design), false, false)
            .expect("沒有 Open Questions、標題有中文的設計文件照樣寫入");
        assert_eq!(store.read_artifact("demo", "design.md").as_deref(), Some(design));

        let validated = crate::validate::validate_change(&store, &change, &schema, false);
        let analyzed = crate::analyzer::analyze(&store, &change, &schema);
        let messages = validated.errors.iter().chain(&validated.warnings).cloned().chain(
            analyzed.findings.iter().flat_map(|f| [f.summary.clone(), f.recommendation.clone()]),
        );
        for message in messages {
            for banned in ["Open Questions", "English", "translat", "決策"] {
                assert!(!message.contains(banned), "不得為 {banned} 回報: {message}");
            }
        }

        let err = force_write(&store, "design", None, "## 背景\n\n沒有 Context。\n")
            .expect_err("既有的 Context 檢查不變");
        assert_eq!(err.to_string(), "Design must contain a ## Context section");
    }

    #[test]
    fn force_write_back_replaces_a_delta_of_a_started_change() {
        let store = TestStore::with_meta("demo", STARTED_META);
        store.canonical.borrow_mut().insert("auth".into(), CANON_AUTH.into());
        store.put_artifact("demo", "specs/auth/spec.md", DELTA);
        let revised = format!("{DELTA}\n### Requirement: R2\n\nIt SHALL also work.\n");
        force_write(&store, "spec", Some("auth"), &revised).expect("a started change's delta writes back");
        assert_eq!(store.read_artifact("demo", "specs/auth/spec.md").as_deref(), Some(revised.as_str()));
    }
}
