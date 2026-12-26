//! 共用蓋章守門的分界測試（design D2：改一處兩站同時生效）——站別 wiring
//! 與五欄寫入由底下的 `review`／`verify` 子模組覆蓋。
use super::*;
use crate::teststore::TestStore;

const META: &str = "schema: spec-driven\ncreated: 2026-07-01\n";
const REPO: &[(&str, &str)] = &[("crates/a/src/lib.rs", "fn a() {}\n")];

/// 一份 meta 上某站的章的凍結度：沒有工單時的 [`status`]，再問 [`StationStatus::freshness`]
/// （讀得到工作樹）。這個檔的凍結度測試都從 meta 出發。
fn freshness(
    st: &Station,
    meta: &ChangeMeta,
    counts: &crate::tasks::Counts,
    read_file: &ScopeReadFn<'_>,
) -> Freshness {
    status(st, meta, None).freshness(counts, Some(read_file))
}

/// repo 檔案讀取替身：固定 (path, content) 表（讀檔閉包吃位元組）。
fn files<'a>(map: &'a [(&'a str, &'a str)]) -> impl Fn(&str) -> Option<Vec<u8>> + 'a {
    move |p: &str| map.iter().find(|(k, _)| *k == p).map(|(_, v)| v.as_bytes().to_vec())
}

fn store_with_round(round: &str) -> TestStore {
    let store = TestStore::with_meta("demo", META);
    store.put_artifact("demo", "tasks.md", "- [x] 1 a\n");
    add_round(&VERIFY, &store, "demo", round).expect("round recorded");
    store
}

fn stamp_demo(store: &TestStore, accept: bool) -> Result<()> {
    let files =
        |p: &str| REPO.iter().find(|(k, _)| *k == p).map(|(_, v)| v.as_bytes().to_vec());
    let present = |p: &str| REPO.iter().any(|(k, _)| *k == p);
    stamp(&VERIFY, store, "demo", accept, None, None, None, &files, &present)
}

#[test]
fn round_to_json_is_the_one_wire_shape_for_cli_and_desktop() {
    // CLI `--json` 的 `rounds` 項與桌面工單分頁（drawer-quality-ticket-tab D1）共用
    // 這一份序列化：欄位 camelCase、legacy 輪的 phase／patchHash 為明確 null。
    let text = format!(
        "# Review — demo\n\n## Round 1\n\n**Scope**: src/a.rs\n\n- [WARNING] src/a.rs — old style\n\n\
         ## Round 2\n\n**Phase**: validation\n**Patch**: sha256:{}\n**Scope**: src/a.rs, src/b.rs\n\n\
         - [SUGGESTION] src/b.rs — nit (accepted)\n",
        "b".repeat(64)
    );
    let ticket = parse_ticket(&REVIEW, &text).expect("two rounds parse");
    assert_eq!(
        ticket.rounds[0].to_json(),
        serde_json::json!({
            "index": 1,
            "phase": null,
            "patchHash": null,
            "rules": null,
            "scope": ["src/a.rs"],
            "findings": [{ "severity": "WARNING", "path": "src/a.rs", "text": "old style" }],
        })
    );
    assert_eq!(
        ticket.rounds[1].to_json(),
        serde_json::json!({
            "index": 2,
            "phase": "validation",
            "patchHash": format!("sha256:{}", "b".repeat(64)),
            "rules": null,
            "scope": ["src/a.rs", "src/b.rs"],
            "findings": [{ "severity": "SUGGESTION", "path": "src/b.rs", "text": "nit (accepted)" }],
        })
    );
}

#[test]
fn gate_ignores_suggestion_findings() {
    // 守門 (2) 的分界：SUGGESTION 不是必修，僅 SUGGESTION 的末輪放行。
    let store = store_with_round(
        "**Scope**: crates/a/src/lib.rs\n\n- [SUGGESTION] crates/a/src/lib.rs — nit\n",
    );
    stamp_demo(&store, false).expect("suggestion-only last round must pass the gate");
}

#[test]
fn gate_counts_only_must_fix_and_names_the_count() {
    // 混合輪：CRITICAL＋WARNING＋SUGGESTION → 計數 2（SUGGESTION 不計），
    // 訊息點名數量與阻斷級別。
    let store = store_with_round(
        "**Scope**: crates/a/src/lib.rs\n\n\
             - [CRITICAL] crates/a/src/lib.rs — broken\n\
             - [WARNING] crates/a/src/lib.rs — fragile\n\
             - [SUGGESTION] crates/a/src/lib.rs — nit\n",
    );
    let err = stamp_demo(&store, false).expect_err("must-fix findings must refuse");
    let msg = err.to_string();
    assert!(msg.contains("2 outstanding must-fix"), "count skips SUGGESTION: {msg}");
    assert!(msg.contains("(CRITICAL/WARNING)"), "names the blocking severities: {msg}");
}

#[test]
fn gate_counts_accepted_must_fix_lines_too() {
    // design D2：`(accepted)` 不另設豁免——已受理必修照樣擋乾淨章、`--accept`
    // 才放行；訊息以 outstanding（而非 unresolved）涵蓋已裁決未修者。
    let store = store_with_round(
        "**Scope**: crates/a/src/lib.rs\n\n\
             - [WARNING] crates/a/src/lib.rs — fragile (accepted)\n",
    );
    let err = stamp_demo(&store, false).expect_err("accepted must-fix still blocks");
    assert!(err.to_string().contains("1 outstanding must-fix"), "{err}");
    stamp_demo(&store, true).expect("--accept stamps over accepted must-fix");
}

#[test]
fn freshness_takes_meta_and_reads_only_its_own_station() {
    // lifecycle-station-anchors D2：freshness 直接吃 meta，錨由 `meta.anchors(st)`
    // 取——無章 Unknown、錨全符 Fresh、任務錨破 Stale；另一站的章不影響本站判定。
    let h = content_fingerprint("fn a() {}\n");
    let counts = |md: &str| crate::tasks::counts(&crate::tasks::parse(md));
    let five_done = "- [x] a\n- [x] b\n- [x] c\n- [x] d\n- [x] e\n";
    let four_of_five = "- [x] a\n- [x] b\n- [x] c\n- [x] d\n- [ ] e\n";
    let rf = |p: &str| REPO.iter().find(|(k, _)| *k == p).map(|(_, v)| v.as_bytes().to_vec());
    let unstamped = crate::model::ChangeMeta::from_text(Some(META)).expect("meta parses");
    assert_eq!(freshness(&REVIEW, &unstamped, &counts(five_done), &rf), Freshness::Unknown);
    let both = format!(
        "{META}reviewed_at: 2026-08-01\nreviewed_tasks_total: 5\nreviewed_scope:\n  - path: crates/a/src/lib.rs\n    hash: {h}\n\
             verified_at: 2026-08-01\nverified_tasks_total: 3\nverified_scope:\n  - path: crates/a/src/lib.rs\n    hash: {h}\n"
    );
    let meta = crate::model::ChangeMeta::from_text(Some(&both)).expect("meta parses");
    assert_eq!(
        freshness(&REVIEW, &meta, &counts(five_done), &rf),
        Freshness::Fresh,
        "review anchors match; the broken verify anchor must not leak in"
    );
    assert_eq!(
        freshness(&VERIFY, &meta, &counts(five_done), &rf),
        Freshness::Stale,
        "verify task anchor (3 vs 5) is broken"
    );
    assert_eq!(
        freshness(&REVIEW, &meta, &counts(four_of_five), &rf),
        Freshness::Stale,
        "review task anchor breaks on uncheck"
    );
}

/// 蓋章記錄輪數（spec review-station「蓋章記錄審查輪數」、verify-station「蓋章記錄
/// 驗證輪數」）：兩站同一條規則，每個測試都對兩站各跑一次。
mod stamp_rounds {
    use super::*;

    const CLEAN: &str = "**Scope**: crates/a/src/lib.rs\n";
    const MUST_FIX: &str =
        "**Scope**: crates/a/src/lib.rs\n\n- [WARNING] crates/a/src/lib.rs — possible Feature Envy\n";
    const CRITICAL: &str =
        "**Scope**: crates/a/src/lib.rs\n\n- [CRITICAL] crates/a/src/lib.rs — requirement R2 has no implementation\n";

    /// 任務全勾的 change，`st` 站工單有 `rounds` 輪：前面幾輪帶必修，末輪為 `last`。
    fn ticketed(st: &Station, meta: &str, rounds: usize, last: &str) -> TestStore {
        let store = TestStore::with_meta("demo", meta);
        store.put_artifact("demo", "tasks.md", "- [x] 1 a\n");
        for _ in 1..rounds {
            add_round(st, &store, "demo", MUST_FIX).expect("earlier round");
        }
        add_round(st, &store, "demo", last).expect("last round");
        store
    }

    fn stamp_at(st: &Station, store: &TestStore, accept: bool) -> Result<()> {
        let files =
            |p: &str| REPO.iter().find(|(k, _)| *k == p).map(|(_, v)| v.as_bytes().to_vec());
        let present = |p: &str| REPO.iter().any(|(k, _)| *k == p);
        stamp(st, store, "demo", accept, None, None, None, &files, &present)
    }

    /// meta 原文裡 `<prefix>_<suffix>: ` 開頭的每一行的值。
    fn values<'a>(st: &Station, suffix: &str, raw: &'a str) -> Vec<&'a str> {
        let key = format!("{}_{suffix}: ", st.meta_prefix);
        raw.lines().filter_map(|l| l.strip_prefix(key.as_str())).collect()
    }

    #[test]
    fn first_stamp_records_the_ticket_round_count() {
        // Scenario「首次蓋章記錄回合數」：審查 3 輪、驗證 2 輪。
        for (st, rounds) in [(&REVIEW, 3), (&VERIFY, 2)] {
            let store = ticketed(st, META, rounds, CLEAN);
            stamp_at(st, &store, false).expect("clean stamp");
            let raw = store.meta("demo");
            assert_eq!(values(st, "rounds", &raw), [rounds.to_string()], "{}: {raw}", st.noun);
            let at = values(st, "at", &raw);
            assert!(
                at.len() == 1 && crate::util::is_offset_stamp(at[0]),
                "{}: the stamp time is an offset stamp: {raw}",
                st.noun
            );
            assert!(!store.artifact_exists("demo", st.doc), "{}: ticket deleted", st.noun);
        }
    }

    #[test]
    fn restamp_adds_the_new_ticket_rounds_to_the_recorded_count() {
        // Scenario「章失效後重新蓋章累加輪數」：3＋2 與 2＋3 都是 5，只留一行。
        for (st, before, rounds) in [(&REVIEW, 3, 2), (&VERIFY, 2, 3)] {
            let meta = format!("{META}{}_rounds: {before}\n", st.meta_prefix);
            let store = ticketed(st, &meta, rounds, CLEAN);
            stamp_at(st, &store, false).expect("re-stamp");
            let raw = store.meta("demo");
            assert_eq!(values(st, "rounds", &raw), ["5"], "{}: {raw}", st.noun);
        }
    }

    #[test]
    fn restamp_on_the_largest_recorded_count_saturates_instead_of_wrapping() {
        for st in [&REVIEW, &VERIFY] {
            let meta = format!("{META}{}_rounds: {}\n", st.meta_prefix, u64::MAX);
            let store = ticketed(st, &meta, 2, CLEAN);
            stamp_at(st, &store, false).expect("re-stamp");
            let raw = store.meta("demo");
            assert_eq!(values(st, "rounds", &raw), [u64::MAX.to_string()], "{}: {raw}", st.noun);
        }
    }

    #[test]
    fn stamp_with_accept_records_the_rounds_too() {
        for st in [&REVIEW, &VERIFY] {
            let store = ticketed(st, META, 2, MUST_FIX);
            stamp_at(st, &store, true).expect("--accept stamps");
            assert_eq!(values(st, "rounds", &store.meta("demo")), ["2"], "{}", st.noun);
        }
    }

    #[test]
    fn refused_stamp_and_discard_leave_the_rounds_untouched() {
        // Scenario「守門失敗不改輪數」（審查末輪 WARNING、驗證末輪 CRITICAL）＋放棄工單不改輪數。
        for (st, last) in [(&REVIEW, MUST_FIX), (&VERIFY, CRITICAL)] {
            let meta = format!("{META}{}_rounds: 4\n", st.meta_prefix);
            let store = ticketed(st, &meta, 2, last);
            stamp_at(st, &store, false).expect_err("must-fix last round refuses");
            assert_eq!(store.meta("demo"), meta, "{}: refusal writes nothing", st.noun);
            assert!(store.artifact_exists("demo", st.doc), "{}: ticket survives", st.noun);
            discard(st, &store, "demo").expect("discard");
            assert_eq!(store.meta("demo"), meta, "{}: discard writes nothing", st.noun);
            assert_eq!(*store.meta_writes.borrow(), 0, "{}", st.noun);
        }
    }

    #[test]
    fn non_integer_recorded_rounds_refuse_the_stamp_with_zero_writes() {
        // Scenario「原有輪數不是整數時拒絕」：審查 many、驗證 -1。
        for (st, bad) in [(&REVIEW, "many"), (&VERIFY, "-1")] {
            let meta = format!("{META}{}_rounds: {bad}\n", st.meta_prefix);
            let store = ticketed(st, &meta, 1, CLEAN);
            let err = stamp_at(st, &store, false).expect_err("unparsable meta refuses");
            assert!(
                err.to_string().contains("speclink/changes/demo/.meta.yaml"),
                "{}: the error names the metadata file: {err}",
                st.noun
            );
            assert_eq!(store.meta("demo"), meta, "{}", st.noun);
            assert_eq!(*store.meta_writes.borrow(), 0, "{}", st.noun);
            assert!(store.artifact_exists("demo", st.doc), "{}: ticket survives", st.noun);
        }
    }
}

/// 蓋章記錄程式碼的 commit（spec review-station「蓋章記錄程式碼的 commit」、verify-station
/// 「驗證蓋章記錄程式碼的 commit」）：兩站同一條規則，每個測試都對兩站各跑一次。
mod stamp_commit {
    use super::*;

    const CLEAN: &str = "**Scope**: crates/a/src/lib.rs\n";
    const SHA: &str = "0123456789abcdef0123456789abcdef01234567";

    /// 任務全勾、`st` 站有一輪乾淨工單的 change。
    fn ticketed(st: &Station, meta: &str) -> TestStore {
        let store = TestStore::with_meta("demo", meta);
        store.put_artifact("demo", "tasks.md", "- [x] 1 a\n");
        add_round(st, &store, "demo", CLEAN).expect("round");
        store
    }

    fn stamp_at(st: &Station, store: &TestStore, head_commit: Option<&str>) -> Result<()> {
        let files =
            |p: &str| REPO.iter().find(|(k, _)| *k == p).map(|(_, v)| v.as_bytes().to_vec());
        let present = |p: &str| REPO.iter().any(|(k, _)| *k == p);
        stamp(st, store, "demo", false, None, None, head_commit, &files, &present)
    }

    fn commit_of(st: &Station, store: &TestStore) -> Option<String> {
        let meta = ChangeMeta::from_text(Some(&store.meta("demo"))).expect("stamped meta parses");
        meta.stamp(st).commit.map(str::to_string)
    }

    fn commit_lines(st: &Station, raw: &str) -> usize {
        let key = format!("{}_commit:", st.meta_prefix);
        raw.lines().filter(|l| l.starts_with(key.as_str())).count()
    }

    #[test]
    fn a_stamp_with_a_commit_records_it_in_the_same_write() {
        // Scenario「蓋章記下 HEAD」：commit 與章的其他欄位同一次寫入，工單同時刪除。
        for st in [&REVIEW, &VERIFY] {
            let store = ticketed(st, META);
            stamp_at(st, &store, Some(SHA)).expect("stamp");
            assert_eq!(commit_of(st, &store).as_deref(), Some(SHA), "{}", st.noun);
            let raw = store.meta("demo");
            assert_eq!(commit_lines(st, &raw), 1, "{}: {raw}", st.noun);
            assert_eq!(*store.meta_writes.borrow(), 1, "{}: one meta write", st.noun);
            assert!(!store.artifact_exists("demo", st.doc), "{}: ticket deleted", st.noun);
            assert!(is_stamped(ChangeMeta::from_text(Some(&raw)).unwrap().anchors(st)), "{}", st.noun);
        }
    }

    #[test]
    fn a_stamp_without_a_commit_writes_no_commit_key() {
        // Scenario「不是 git checkout 時照常蓋章」。
        for st in [&REVIEW, &VERIFY] {
            let store = ticketed(st, META);
            stamp_at(st, &store, None).expect("stamp");
            assert_eq!(commit_lines(st, &store.meta("demo")), 0, "{}", st.noun);
            assert_eq!(commit_of(st, &store), None, "{}", st.noun);
        }
    }

    #[test]
    fn the_scope_injected_stamp_records_the_commit_too() {
        for st in [&REVIEW, &VERIFY] {
            let store = ticketed(st, META);
            let scope = vec![ReviewedScopeEntry {
                path: "crates/a/src/lib.rs".into(),
                hash: content_fingerprint("fn a() {}\n"),
            }];
            stamp_with_scope(st, &store, "demo", false, None, None, Some(SHA), scope, vec![])
                .expect("stamp");
            assert_eq!(commit_of(st, &store).as_deref(), Some(SHA), "{}", st.noun);
        }
    }

    #[test]
    fn a_malformed_commit_refuses_with_zero_writes() {
        // 7 到 64 個十六進位字元；其餘一律是呼叫端參數錯誤，meta 與工單都不動。
        let too_long = "a".repeat(65);
        let bad = ["not-a-sha", "012345", too_long.as_str(), "", "   ", "0123 4567", "0123456\nbranch: x", "0123456: x"];
        for st in [&REVIEW, &VERIFY] {
            for value in bad {
                let store = ticketed(st, META);
                let err = stamp_at(st, &store, Some(value)).expect_err("malformed commit must refuse");
                assert!(
                    err.downcast_ref::<crate::command::InvalidContent>().is_some(),
                    "{}: {value:?} is a caller error: {err}",
                    st.noun
                );
                assert_eq!(store.meta("demo"), META, "{}: {value:?}", st.noun);
                assert_eq!(*store.meta_writes.borrow(), 0, "{}: {value:?}", st.noun);
                assert!(store.artifact_exists("demo", st.doc), "{}: ticket survives", st.noun);
                let scope = vec![ReviewedScopeEntry { path: "crates/a/src/lib.rs".into(), hash: "aa".into() }];
                stamp_with_scope(st, &store, "demo", false, None, None, Some(value), scope, vec![])
                    .expect_err("the scope-injected stamp refuses too");
                assert_eq!(*store.meta_writes.borrow(), 0, "{}: {value:?}", st.noun);
            }
        }
    }

    #[test]
    fn the_shortest_longest_and_padded_commits_are_accepted() {
        let longest = "f".repeat(64);
        for st in [&REVIEW, &VERIFY] {
            for (given, want) in [("0123456", "0123456"), (longest.as_str(), longest.as_str()), ("  ABCdef0 \n", "ABCdef0")] {
                let store = ticketed(st, META);
                stamp_at(st, &store, Some(given)).expect("stamp");
                assert_eq!(commit_of(st, &store).as_deref(), Some(want), "{}: {given:?}", st.noun);
            }
        }
    }

    #[test]
    fn a_commit_of_digits_only_reads_back_as_the_same_text() {
        // 全數字的短 commit 不得被 YAML 讀成數字（讀成數字時整份 meta 解析失敗）。
        for st in [&REVIEW, &VERIFY] {
            for digits in ["1234567", "0000000", "1234567890"] {
                let store = ticketed(st, META);
                stamp_at(st, &store, Some(digits)).expect("stamp");
                assert_eq!(commit_of(st, &store).as_deref(), Some(digits), "{}", st.noun);
            }
        }
    }

    #[test]
    fn a_restamp_replaces_or_drops_the_recorded_commit() {
        // Scenario「清章時一併清除」的重蓋路徑：commit 與章的其他欄位同進退。
        for st in [&REVIEW, &VERIFY] {
            let old = format!("{META}{}_commit: \"abc1234\"\n", st.meta_prefix);
            let store = ticketed(st, &old);
            stamp_at(st, &store, Some(SHA)).expect("re-stamp with a commit");
            assert_eq!(commit_lines(st, &store.meta("demo")), 1, "{}", st.noun);
            assert_eq!(commit_of(st, &store).as_deref(), Some(SHA), "{}", st.noun);

            let store = ticketed(st, &old);
            stamp_at(st, &store, None).expect("re-stamp without a commit");
            assert_eq!(commit_lines(st, &store.meta("demo")), 0, "{}: the old commit must go", st.noun);
        }
    }

    #[test]
    fn the_commit_is_one_of_the_keys_cleared_with_the_stamp() {
        // 清章的欄位清單只有這一份（`change schema` 用它清驗證的章）。
        for st in [&REVIEW, &VERIFY] {
            let key = format!("{}_commit", st.meta_prefix);
            assert!(st.stamp_keys().contains(&key), "{}", st.noun);
        }
    }

    #[test]
    fn the_commit_does_not_take_part_in_freshness() {
        // Scenario「commit 不影響凍結判定」：章記下的 commit 與目前的 HEAD 無關，
        // 任務數與 scope 內容沒有變就是 Fresh。
        let rf = |p: &str| REPO.iter().find(|(k, _)| *k == p).map(|(_, v)| v.as_bytes().to_vec());
        let counts = crate::tasks::counts(&crate::tasks::parse("- [x] 1 a\n"));
        for st in [&REVIEW, &VERIFY] {
            let store = ticketed(st, META);
            stamp_at(st, &store, Some(SHA)).expect("stamp");
            let meta = ChangeMeta::from_text(Some(&store.meta("demo"))).expect("meta parses");
            assert_eq!(freshness(st, &meta, &counts, &rf), Freshness::Fresh, "{}", st.noun);
        }
    }
}

/// 章記下殘留的必修發現數與蓋章時已不在的檔（spec review-station「審查蓋章記錄殘留的
/// 必修發現數與已不在的檔」、verify-station 的對應需求）：兩站同一條規則，每個測試都對
/// 兩站各跑一次。
mod stamp_facts {
    use super::*;

    const A: &str = "src/a.rs";
    const OLD: &str = "src/old.rs";
    /// 工作目錄裡只有 `src/a.rs`。
    const TREE: &[(&str, &str)] = &[(A, "fn a() {}\n")];

    /// 任務全勾、`st` 站有一輪 `round` 工單的 change。
    fn ticketed(st: &Station, meta: &str, round: &str) -> TestStore {
        let store = TestStore::with_meta("demo", meta);
        store.put_artifact("demo", "tasks.md", "- [x] 1 a\n");
        add_round(st, &store, "demo", round).expect("round");
        store
    }

    /// 本機蓋章：工作目錄是 [`TREE`]。
    fn stamp_local(st: &Station, store: &TestStore, accept: bool) -> Result<()> {
        let files = |p: &str| TREE.iter().find(|(k, _)| *k == p).map(|(_, v)| v.as_bytes().to_vec());
        let present = |p: &str| TREE.iter().any(|(k, _)| *k == p);
        stamp(st, store, "demo", accept, None, None, None, &files, &present)
    }

    /// meta 原文裡 `<prefix>_outstanding: ` 開頭的每一行的值。
    fn outstanding(st: &Station, raw: &str) -> Vec<String> {
        let key = format!("{}_outstanding: ", st.meta_prefix);
        raw.lines().filter_map(|l| l.strip_prefix(key.as_str())).map(str::to_string).collect()
    }

    /// meta 原文裡 `<prefix>_missing:` 區塊的項目；鍵缺席是 None。
    fn missing(st: &Station, raw: &str) -> Option<Vec<String>> {
        let key = format!("{}_missing:", st.meta_prefix);
        let mut lines = raw.lines().skip_while(|l| *l != key);
        lines.next()?;
        Some(lines.map_while(|l| l.strip_prefix("  - ")).map(str::to_string).collect())
    }

    #[test]
    fn a_clean_stamp_records_zero_and_no_missing_list() {
        // Scenario「乾淨的章記 0」。
        for st in [&REVIEW, &VERIFY] {
            let store = ticketed(st, META, &format!("**Scope**: {A}\n\n- [SUGGESTION] {A} — nit\n"));
            stamp_local(st, &store, false).expect("clean stamp");
            let raw = store.meta("demo");
            assert_eq!(outstanding(st, &raw), ["0"], "{}: {raw}", st.noun);
            assert_eq!(missing(st, &raw), None, "{}: {raw}", st.noun);
        }
    }

    #[test]
    fn an_accepted_stamp_records_the_must_fix_count_including_accepted_lines() {
        // Scenario「帶 --accept 的章記下殘留數」：1 CRITICAL＋1 帶 (accepted) 的 WARNING＋3 SUGGESTION → 2。
        let round = format!(
            "**Scope**: {A}\n\n- [CRITICAL] {A} — broken\n- [WARNING] {A} — fragile (accepted)\n\
             - [SUGGESTION] {A} — n1\n- [SUGGESTION] {A} — n2\n- [SUGGESTION] {A} — n3\n"
        );
        for st in [&REVIEW, &VERIFY] {
            let store = ticketed(st, META, &round);
            stamp_local(st, &store, true).expect("--accept stamps");
            assert_eq!(outstanding(st, &store.meta("demo")), ["2"], "{}", st.noun);
        }
    }

    #[test]
    fn a_local_stamp_records_the_scope_files_gone_from_the_tree() {
        // Scenario「本機蓋章記下已不在的檔」。
        for st in [&REVIEW, &VERIFY] {
            let store = ticketed(st, META, &format!("**Scope**: {OLD}, {A}\n"));
            stamp_local(st, &store, false).expect("stamp");
            let raw = store.meta("demo");
            let meta = ChangeMeta::from_text(Some(&raw)).expect("stamped meta parses");
            let scope: Vec<&str> = meta.stamp(st).scope.iter().map(|e| e.path.as_str()).collect();
            assert_eq!(scope, [A], "{}: {raw}", st.noun);
            assert_eq!(missing(st, &raw), Some(vec![OLD.to_string()]), "{}: {raw}", st.noun);
        }
    }

    #[test]
    fn a_scope_injected_stamp_records_the_declared_missing_paths() {
        // Scenario「呼叫端宣告的 missing 記進章」：宣告的路徑照聯集的規則正規化。
        for st in [&REVIEW, &VERIFY] {
            let store = ticketed(st, META, &format!("**Scope**: {A}, {OLD}\n"));
            let scope = vec![ReviewedScopeEntry { path: A.into(), hash: content_fingerprint("fn a() {}\n") }];
            stamp_with_scope(st, &store, "demo", false, None, None, None, scope, vec!["src\\old.rs".into()])
                .expect("stamp");
            let raw = store.meta("demo");
            assert_eq!(missing(st, &raw), Some(vec![OLD.to_string()]), "{}: {raw}", st.noun);
            assert_eq!(outstanding(st, &raw), ["0"], "{}: {raw}", st.noun);
        }
    }

    #[test]
    fn a_refused_stamp_writes_neither_key() {
        // Scenario「守門失敗時不寫」。
        for st in [&REVIEW, &VERIFY] {
            let store = ticketed(st, META, &format!("**Scope**: {A}, {OLD}\n\n- [WARNING] {A} — fragile\n"));
            stamp_local(st, &store, false).expect_err("an unresolved WARNING refuses");
            assert_eq!(store.meta("demo"), META, "{}", st.noun);
            assert_eq!(*store.meta_writes.borrow(), 0, "{}", st.noun);
            assert!(store.artifact_exists("demo", st.doc), "{}: ticket survives", st.noun);
        }
    }

    #[test]
    fn a_recorded_outstanding_count_that_is_no_integer_refuses_the_stamp_with_zero_writes() {
        // 「原有的 `<prefix>_outstanding` 不是非負整數時，蓋章以非零 exit code 拒絕且零寫入」。
        for (st, bad) in [(&REVIEW, "many"), (&VERIFY, "-1")] {
            let meta = format!("{META}{}_outstanding: {bad}\n", st.meta_prefix);
            let store = ticketed(st, &meta, &format!("**Scope**: {A}\n"));
            stamp_local(st, &store, false).expect_err("unparsable meta refuses");
            assert_eq!(store.meta("demo"), meta, "{}", st.noun);
            assert_eq!(*store.meta_writes.borrow(), 0, "{}", st.noun);
            assert!(store.artifact_exists("demo", st.doc), "{}: ticket survives", st.noun);
        }
    }

    #[test]
    fn a_path_the_metadata_cannot_carry_refuses_the_stamp_before_the_ticket_is_deleted() {
        // 開頭是 `]` 的路徑寫成 YAML 之後讀不回來：章不能寫，工單也不能先刪。
        for st in [&REVIEW, &VERIFY] {
            for (scope, tree) in [("]old.rs", &[(A, "a\n")][..]), ("]kept.rs", &[(A, "a\n"), ("]kept.rs", "k\n")])] {
                let store = ticketed(st, META, &format!("**Scope**: {A}, {scope}\n"));
                let files = |p: &str| tree.iter().find(|(k, _)| *k == p).map(|(_, v)| v.as_bytes().to_vec());
                let present = |p: &str| tree.iter().any(|(k, _)| *k == p);
                stamp(st, &store, "demo", false, None, None, None, &files, &present)
                    .expect_err("a stamp that would not read back refuses");
                assert_eq!(store.meta("demo"), META, "{}: {scope}", st.noun);
                assert_eq!(*store.meta_writes.borrow(), 0, "{}: {scope}", st.noun);
                assert!(store.artifact_exists("demo", st.doc), "{}: {scope}: ticket survives", st.noun);
            }
        }
    }

    #[test]
    fn clearing_drops_both_keys_and_a_restamp_keeps_one_of_each() {
        // Scenario「清章與重蓋」：清章用章的鍵組（`change schema` 清驗證章的同一份），
        // 重蓋先移除舊值再寫。
        for st in [&REVIEW, &VERIFY] {
            let p = st.meta_prefix;
            let old = format!("{META}{p}_outstanding: 2\n{p}_missing:\n  - {OLD}\n");
            let mut cleared = crate::keylines::KeyLines::whole(&old);
            for key in st.stamp_keys() {
                cleared.remove(&key);
            }
            assert_eq!(cleared.text(), META, "{}: clearing drops both keys", st.noun);

            let store = ticketed(st, &old, &format!("**Scope**: {A}\n"));
            stamp_local(st, &store, false).expect("re-stamp");
            let raw = store.meta("demo");
            assert_eq!(outstanding(st, &raw), ["0"], "{}: {raw}", st.noun);
            assert_eq!(missing(st, &raw), None, "{}: {raw}", st.noun);
        }
    }
}

/// 關卡狀態的判定（station-status-and-landing D1）：`show --json` 與線上回應共用這一份。
mod station_status {
    use super::*;

    const STAMPED: &str = "schema: spec-driven\n\
reviewed_at: 2026-11-02T10:00:00+08:00\nreviewed_by: Rev <r@example.com>\nreviewed_with: claude\n\
reviewed_tasks_total: 12\nreviewed_rounds: 3\nreviewed_commit: \"0123456789ab\"\n\
reviewed_scope:\n  - path: src/a.rs\n    hash: aa\n  - path: src/b.rs\n    hash: bb\n";

    fn meta(text: &str) -> ChangeMeta {
        ChangeMeta::from_text(Some(text)).expect("meta parses")
    }

    /// An open ticket whose rounds are not known.
    const OPEN: Option<OpenTicket> = Some(OpenTicket { rounds: None });

    const TWO_ROUNDS: &str = "# Review — demo\n\n## Round 1\n\n**Scope**: src/a.rs\n\n## Round 2\n\n**Scope**: src/a.rs\n";

    #[test]
    fn an_open_ticket_counts_its_rounds_and_one_that_does_not_parse_has_none() {
        // archived-list-and-detail-reads「進行中的關卡帶輪數」：輪數用既有的工單解析函式數。
        assert_eq!(OpenTicket::of(&REVIEW, TWO_ROUNDS), OpenTicket { rounds: Some(2) });
        for broken in ["# Review — demo\n", "## Round x\n", "## Round 1\n\n- [bogus] not a finding\n"] {
            assert_eq!(OpenTicket::of(&REVIEW, broken), OpenTicket { rounds: None }, "{broken:?}");
        }
        let open = status(&REVIEW, &meta(META), Some(OpenTicket::of(&REVIEW, TWO_ROUNDS)));
        assert_eq!(open.progress, StationProgress::InProgress);
        assert_eq!(open.rounds, Some(2));
        let unparsed = status(&REVIEW, &meta(STAMPED), OPEN);
        assert_eq!((unparsed.progress, unparsed.rounds), (StationProgress::InProgress, None));
    }

    #[test]
    fn the_three_forms_of_an_open_station() {
        // 不帶 --detail：只有 state；show --detail 與 list --detail：多 rounds；
        // 輪數不明時三種都只有 state。
        let open = status(&REVIEW, &meta(META), Some(OpenTicket { rounds: Some(2) }));
        assert_eq!(open.to_json(), serde_json::json!({ "state": "inProgress" }));
        assert_eq!(open.to_detail_json(), serde_json::json!({ "state": "inProgress", "rounds": 2 }));
        assert_eq!(open.to_list_json(), serde_json::json!({ "state": "inProgress", "rounds": 2 }));
        let unknown = status(&REVIEW, &meta(META), OPEN);
        for form in [unknown.to_json(), unknown.to_detail_json(), unknown.to_list_json()] {
            assert_eq!(form, serde_json::json!({ "state": "inProgress" }));
        }
    }

    #[test]
    fn the_list_form_of_a_stamp_is_the_plain_form_without_the_scope() {
        let stamped = status(&REVIEW, &meta(STAMPED), None);
        assert_eq!(stamped.to_list_json(), stamped.to_json());
        assert!(stamped.to_list_json().get("scope").is_none());
        assert!(stamped.to_detail_json().get("scope").is_some());
    }

    #[test]
    fn an_archived_ticket_outranks_a_stamp() {
        // 已封存的結局與進行中同一個順序：有工單 → 未通過，章還在 meta 裡也一樣
        // （蓋章後重開的工單取代了舊章）。
        let table = [
            (true, true, ArchivedOutcome::NotPassed),
            (true, false, ArchivedOutcome::NotPassed),
            (false, true, ArchivedOutcome::Stamped),
            (false, false, ArchivedOutcome::None),
        ];
        for (ticket_archived, stamped, want) in table {
            assert_eq!(
                ArchivedOutcome::of(ticket_archived, stamped),
                want,
                "ticket_archived={ticket_archived} stamped={stamped}"
            );
        }
    }

    #[test]
    fn an_archived_station_is_judged_by_the_records_it_was_archived_with() {
        // show-task-counts-and-archived「已封存變更的關卡物件」的三列：判定是已封存清單的結局，
        // 不重算凍結度。
        const DATED: &str = "2026-11-30-demo";
        let archived = |meta_text: &str, ticket: Option<&str>| {
            let store = TestStore::default();
            if let Some(text) = ticket {
                store.put_archived_artifact(DATED, REVIEW.doc, text);
            }
            archived_status(&REVIEW, &store, DATED, &meta(meta_text))
        };
        // 沒有章、沒有工單：沒有記錄，不輸出。
        let none = archived(META, None);
        assert_eq!(none, StationStatus::none());
        assert!(!none.is_recorded());
        // 有章、沒有工單：已蓋章，章的欄位與 scope 都在（凍結度不重算：任務數照章）。
        let stamped = archived(STAMPED, None);
        assert_eq!(stamped, status(&REVIEW, &meta(STAMPED), None));
        assert_eq!(stamped.to_json()["state"], "stamped");
        assert_eq!(stamped.to_detail_json()["scope"][1]["path"], "src/b.rs");
        // 帶著未結的工單（章還在 meta 裡也一樣）：未通過，只有 state；--detail 時工單解析得成才有輪數。
        for text in [META, STAMPED] {
            let open = archived(text, Some(TWO_ROUNDS));
            assert_eq!(open.progress, StationProgress::NotPassed);
            assert!(open.is_recorded());
            assert_eq!(open.to_json(), serde_json::json!({ "state": "notPassed" }));
            assert_eq!(open.to_detail_json(), serde_json::json!({ "state": "notPassed", "rounds": 2 }));
            assert!(open.stamped_at.is_none() && open.scope.is_empty());
        }
        let unparsed = archived(META, Some("# Review — demo\n"));
        assert_eq!(unparsed.to_detail_json(), serde_json::json!({ "state": "notPassed" }));
        assert_eq!(StationProgress::NotPassed.as_str(), ArchivedOutcome::NotPassed.as_str());
    }

    #[test]
    fn an_open_ticket_is_in_progress_even_over_an_earlier_stamp() {
        // 判定第一條：工單存在 → 進行中。章還在 meta 裡時也一樣，章的欄位不帶出。
        for text in [META, STAMPED] {
            let status = status(&REVIEW, &meta(text), OPEN);
            assert_eq!(status.progress, StationProgress::InProgress);
            assert_eq!(status.to_json(), serde_json::json!({ "state": "inProgress" }));
            assert!(status.scope.is_empty());
        }
    }

    #[test]
    fn a_complete_stamp_without_a_ticket_is_stamped_with_its_fields() {
        let status = status(&REVIEW, &meta(STAMPED), None);
        assert_eq!(status.progress, StationProgress::Stamped);
        assert_eq!(
            status.to_json(),
            serde_json::json!({
                "state": "stamped",
                "stampedAt": "2026-11-02",
                // metadata 的蓋章時間帶時間：原樣另外輸出；沒有殘留數的記錄就沒有 outstanding。
                "stampedAtTime": "2026-11-02T10:00:00+08:00",
                "stampedBy": "Rev <r@example.com>",
                "stampedWith": "claude",
                "rounds": 3,
                "tasksTotal": 12,
                "commit": "0123456789ab",
            }),
            "the scope stays out of the JSON form"
        );
        let paths: Vec<&str> = status.scope.iter().map(|e| e.path.as_str()).collect();
        assert_eq!(paths, ["src/a.rs", "src/b.rs"]);
    }

    #[test]
    fn a_stamp_carries_its_outstanding_count_time_and_missing_files() {
        let text = format!("{STAMPED}reviewed_outstanding: 2\nreviewed_missing:\n  - src/old.rs\n");
        let status = status(&REVIEW, &meta(&text), None);
        assert_eq!(status.outstanding, Some(2));
        assert_eq!(status.stamped_at_time.as_deref(), Some("2026-11-02T10:00:00+08:00"));
        assert_eq!(status.missing, ["src/old.rs"]);
        assert_eq!(status.to_detail_json()["missing"], serde_json::json!(["src/old.rs"]));
        assert!(status.to_json().get("missing").is_none());
    }

    #[test]
    fn a_carried_stamp_reports_when_it_was_carried() {
        // spec verb-contract「已蓋章關卡的沿用時間」：原樣輸出；沒有記錄就沒有這個鍵。
        const TIME: &str = "2026-12-24T10:00:00+08:00";
        for (st, key) in [(&REVIEW, "reviewed"), (&VERIFY, "verified")] {
            let text = STAMPED.replace("reviewed_", &format!("{key}_"));
            assert!(status(st, &meta(&text), None).to_json().get("carriedAt").is_none(), "{key}");
            let carried = status(st, &meta(&format!("{text}{key}_carried_at: {TIME}\n")), None);
            assert_eq!(carried.carried_at.as_deref(), Some(TIME), "{key}");
            assert_eq!(carried.to_json()["carriedAt"], TIME, "{key}");
            assert_eq!(carried.to_json()["stampedAt"], "2026-11-02", "{key}: the check's own date stays");
            assert_eq!(status(st, &meta(&format!("{text}{key}_carried_at: {TIME}\n")), OPEN).carried_at, None);
        }
    }

    #[test]
    fn a_stamp_reports_only_the_fields_it_has() {
        let bare = "reviewed_at: 2026-11-02\nreviewed_tasks_total: 1\nreviewed_scope:\n  - path: a\n    hash: h\n";
        assert_eq!(
            status(&REVIEW, &meta(bare), None).to_json(),
            serde_json::json!({ "state": "stamped", "stampedAt": "2026-11-02", "rounds": 0, "tasksTotal": 1 }),
            "no by, with or commit key; rounds absent from an old stamp reads as 0"
        );
    }

    #[test]
    fn no_ticket_and_no_complete_stamp_is_none() {
        // 章不完整（沒有 scope）讀作未蓋章，和引擎既有的判斷同一條。
        for text in [META, "reviewed_at: 2026-11-02\nreviewed_tasks_total: 1\n", "reviewed_rounds: 4\n"] {
            let status = status(&REVIEW, &meta(text), None);
            assert_eq!(status.progress, StationProgress::None, "{text:?}");
            assert_eq!(status.to_json(), serde_json::json!({ "state": "none" }));
        }
    }

    #[test]
    fn the_detail_form_adds_the_scope_of_a_stamp() {
        // verb-contract「單筆變更的詳細輸出」：show --json --detail 的形狀＝預設形狀加上
        // scope，每項只有 path 與 hash，順序照 metadata。
        let status = status(&REVIEW, &meta(STAMPED), None);
        let mut want = status.to_json();
        want["scope"] = serde_json::json!([
            { "path": "src/a.rs", "hash": "aa" },
            { "path": "src/b.rs", "hash": "bb" },
        ]);
        assert_eq!(status.to_detail_json(), want);
        assert!(status.to_json().get("scope").is_none(), "the default form keeps the scope out");
    }

    #[test]
    fn the_detail_form_of_a_stamp_without_fingerprints_is_an_empty_scope() {
        // 已蓋章但沒有記下任何指紋（例如 Server 回應沒有 scope）：鍵照樣出現，是空陣列。
        let status = StationStatus {
            progress: StationProgress::Stamped,
            stamped_at: Some("2026-11-02".into()),
            rounds: Some(1),
            tasks_total: Some(1),
            ..StationStatus::none()
        };
        assert_eq!(status.to_detail_json()["scope"], serde_json::json!([]));
    }

    #[test]
    fn the_detail_form_of_an_unstamped_station_has_no_scope() {
        let open = status(&REVIEW, &meta(STAMPED), OPEN);
        assert_eq!(open.to_detail_json(), serde_json::json!({ "state": "inProgress" }));
        let none = status(&REVIEW, &meta(META), None);
        assert_eq!(none.to_detail_json(), serde_json::json!({ "state": "none" }));
    }

    #[test]
    fn the_two_stations_read_their_own_fields() {
        // Scenario「兩個關卡各自獨立」：審查已蓋章、驗證有未結的工單。
        let m = meta(STAMPED);
        assert_eq!(status(&REVIEW, &m, None).progress, StationProgress::Stamped);
        assert_eq!(status(&VERIFY, &m, OPEN).progress, StationProgress::InProgress);
        assert_eq!(status(&VERIFY, &m, None).progress, StationProgress::None);
    }
}

/// add-round 寫入前的 finding 路徑檢查（quality-gate-speedup）：兩站同一條規則，
/// 前綴由呼叫端給（規格目錄名來自本機設定）。
mod finding_paths {
    use super::super::*;

    const EXEMPT: &[&str] = &["openspec", ".speclink"];

    fn rounds(ticket: &str) -> Vec<Round> {
        parse_ticket(&REVIEW, ticket).expect("ticket parses").rounds
    }

    fn violations(existing: &[Round], content: &str) -> Vec<(String, PathViolationReason)> {
        finding_path_violations(&REVIEW, existing, content, EXEMPT)
            .expect("content parses")
            .into_iter()
            .map(|v| (v.path, v.reason))
            .collect()
    }

    const ROUND_1: &str = "# Review — demo\n\n## Round 1\n\n**Scope**: src/a.rs, src/b.rs\n\n\
                           - [WARNING] src/a.rs:12 — Correctness: x\n";

    #[test]
    fn line_suffixed_paths_are_violations() {
        let got = violations(
            &[],
            "**Scope**: src/a.rs\n\n- [WARNING] src/a.rs:42 — Correctness: edge\n\
             - [WARNING] src/a.rs:42-50 — Correctness: range\n",
        );
        assert_eq!(
            got,
            vec![
                ("src/a.rs:42".to_string(), PathViolationReason::LineNumber),
                ("src/a.rs:42-50".to_string(), PathViolationReason::LineNumber),
            ]
        );
    }

    #[test]
    fn other_line_forms_are_violations_even_in_exempt_dirs() {
        let got = violations(
            &[],
            "**Scope**: src/a.rs\n\n- [WARNING] src/a.rs:12- — Correctness: open range\n\
             - [WARNING] src/a.rs: — Correctness: bare colon\n\
             - [WARNING] src/a.rs:L12 — Correctness: L-prefixed\n\
             - [WARNING] openspec/changes/demo/design.md:12- — Coherence: exempt dir\n",
        );
        let reasons: Vec<_> = got.iter().map(|(_, r)| *r).collect();
        assert_eq!(reasons, vec![PathViolationReason::LineNumber; 4], "{got:?}");
    }

    #[test]
    fn paths_outside_every_scope_are_violations() {
        let got = violations(
            &rounds(ROUND_1),
            "**Scope**: src/a.rs\n\n- [WARNING] src/caller.rs — Correctness: caller breaks\n",
        );
        assert_eq!(got, vec![("src/caller.rs".to_string(), PathViolationReason::OutOfScope)]);
    }

    #[test]
    fn an_earlier_rounds_scope_admits_the_path() {
        // Round 2 的 patch 只動 src/a.rs，但 src/b.rs 在 Round 1 Scope 內。
        let got = violations(
            &rounds(ROUND_1),
            "**Scope**: src/a.rs\n\n- [WARNING] src/b.rs — Correctness: regression\n",
        );
        assert!(got.is_empty(), "{got:?}");
    }

    #[test]
    fn spec_dir_and_sidecar_paths_skip_the_scope_check_but_not_the_line_check() {
        let got = violations(
            &[],
            "**Scope**: src/a.rs\n\n\
             - [CRITICAL] openspec/changes/demo/specs/auth/spec.md — Completeness: missing\n\
             - [WARNING] openspec/changes/demo/design.md — Correctness: drift\n\
             - [WARNING] .speclink/review-scopes/demo/baseline.json — Correctness: stale\n\
             - [WARNING] openspec/changes/demo/design.md:3 — Correctness: drift\n\
             - [WARNING] openspecs/x.md — Correctness: lookalike\n",
        );
        assert_eq!(
            got,
            vec![
                ("openspec/changes/demo/design.md:3".to_string(), PathViolationReason::LineNumber),
                ("openspecs/x.md".to_string(), PathViolationReason::OutOfScope),
            ]
        );
    }

    #[test]
    fn verbatim_carry_overs_from_the_last_round_are_exempt() {
        // 檢查上線前的舊工單：Round 1 已寫了帶行號的路徑，原文沿用（含補上
        // `(accepted)`）不得卡住；改了描述就不是沿用，照樣檢查。
        let got = violations(
            &rounds(ROUND_1),
            "**Scope**: src/a.rs\n\n- [WARNING] src/a.rs:12 — Correctness: x\n\
             - [WARNING] src/a.rs:12 — Correctness: x (accepted)\n\
             - [WARNING] src/a.rs:12 — Correctness: reworded\n\
             - [CRITICAL] src/a.rs:12 — Correctness: x\n",
        );
        assert_eq!(
            got,
            vec![
                ("src/a.rs:12".to_string(), PathViolationReason::LineNumber),
                ("src/a.rs:12".to_string(), PathViolationReason::LineNumber),
            ],
            "only the reworded and the re-severitied lines are checked"
        );
    }

    #[test]
    fn accepted_lines_in_the_last_round_are_matched_without_the_token() {
        let ticket = "# Verify — demo\n\n## Round 1\n\n**Scope**: src/a.rs\n\n\
                      - [WARNING] src/a.rs:7-9 — Correctness: legacy (accepted)\n";
        let got = violations(
            &rounds(ticket),
            "**Scope**: src/a.rs\n\n- [WARNING] src/a.rs:7-9 — Correctness: legacy (accepted)\n",
        );
        assert!(got.is_empty(), "{got:?}");
    }

    #[test]
    fn backslash_paths_are_normalized_before_the_scope_check() {
        let got = violations(&[], "**Scope**: src/a.rs\n\n- [WARNING] src\\a.rs — Correctness: x\n");
        assert!(got.is_empty(), "{got:?}");
    }

    #[test]
    fn malformed_content_is_an_invalid_content_error() {
        // 文法錯誤與 add_round 同一則訊息、同一類（invalid_argv）——檢查先跑也
        // 不改變呼叫端看到的格式錯誤。
        let err = finding_path_violations(&REVIEW, &[], "- [WARNING] src/a.rs — x\n", EXEMPT)
            .expect_err("no scope line");
        assert!(err.downcast_ref::<crate::command::InvalidContent>().is_some(), "{err}");
    }

    #[test]
    fn violation_display_names_the_path_and_the_reason() {
        let line = PathViolation {
            path: "src/a.rs:42".into(),
            reason: PathViolationReason::LineNumber,
        };
        let scope = PathViolation {
            path: "src/caller.rs".into(),
            reason: PathViolationReason::OutOfScope,
        };
        assert!(line.to_string().contains("src/a.rs:42"), "{line}");
        assert!(line.to_string().contains("line number"), "{line}");
        assert!(scope.to_string().contains("src/caller.rs"), "{scope}");
        assert!(scope.to_string().contains("scope"), "{scope}");
    }
}

/// 審查站：工單動詞、蓋章守門與五個 `reviewed_*` 欄位的寫入、scope 注入
/// 蓋章、structured rounds、指紋與失效判定——全部帶 `&REVIEW` 走本模組的函式。
mod review {
    use super::super::*;
    use super::{files, freshness};
    use crate::teststore::TestStore;

    const META: &str = "schema: spec-driven\ncreated: 2026-07-01\n";

    const ROUND_1: &str = "**Scope**: crates/a/src/lib.rs, crates/b/src/util.rs\n\n- [CRITICAL] crates/a/src/lib.rs — unwrap on user input\n- [SUGGESTION] crates/b/src/util.rs — rename helper\n";
    const ROUND_2: &str = "**Scope**: crates/a/src/lib.rs\n\n- [WARNING] crates/a/src/lib.rs — possible Feature Envy\n";
    const SUGGESTION_ROUND: &str =
        "**Scope**: crates/b/src/util.rs\n\n- [SUGGESTION] crates/b/src/util.rs — rename helper\n";

    fn store_with_change() -> TestStore {
        TestStore::with_meta("demo", META)
    }

    /// total 個寫碼任務、前 done 個已勾（無 `[M]`）——失效判定的計數輸入。
    fn code_counts(total: usize, done: usize) -> crate::tasks::Counts {
        let md: String =
            (0..total).map(|i| if i < done { "- [x] t\n" } else { "- [ ] t\n" }).collect();
        crate::tasks::counts(&crate::tasks::parse(&md))
    }

    // --- spec「審查工單的建立與追加」---

    #[test]
    fn add_round_creates_ticket_with_round_1_on_first_call() {
        // spec Scenario「首輪建立工單」：無工單＋合法內容 → 建檔且自 Round 1 起算。
        let store = store_with_change();
        let round = add_round(&REVIEW, &store, "demo", ROUND_1).expect("first round");
        assert_eq!(round, 1);
        let doc = store.read_artifact("demo", REVIEW_DOC).expect("ticket must be created");
        assert!(doc.contains("## Round 1"), "fixed skeleton must carry the round header: {doc}");
        assert!(
            doc.contains("**Scope**: crates/a/src/lib.rs"),
            "round content must be carried verbatim: {doc}"
        );
    }

    #[test]
    fn add_round_appends_round_2_keeping_round_1_byte_identical() {
        // spec Scenario「追加輪次不改寫既有輪」：append-only，Round 1 位元級不變。
        let store = store_with_change();
        add_round(&REVIEW, &store, "demo", ROUND_1).expect("first round");
        let after_first = store.read_artifact("demo", REVIEW_DOC).expect("ticket");
        let round = add_round(&REVIEW, &store, "demo", ROUND_2).expect("second round");
        assert_eq!(round, 2);
        let after_second = store.read_artifact("demo", REVIEW_DOC).expect("ticket");
        assert!(
            after_second.starts_with(&after_first),
            "append-only: Round 1 must stay byte-identical\nbefore: {after_first}\nafter: {after_second}"
        );
        assert!(after_second.contains("## Round 2"));
    }

    #[test]
    fn add_round_rejects_missing_change_without_writing() {
        // spec Scenario「change 不存在」：拒絕且無檔案建立。
        let store = store_with_change();
        let err = add_round(&REVIEW, &store, "ghost", ROUND_1).expect_err("missing change must be rejected");
        assert!(err.to_string().contains("ghost"), "error must name the change: {err}");
        // 沿 in-progress add／set_board_rank 的同款防護：非單一路徑段名稱拒絕。
        assert!(add_round(&REVIEW, &store, "../evil", ROUND_1).is_err());
        assert_eq!(*store.artifact_writes.borrow(), 0, "refusal must not write");
    }

    #[test]
    fn add_round_rejects_content_without_scope_without_writing() {
        // spec Scenario「內容缺少 Scope」：缺 `**Scope**:`（或清單為空）→ 拒絕、工單不變。
        let store = store_with_change();
        for bad in ["", "   \n", "- [CRITICAL] a.rs — no scope line\n", "**Scope**:  \n"] {
            let res = add_round(&REVIEW, &store, "demo", bad);
            let Err(err) = res else {
                panic!("content {bad:?} must be rejected");
            };
            assert!(err.to_string().contains("**Scope**:"), "error must explain the format: {err}");
        }
        assert_eq!(*store.artifact_writes.borrow(), 0, "refusal must not write");
        assert!(!store.artifact_exists("demo", REVIEW_DOC));
    }

    #[test]
    fn add_round_rejects_malformed_findings_and_round_header_injection() {
        // 系統邊界驗證（stdin 為外部輸入）：severity 非三檔之一、findings 行文法
        // 破損、或內容夾帶 `## ` 行（偽造輪次分隔）→ 拒絕且零寫入。
        let store = store_with_change();
        for bad in [
            "**Scope**: a.rs\n- [BLOCKER] a.rs — unknown severity\n",
            "**Scope**: a.rs\n- [CRITICAL a.rs — unclosed bracket\n",
            "**Scope**: a.rs\n## Round 99\n",
        ] {
            assert!(add_round(&REVIEW, &store, "demo", bad).is_err(), "content {bad:?} must be rejected");
        }
        assert_eq!(*store.artifact_writes.borrow(), 0, "refusal must not write");
    }

    // --- spec「審查工單的讀取」---

    #[test]
    fn show_round_trips_rounds_scope_findings_and_last_round() {
        // spec Scenario「讀取既有工單的 JSON」的解析核心：rounds 長度、每輪 index、
        // scope 清單與分級 findings 逐欄位；lastRound 指向末輪。
        let store = store_with_change();
        add_round(&REVIEW, &store, "demo", ROUND_1).expect("round 1");
        add_round(&REVIEW, &store, "demo", ROUND_2).expect("round 2");
        let ticket = show(&REVIEW, &store, "demo").expect("ticket parses");
        assert_eq!(ticket.rounds.len(), 2);
        let r1 = &ticket.rounds[0];
        assert_eq!(r1.index, 1);
        assert_eq!(
            r1.scope,
            vec!["crates/a/src/lib.rs".to_string(), "crates/b/src/util.rs".to_string()]
        );
        assert_eq!(
            r1.findings,
            vec![
                Finding {
                    severity: Severity::Critical,
                    path: "crates/a/src/lib.rs".to_string(),
                    text: "unwrap on user input".to_string(),
                },
                Finding {
                    severity: Severity::Suggestion,
                    path: "crates/b/src/util.rs".to_string(),
                    text: "rename helper".to_string(),
                },
            ]
        );
        let last = ticket.last_round();
        assert_eq!(last.index, 2);
        assert_eq!(last.scope, vec!["crates/a/src/lib.rs".to_string()]);
        assert_eq!(last.findings.len(), 1);
        assert_eq!(last.findings[0].severity, Severity::Warning);
        assert_eq!(last.findings[0].text, "possible Feature Envy");
    }

    #[test]
    fn show_errors_when_change_has_no_ticket() {
        // spec Scenario「無工單」：非零收場的核心語意——錯誤說明該 change 無工單。
        let store = store_with_change();
        let err = show(&REVIEW, &store, "demo").expect_err("no ticket must error");
        assert!(err.to_string().contains("no review ticket"), "error must say so: {err}");
    }

    // --- spec「放棄審查」---

    #[test]
    fn discard_deletes_ticket_and_leaves_meta_untouched() {
        // spec Scenario「放棄既有工單」：工單刪除、`.meta.yaml` 位元級不變。
        let store = store_with_change();
        add_round(&REVIEW, &store, "demo", ROUND_1).expect("round 1");
        discard(&REVIEW, &store, "demo").expect("discard");
        assert!(!store.artifact_exists("demo", REVIEW_DOC), "ticket must be gone");
        assert_eq!(store.meta("demo"), META, "metadata must stay byte-identical");
        assert_eq!(*store.meta_writes.borrow(), 0, "discard must not write metadata");
    }

    #[test]
    fn discard_errors_when_no_ticket() {
        // spec Scenario「無工單可放棄」。
        let store = store_with_change();
        let err = discard(&REVIEW, &store, "demo").expect_err("no ticket must error");
        assert!(err.to_string().contains("no review ticket"), "error must say so: {err}");
    }

    // --- spec「蓋章守門與蓋章效果」---

    const TASKS_5_DONE: &str = "- [x] 1 a\n- [x] 2 b\n- [x] 3 c\n- [x] 4 d\n- [x] 5 e\n";
    const TASKS_4_OF_5: &str = "- [x] 1 a\n- [x] 2 b\n- [x] 3 c\n- [x] 4 d\n- [ ] 5 e\n";
    /// 四個寫碼任務全勾、第五個是未勾的 `[M]` 手測——寫碼任務全完成預測子成立。
    const TASKS_CODE_DONE_MANUAL_OPEN: &str =
        "- [x] 1 a\n- [x] 2 b\n- [x] 3 c\n- [x] 4 d\n- [ ] [M] 5 手測\n";
    const CLEAN_ROUND: &str = "**Scope**: crates/a/src/lib.rs\n";

    const FILE_A: &str = "fn a() {}\n";
    const FILE_B: &str = "fn b() {}\n";

    /// repo 檔案存在替身：與 `files` 共用同一張表。
    fn present<'a>(map: &'a [(&'a str, &'a str)]) -> impl Fn(&str) -> bool + 'a {
        move |p: &str| map.iter().any(|(k, _)| *k == p)
    }

    /// 非 UTF-8 位元組替身（PNG 式檔頭；0x89 開頭即非法 UTF-8）。
    const BIN_A: &[u8] = &[0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0xFF, 0x00];

    /// repo 位元組讀取替身：binary scope 案例用（文字案例走 `files`）。
    fn byte_files<'a>(map: &'a [(&'a str, &'a [u8])]) -> impl Fn(&str) -> Option<Vec<u8>> + 'a {
        move |p: &str| map.iter().find(|(k, _)| *k == p).map(|(_, v)| v.to_vec())
    }

    /// repo 檔案存在替身：與 `byte_files` 共用同一張表。
    fn byte_present<'a>(map: &'a [(&'a str, &'a [u8])]) -> impl Fn(&str) -> bool + 'a {
        move |p: &str| map.iter().any(|(k, _)| *k == p)
    }

    const REPO: &[(&str, &str)] =
        &[("crates/a/src/lib.rs", FILE_A), ("crates/b/src/util.rs", FILE_B)];

    fn stamp_demo(store: &TestStore, accept: bool) -> Result<()> {
        stamp(
            &REVIEW,
            store,
            "demo",
            accept,
            Some("Rev <r@example.com>"),
            Some("claude"),
            None,
            &files(REPO),
            &present(REPO),
        )
    }

    #[test]
    fn stamp_refuses_when_tasks_incomplete() {
        // spec Scenario「任務未全完成即拒絕」：4/5 → 拒絕，metadata 與工單皆不變。
        let store = store_with_change();
        store.put_artifact("demo", "tasks.md", TASKS_4_OF_5);
        add_round(&REVIEW, &store, "demo", CLEAN_ROUND).expect("round 1");
        let err = stamp_demo(&store, false).expect_err("incomplete tasks must refuse");
        assert!(err.to_string().contains("4/5"), "error must show the count: {err}");
        assert_eq!(store.meta("demo"), META, "metadata must stay byte-identical");
        assert_eq!(*store.meta_writes.borrow(), 0);
        assert!(store.artifact_exists("demo", REVIEW_DOC), "ticket must survive refusal");
    }

    #[test]
    fn stamp_lands_when_only_manual_tasks_remain_and_anchors_the_full_total() {
        // spec Scenario「僅餘手動任務可蓋章」＋Example「蓋章寫入的任務錨」：
        // 寫碼 4/4 全勾、一個 [M] 未勾 → 蓋章成功，錨為全任務總數 5（含 [M]）。
        let store = store_with_change();
        store.put_artifact("demo", "tasks.md", TASKS_CODE_DONE_MANUAL_OPEN);
        add_round(&REVIEW, &store, "demo", CLEAN_ROUND).expect("round 1");
        stamp_demo(&store, false).expect("manual-only remainder must stamp");
        let meta = crate::model::ChangeMeta::from_text(Some(&store.meta("demo"))).expect("meta");
        assert_eq!(meta.reviewed_tasks_total, Some(5), "anchor counts the [M] task too");
        assert!(!store.artifact_exists("demo", REVIEW_DOC), "ticket must be deleted");
    }

    #[test]
    fn stamp_refusal_names_the_code_task_counts() {
        // 拒絕訊息點名寫碼任務——手測任務不計入計數。
        let store = store_with_change();
        store.put_artifact("demo", "tasks.md", "- [x] a\n- [ ] b\n- [ ] [M] 手測\n");
        add_round(&REVIEW, &store, "demo", CLEAN_ROUND).expect("round 1");
        let err = stamp_demo(&store, false).expect_err("open code task must refuse");
        let msg = err.to_string();
        assert!(msg.contains("1/2"), "counts must exclude the [M] task: {msg}");
        assert!(msg.contains("code task"), "message must name code tasks: {msg}");
    }

    #[test]
    fn stamp_refuses_unresolved_findings_without_accept() {
        // spec Scenario「末輪有未解 findings 且未帶 --accept」：拒絕並提示 --accept。
        let store = store_with_change();
        store.put_artifact("demo", "tasks.md", TASKS_5_DONE);
        add_round(&REVIEW, &store, "demo", ROUND_1).expect("round with findings");
        let err = stamp_demo(&store, false).expect_err("unresolved findings must refuse");
        assert!(err.to_string().contains("--accept"), "error must offer --accept: {err}");
        assert_eq!(*store.meta_writes.borrow(), 0);
        assert!(store.artifact_exists("demo", REVIEW_DOC));
    }

    #[test]
    fn stamp_with_accept_overrides_findings_and_stamps() {
        // spec Scenario「帶保留蓋章」：--accept → 章寫入且工單刪除。
        let store = store_with_change();
        store.put_artifact("demo", "tasks.md", TASKS_5_DONE);
        add_round(&REVIEW, &store, "demo", ROUND_1).expect("round with findings");
        stamp_demo(&store, true).expect("--accept must stamp");
        assert!(!store.artifact_exists("demo", REVIEW_DOC), "ticket must be deleted");
        let meta = ChangeMeta::from_text(Some(&store.meta("demo"))).expect("meta parses");
        assert!(meta.reviewed_at.is_some());
    }

    #[test]
    fn stamp_allows_a_suggestion_only_last_round() {
        // spec Scenario「僅 SUGGESTION 的末輪乾淨蓋章」：SUGGESTION 不是必修，
        // 無 --accept 也放行——五欄寫入且工單刪除。分界計數本身歸
        // station.rs 的守門測試；這裡釘站別 wiring 與蓋章效果。
        let store = store_with_change();
        store.put_artifact("demo", "tasks.md", TASKS_5_DONE);
        add_round(&REVIEW, &store, "demo", SUGGESTION_ROUND).expect("suggestion-only round");
        stamp_demo(&store, false).expect("suggestion-only round must stamp clean");
        assert!(!store.artifact_exists("demo", REVIEW_DOC), "ticket must be deleted");
        let meta = ChangeMeta::from_text(Some(&store.meta("demo"))).expect("meta parses");
        assert_eq!(meta.reviewed_at.as_deref(), Some(crate::util::today().as_str()));
        assert_eq!(meta.reviewed_by.as_deref(), Some("Rev <r@example.com>"));
        assert_eq!(meta.reviewed_with.as_deref(), Some("claude"));
        assert_eq!(meta.reviewed_tasks_total, Some(5));
        assert!(!meta.reviewed_scope.is_empty(), "scope fingerprints must be recorded");
    }

    #[test]
    fn stamp_clean_round_writes_five_fields_and_deletes_ticket() {
        // spec Scenario「乾淨蓋章」＋Example「蓋章寫入的任務錨」：5/5 任務、末輪
        // 零 findings → 五欄位齊備（reviewed_tasks_total 為 5）、工單不存在。
        let store = store_with_change();
        store.put_artifact("demo", "tasks.md", TASKS_5_DONE);
        add_round(&REVIEW, &store, "demo", ROUND_1).expect("round 1 with findings");
        add_round(&REVIEW, &store, "demo", CLEAN_ROUND).expect("round 2 clean");
        stamp_demo(&store, false).expect("clean stamp");
        assert!(!store.artifact_exists("demo", REVIEW_DOC), "ticket must be deleted");
        let raw = store.meta("demo");
        let meta = ChangeMeta::from_text(Some(&raw)).expect("meta parses");
        assert_eq!(meta.reviewed_at.as_deref(), Some(crate::util::today().as_str()));
        assert_eq!(meta.reviewed_by.as_deref(), Some("Rev <r@example.com>"));
        assert_eq!(meta.reviewed_with.as_deref(), Some("claude"));
        assert_eq!(meta.reviewed_tasks_total, Some(5));
        assert!(!meta.reviewed_scope.is_empty(), "scope fingerprints must be recorded");
        assert!(raw.starts_with(META), "existing fields preserved byte-for-byte: {raw}");
    }

    #[test]
    fn stamp_scope_is_sorted_union_of_all_rounds() {
        // design D3：指紋範圍＝工單各輪 Scope 聯集（去重、排序保確定性）。
        let store = store_with_change();
        store.put_artifact("demo", "tasks.md", TASKS_5_DONE);
        add_round(&REVIEW, &store, "demo", ROUND_1).expect("round 1: a + b");
        add_round(&REVIEW, &store, "demo", CLEAN_ROUND).expect("round 2: a only");
        stamp_demo(&store, false).expect("stamp");
        let meta = ChangeMeta::from_text(Some(&store.meta("demo"))).expect("meta parses");
        let paths: Vec<&str> = meta.reviewed_scope.iter().map(|e| e.path.as_str()).collect();
        assert_eq!(paths, vec!["crates/a/src/lib.rs", "crates/b/src/util.rs"]);
        assert_eq!(meta.reviewed_scope[0].hash, content_fingerprint(FILE_A));
        assert_eq!(meta.reviewed_scope[1].hash, content_fingerprint(FILE_B));
    }

    #[test]
    fn stamp_normalizes_backslash_paths_into_meta() {
        // design D3：Windows 路徑 `\` → `/` 正規化後寫入 reviewed_scope。
        let store = store_with_change();
        store.put_artifact("demo", "tasks.md", TASKS_5_DONE);
        add_round(&REVIEW, &store, "demo", "**Scope**: crates\\a\\src\\lib.rs\n").expect("round");
        stamp_demo(&store, false).expect("stamp");
        let meta = ChangeMeta::from_text(Some(&store.meta("demo"))).expect("meta parses");
        assert_eq!(meta.reviewed_scope[0].path, "crates/a/src/lib.rs");
    }

    #[test]
    fn stamp_refuses_when_no_ticket_or_every_scope_file_gone() {
        // 無工單不可蓋章；聯集全數消失代表工作樹與工單嚴重脫節——跳過到一個
        // 不剩就不是「審查過」，fail-closed 並指名檔案與處置。
        let store = store_with_change();
        store.put_artifact("demo", "tasks.md", TASKS_5_DONE);
        let err = stamp_demo(&store, false).expect_err("no ticket must refuse");
        assert!(err.to_string().contains("no review ticket"), "{err}");
        add_round(&REVIEW, &store, "demo", "**Scope**: gone/missing.rs\n").expect("round");
        let err = stamp_demo(&store, false).expect_err("all-gone scope must refuse");
        assert!(err.to_string().contains("gone/missing.rs"), "error must name the file: {err}");
        assert_eq!(*store.meta_writes.borrow(), 0);
    }

    #[test]
    fn stamp_skips_scope_files_deleted_by_later_fixes() {
        // 引擎死檔卡章（Round 5 必修）：修正把早輪審過的檔刪除／改名後，聯集
        // 中的死檔無從指紋也無從再變動——跳過不入錨，其餘照常，蓋章不得永久
        // 卡死。存在但讀不到者仍 fail-closed（見 stamp_reports_unreadable_*）。
        let store = store_with_change();
        store.put_artifact("demo", "tasks.md", TASKS_5_DONE);
        add_round(&REVIEW, &store, "demo", ROUND_1).expect("round 1: a + b");
        add_round(&REVIEW, &store, "demo", CLEAN_ROUND).expect("round 2 clean");
        let survivors: &[(&str, &str)] = &[("crates/a/src/lib.rs", FILE_A)];
        stamp(&REVIEW, &store, "demo", false, None, None, None, &files(survivors), &present(survivors))
            .expect("deleted scope file must not block the stamp");
        assert!(!store.artifact_exists("demo", REVIEW_DOC), "ticket must be deleted");
        let meta = ChangeMeta::from_text(Some(&store.meta("demo"))).expect("meta parses");
        let paths: Vec<&str> = meta.reviewed_scope.iter().map(|e| e.path.as_str()).collect();
        assert_eq!(paths, vec!["crates/a/src/lib.rs"], "dead path must not be anchored");
    }

    #[test]
    fn stamp_restamp_replaces_reviewed_fields_without_duplication() {
        // 再審後重蓋：五欄位原位更新（含多行 reviewed_scope 區塊），不留重複鍵，
        // 其餘欄位逐位元組保留——沿 started_*／board_rank 的文字手術紀律。
        let old = "schema: spec-driven\ncreated: 2026-07-01\nreviewed_at: 2026-07-10\nreviewed_by: Old <o@example.com>\nreviewed_with: codex\nreviewed_tasks_total: 3\nreviewed_scope:\n  - path: old/file.rs\n    hash: deadbeef\nboard_rank: n\n";
        let store = TestStore::with_meta("demo", old);
        store.put_artifact("demo", "tasks.md", TASKS_5_DONE);
        add_round(&REVIEW, &store, "demo", CLEAN_ROUND).expect("round");
        stamp_demo(&store, false).expect("re-stamp");
        let raw = store.meta("demo");
        assert_eq!(raw.matches("reviewed_at:").count(), 1, "no duplicate keys: {raw}");
        assert_eq!(raw.matches("reviewed_scope:").count(), 1, "no duplicate keys: {raw}");
        assert!(!raw.contains("old/file.rs"), "stale scope block must be gone: {raw}");
        assert!(raw.contains("schema: spec-driven\n"), "{raw}");
        assert!(raw.contains("created: 2026-07-01\n"), "{raw}");
        assert!(raw.contains("board_rank: n\n"), "{raw}");
        let meta = ChangeMeta::from_text(Some(&raw)).expect("meta parses");
        assert_eq!(meta.reviewed_tasks_total, Some(5));
        assert_eq!(meta.reviewed_scope.len(), 1);
        assert_eq!(meta.reviewed_scope[0].path, "crates/a/src/lib.rs");
    }

    #[test]
    fn stamp_refuses_on_corrupt_meta_without_writing() {
        // 沿 set_board_rank 的 fail-closed gate：壞 metadata 不得被疊寫。
        const BAD: &str = ": : :\n\t bad yaml [unclosed\n";
        let store = TestStore::with_meta("demo", BAD);
        store.put_artifact("demo", "tasks.md", TASKS_5_DONE);
        add_round(&REVIEW, &store, "demo", CLEAN_ROUND).expect("round");
        let err = stamp_demo(&store, false).expect_err("corrupt meta must refuse");
        assert!(
            err.to_string().contains("speclink/changes/demo/.meta.yaml"),
            "error must name the metadata file: {err}"
        );
        assert_eq!(store.meta("demo"), BAD);
        assert_eq!(*store.meta_writes.borrow(), 0);
        assert!(store.artifact_exists("demo", REVIEW_DOC), "ticket must survive refusal");
    }

    // --- design D4a：scope 注入蓋章（remote 承載）---

    #[test]
    fn stamp_with_scope_stamps_using_provided_entries() {
        // D4a：工作樹持有者（remote CLI）預算好的 (path, hash) 直接入章，server
        // 不重算；亂序提交仍按 path 排序落章（決定性）。
        let store = store_with_change();
        store.put_artifact("demo", "tasks.md", TASKS_5_DONE);
        add_round(&REVIEW, &store, "demo", ROUND_1).expect("round with findings");
        add_round(&REVIEW, &store, "demo", CLEAN_ROUND).expect("clean round");
        let entries = vec![
            scope_entry("crates/b/src/util.rs", &content_fingerprint(FILE_B)),
            scope_entry("crates/a/src/lib.rs", &content_fingerprint(FILE_A)),
        ];
        stamp_with_scope(&REVIEW, &store, "demo", false, Some("Rev <r@example.com>"), Some("claude"), None, entries, vec![])
            .expect("provided-scope stamp");
        assert!(!store.artifact_exists("demo", REVIEW_DOC), "ticket must be deleted");
        let meta = ChangeMeta::from_text(Some(&store.meta("demo"))).expect("meta parses");
        let paths: Vec<&str> = meta.reviewed_scope.iter().map(|e| e.path.as_str()).collect();
        assert_eq!(paths, ["crates/a/src/lib.rs", "crates/b/src/util.rs"]);
        assert_eq!(meta.reviewed_scope[0].hash, content_fingerprint(FILE_A));
        assert_eq!(meta.reviewed_tasks_total, Some(5));
    }

    #[test]
    fn stamp_with_scope_rejects_path_set_mismatch_without_writing() {
        // D4a：提交 path 集合與工單各輪 Scope 聯集不完全相等（CAS 式保護——
        // 工單在讀取後被追加輪次）→ 拒絕並指名差集，工單與 meta 皆不動。
        let store = store_with_change();
        store.put_artifact("demo", "tasks.md", TASKS_5_DONE);
        add_round(&REVIEW, &store, "demo", ROUND_1).expect("round"); // 聯集：a + b
        let missing = vec![scope_entry("crates/a/src/lib.rs", &content_fingerprint(FILE_A))];
        let err = stamp_with_scope(&REVIEW, &store, "demo", true, None, None, None, missing, vec![])
            .expect_err("missing path must refuse");
        assert!(err.to_string().contains("crates/b/src/util.rs"), "must name the gap: {err}");
        let extra = vec![
            scope_entry("crates/a/src/lib.rs", &content_fingerprint(FILE_A)),
            scope_entry("crates/b/src/util.rs", &content_fingerprint(FILE_B)),
            scope_entry("crates/c/extra.rs", &content_fingerprint("x")),
        ];
        let err = stamp_with_scope(&REVIEW, &store, "demo", true, None, None, None, extra, vec![])
            .expect_err("extra path must refuse");
        assert!(err.to_string().contains("crates/c/extra.rs"), "must name the extra: {err}");
        assert_eq!(*store.meta_writes.borrow(), 0);
        assert!(store.artifact_exists("demo", REVIEW_DOC), "ticket must survive refusal");
    }

    #[test]
    fn stamp_with_scope_rejects_duplicate_paths_without_writing() {
        // D4a 的集合相等是「集合」——同一 path 提交兩份雜湊時差集皆空而矇混過關，
        // 章會落兩筆同 path，freshness 逐筆比對必有一筆不符 → 該章永遠 stale。
        let store = store_with_change();
        store.put_artifact("demo", "tasks.md", TASKS_5_DONE);
        add_round(&REVIEW, &store, "demo", CLEAN_ROUND).expect("round"); // 聯集：a
        let dupes = vec![
            scope_entry("crates/a/src/lib.rs", &content_fingerprint(FILE_A)),
            scope_entry("crates/a/src/lib.rs", &content_fingerprint("tampered")),
        ];
        let err = stamp_with_scope(&REVIEW, &store, "demo", true, None, None, None, dupes, vec![])
            .expect_err("duplicate path must refuse");
        assert!(err.to_string().contains("crates/a/src/lib.rs"), "must name the dupe: {err}");
        assert_eq!(*store.meta_writes.borrow(), 0);
        assert!(store.artifact_exists("demo", REVIEW_DOC), "ticket must survive refusal");
    }

    fn scope_entry(path: &str, hash: &str) -> crate::model::ReviewedScopeEntry {
        crate::model::ReviewedScopeEntry { path: path.to_string(), hash: hash.to_string() }
    }

    #[test]
    fn stamp_with_scope_accepts_a_declared_missing_partition() {
        // 引擎死檔卡章的 remote 面（Round 5 必修）：server 無工作樹，檔案是否
        // 仍存在只有 checkout 持有者知道——client 明示宣告 missing，server 驗
        // 「provided ∪ missing ＝聯集且不相交」後放行，章只錨仍存在的檔。
        let store = store_with_change();
        store.put_artifact("demo", "tasks.md", TASKS_5_DONE);
        add_round(&REVIEW, &store, "demo", ROUND_1).expect("round: a + b");
        add_round(&REVIEW, &store, "demo", CLEAN_ROUND).expect("clean round");
        let entries = vec![scope_entry("crates/a/src/lib.rs", &content_fingerprint(FILE_A))];
        stamp_with_scope(
            &REVIEW,
            &store,
            "demo",
            false,
            None,
            None,
            None,
            entries,
            vec!["crates/b/src/util.rs".into()],
        )
        .expect("declared-missing partition must stamp");
        let meta = ChangeMeta::from_text(Some(&store.meta("demo"))).expect("meta parses");
        let paths: Vec<&str> = meta.reviewed_scope.iter().map(|e| e.path.as_str()).collect();
        assert_eq!(paths, vec!["crates/a/src/lib.rs"], "declared-missing path must not anchor");
    }

    #[test]
    fn stamp_with_scope_rejects_bad_missing_declarations() {
        // 分割不成立即拒：missing 與 provided 重疊、宣告聯集外的路徑、或宣告到
        // 一個不剩——工單與 meta 皆不動。
        let store = store_with_change();
        store.put_artifact("demo", "tasks.md", TASKS_5_DONE);
        add_round(&REVIEW, &store, "demo", CLEAN_ROUND).expect("round"); // 聯集：a
        let a_entry = || vec![scope_entry("crates/a/src/lib.rs", &content_fingerprint(FILE_A))];
        let err = stamp_with_scope(
            &REVIEW,
            &store,
            "demo",
            true,
            None,
            None,
            None,
            a_entry(),
            vec!["crates/a/src/lib.rs".into()],
        )
        .expect_err("overlap must refuse");
        assert!(err.to_string().contains("crates/a/src/lib.rs"), "names the overlap: {err}");
        let err =
            stamp_with_scope(&REVIEW, &store, "demo", true, None, None, None, a_entry(), vec!["not/in/union.rs".into()])
                .expect_err("outside-union declaration must refuse");
        assert!(err.to_string().contains("not/in/union.rs"), "names the stray: {err}");
        let err =
            stamp_with_scope(&REVIEW, &store, "demo", true, None, None, None, vec![], vec!["crates/a/src/lib.rs".into()])
                .expect_err("empty remainder must refuse");
        assert!(err.to_string().contains("crates/a/src/lib.rs"), "names the gone files: {err}");
        assert_eq!(*store.meta_writes.borrow(), 0);
        assert!(store.artifact_exists("demo", REVIEW_DOC), "ticket must survive refusals");
    }

    #[test]
    fn stamp_quotes_scope_scalars_so_yaml_metacharacters_survive() {
        // path 以未引號純量寫出時，「空白＋#」會被當註解截斷（該檔永遠 stale），
        // 而 `@`／`*`／`&`／`!` 開頭讓整份 .meta.yaml 解析失敗——之後所有
        // 動詞對該 change fail-closed。寫入端負責引號。
        let store = store_with_change();
        store.put_artifact("demo", "tasks.md", TASKS_5_DONE);
        add_round(&REVIEW, &store, "demo", "**Scope**: src/@odd #1.rs\n").expect("round");
        let repo: &[(&str, &str)] = &[("src/@odd #1.rs", FILE_A)];
        stamp(&REVIEW, &store, "demo", false, None, None, None, &files(repo), &present(repo)).expect("stamp");
        let raw = store.meta("demo");
        let meta = ChangeMeta::from_text(Some(&raw)).expect("re-parse must survive: {raw}");
        assert_eq!(meta.reviewed_scope.len(), 1);
        assert_eq!(meta.reviewed_scope[0].path, "src/@odd #1.rs", "path round-trips: {raw}");
        assert_eq!(meta.reviewed_scope[0].hash, content_fingerprint(FILE_A));
    }

    #[test]
    fn restamp_strips_a_scope_block_containing_blank_lines() {
        // 手改過的 meta 可能在 reviewed_scope 區塊裡留空行；把空行當區塊結束會
        // 讓其後的縮排項原樣留下，重蓋後成「mapping 接孤立縮排序列」而解析不能。
        let old = "schema: spec-driven\nreviewed_at: 2026-07-10\nreviewed_tasks_total: 3\nreviewed_scope:\n  - path: old/a.rs\n    hash: dead\n\n  - path: old/b.rs\n    hash: beef\ncreated: 2026-07-01\n";
        let store = TestStore::with_meta("demo", old);
        store.put_artifact("demo", "tasks.md", TASKS_5_DONE);
        add_round(&REVIEW, &store, "demo", CLEAN_ROUND).expect("round");
        stamp_demo(&store, false).expect("re-stamp");
        let raw = store.meta("demo");
        assert!(!raw.contains("old/a.rs"), "stale scope must be gone: {raw}");
        assert!(!raw.contains("old/b.rs"), "stale scope must be gone across the blank: {raw}");
        assert!(raw.contains("created: 2026-07-01\n"), "unrelated fields survive: {raw}");
        let meta = ChangeMeta::from_text(Some(&raw)).expect("re-stamped meta must still parse");
        assert_eq!(meta.reviewed_scope.len(), 1);
    }

    #[test]
    fn stamp_reports_unreadable_scope_files_without_claiming_they_are_missing() {
        // read_file 回 None 是 I/O 失敗（如 EACCES；非 UTF-8 不是讀取失敗，走位
        // 元組指紋）——說成「不存在」會把人送去找一個明明還在的檔。
        let store = store_with_change();
        store.put_artifact("demo", "tasks.md", TASKS_5_DONE);
        add_round(&REVIEW, &store, "demo", "**Scope**: assets/logo.png\n").expect("round");
        let err = stamp(&REVIEW, &store, "demo", false, None, None, None, &files(&[]), &|_: &str| true)
            .expect_err("must refuse");
        let msg = err.to_string();
        assert!(msg.contains("assets/logo.png"), "names the file: {msg}");
        assert!(
            !msg.contains("does not exist"),
            "must not assert absence it cannot know: {msg}"
        );
    }

    #[test]
    fn stamp_records_byte_hash_for_non_utf8_scope_and_freshness_tracks_bytes() {
        // spec Scenario「非 UTF-8 scope 檔可蓋章」＋「蓋章後 binary 內容變動失效」：
        // reviewed_scope 記原始位元組 SHA-256；失效判定共用同一分流。
        let store = store_with_change();
        store.put_artifact("demo", "tasks.md", TASKS_5_DONE);
        add_round(&REVIEW, &store, "demo", "**Scope**: assets/logo.png\n").expect("round");
        let repo: &[(&str, &[u8])] = &[("assets/logo.png", BIN_A)];
        stamp(&REVIEW, &store, "demo", false, None, None, None, &byte_files(repo), &byte_present(repo))
            .expect("a present non-UTF-8 scope file must stamp");
        let meta = ChangeMeta::from_text(Some(&store.meta("demo"))).expect("meta parses");
        // 位元組規則本身由 content_fingerprint_bytes 的 golden 測試釘住；這裡釘
        // 站別 wiring：章欄位記的就是分流入口算出的值。
        assert_eq!(meta.reviewed_scope[0].hash, content_fingerprint_bytes(BIN_A));
        let counts = code_counts(5, 5);
        assert_eq!(freshness(&REVIEW, &meta, &counts, &byte_files(repo)), Freshness::Fresh);
        const BIN_A_FLIPPED: &[u8] = &[0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0xFF, 0x01];
        let changed: &[(&str, &[u8])] = &[("assets/logo.png", BIN_A_FLIPPED)];
        assert_eq!(freshness(&REVIEW, &meta, &counts, &byte_files(changed)), Freshness::Stale);
    }

    #[test]
    fn stamp_survives_identity_and_agent_strings_carrying_yaml_indicators() {
        // `--agent "codex: cli"`、含 `#` 的 git user.name、或帶換行的身分字串以
        // 純量直寫會注入欄位或整份炸掉——而工單已在同一步刪除，無從回復。
        // 沿 started_* 的既有 clean() 紀律：控制字元壓平、危險純量加引號。
        let store = store_with_change();
        store.put_artifact("demo", "tasks.md", TASKS_5_DONE);
        add_round(&REVIEW, &store, "demo", CLEAN_ROUND).expect("round");
        stamp(
            &REVIEW,
            &store,
            "demo",
            false,
            Some("Rev: the #1 <r@example.com>\nboard_rank: injected"),
            Some("codex: cli"),
            None,
            &files(REPO),
            &present(REPO),
        )
        .expect("stamp");
        let raw = store.meta("demo");
        let meta = ChangeMeta::from_text(Some(&raw)).expect("meta must still parse: {raw}");
        assert_eq!(meta.reviewed_with.as_deref(), Some("codex: cli"), "{raw}");
        assert!(
            meta.reviewed_by.as_deref().is_some_and(|by| by.starts_with("Rev: the #1")),
            "identity round-trips: {raw}"
        );
        assert!(!raw.contains("\nboard_rank: injected"), "no field injection: {raw}");
    }

    #[test]
    fn stamp_with_scope_survives_a_hash_carrying_a_newline() {
        // 提交的 hash 未經文法驗證（server 不重算），換行會讓雙引號純量跨行、
        // 續行落在第 0 欄 → meta 解析不能。
        let store = store_with_change();
        store.put_artifact("demo", "tasks.md", TASKS_5_DONE);
        add_round(&REVIEW, &store, "demo", CLEAN_ROUND).expect("round");
        let entries = vec![scope_entry("crates/a/src/lib.rs", "dead\nbeef: injected")];
        stamp_with_scope(&REVIEW, &store, "demo", false, None, None, None, entries, vec![]).expect("stamp");
        let raw = store.meta("demo");
        ChangeMeta::from_text(Some(&raw)).expect("meta must still parse: {raw}");
        assert!(!raw.contains("\nbeef: injected"), "no field injection: {raw}");
    }

    #[test]
    fn restamp_strips_a_top_level_scope_sequence() {
        // `reviewed_scope:` 之下的序列項在第 0 欄也是合法 YAML；只認縮排區塊會把
        // `- path:` 留下，重蓋後 meta 成 mapping 混 sequence、之後所有動詞 fail-closed。
        let old = "schema: spec-driven\nreviewed_at: 2026-07-10\nreviewed_tasks_total: 3\nreviewed_scope:\n- path: old/file.rs\n  hash: deadbeef\n";
        let store = TestStore::with_meta("demo", old);
        store.put_artifact("demo", "tasks.md", TASKS_5_DONE);
        add_round(&REVIEW, &store, "demo", CLEAN_ROUND).expect("round");
        stamp_demo(&store, false).expect("re-stamp");
        let raw = store.meta("demo");
        assert!(!raw.contains("old/file.rs"), "stale scope sequence must be gone: {raw}");
        let meta = ChangeMeta::from_text(Some(&raw)).expect("re-stamped meta must still parse");
        assert_eq!(meta.reviewed_scope.len(), 1);
        assert_eq!(meta.reviewed_scope[0].path, "crates/a/src/lib.rs");
    }

    #[test]
    fn add_round_rejects_scope_paths_that_escape_the_repo_root() {
        // Scope 是指紋讀檔的路徑來源，而讀檔以 `root.join(p)` 解析——絕對路徑會
        // 取代 root、`..` 會往上爬。remote 模式的工單來自 server，等於由 server
        // 指定 client 讀哪個本機檔，故守門落在文法層（stdin 與工單解析共用）。
        let store = store_with_change();
        for bad in [
            "**Scope**: /etc/passwd\n",
            "**Scope**: ../../../etc/passwd\n",
            "**Scope**: crates/../../secrets.rs\n",
            "**Scope**: C:\\Windows\\win.ini\n",
        ] {
            let Err(err) = add_round(&REVIEW, &store, "demo", bad) else {
                panic!("scope {bad:?} must be rejected");
            };
            assert!(
                err.to_string().contains("repo-root relative"),
                "error must explain the requirement: {err}"
            );
        }
        assert_eq!(*store.artifact_writes.borrow(), 0, "refusal must not write");
    }

    // --- spec「審查工單的建立與追加」：structured rounds（Phase／Patch 成對）---

    fn structured_round(phase: &str, hex: &str) -> String {
        format!(
            "**Phase**: {phase}\n**Patch**: sha256:{hex}\n**Scope**: src/lib.rs\n\n- [CRITICAL] src/lib.rs — unwrap on user input\n"
        )
    }

    #[test]
    fn structured_discovery_round_parses_phase_and_patch_hash() {
        // spec Scenario「首輪建立 structured discovery 工單」的解析核心。
        let store = store_with_change();
        let hex = "a".repeat(64);
        add_round(&REVIEW, &store, "demo", &structured_round("discovery", &hex)).expect("structured round");
        let ticket = show(&REVIEW, &store, "demo").expect("ticket parses");
        let round = &ticket.rounds[0];
        assert_eq!(round.phase, Some(RoundPhase::Discovery));
        assert_eq!(round.patch_hash.as_deref(), Some(format!("sha256:{hex}").as_str()));
        // 原文帶 phase／patch 行（人眼工單）。
        let doc = store.read_artifact("demo", REVIEW_DOC).expect("ticket doc");
        assert!(doc.contains("**Phase**: discovery"), "{doc}");
        assert!(doc.contains(&format!("**Patch**: sha256:{hex}")), "{doc}");
    }

    #[test]
    fn structured_round_rejects_unpaired_or_malformed_fields_without_writing() {
        // spec Scenario「phase 與 patch 必須成對」＋格式驗證：兩欄只出現其一、
        // phase token 無效、hash 非 64 lowercase hex → 非零拒絕且工單零寫入。
        let store = store_with_change();
        let hex = "a".repeat(64);
        for bad in [
            format!("**Phase**: discovery\n**Scope**: src/lib.rs\n"),
            format!("**Patch**: sha256:{hex}\n**Scope**: src/lib.rs\n"),
            structured_round("exploration", &hex),
            structured_round("discovery", "zz"),
            structured_round("discovery", &"A".repeat(64)),
            format!("**Phase**: discovery\n**Patch**: {hex}\n**Scope**: src/lib.rs\n"),
        ] {
            assert!(add_round(&REVIEW, &store, "demo", &bad).is_err(), "content {bad:?} must be rejected");
        }
        assert_eq!(*store.artifact_writes.borrow(), 0, "refusals must not write");
        assert!(!store.artifact_exists("demo", REVIEW_DOC));
    }

    #[test]
    fn second_discovery_is_rejected_after_a_structured_round() {
        // spec Scenario「第二個 discovery 被拒絕」：後續輪只能是 validation，
        // 工單位元級不變。
        let store = store_with_change();
        let hex = "a".repeat(64);
        add_round(&REVIEW, &store, "demo", &structured_round("discovery", &hex)).expect("round 1");
        let before = store.read_artifact("demo", REVIEW_DOC).expect("ticket");
        let err = add_round(&REVIEW, &store, "demo", &structured_round("discovery", &"b".repeat(64)))
            .expect_err("a second discovery must be rejected");
        assert!(err.to_string().contains("validation"), "error explains the sequence: {err}");
        assert_eq!(store.read_artifact("demo", REVIEW_DOC).as_deref(), Some(before.as_str()));
    }

    #[test]
    fn validation_appends_after_structured_and_legacy_tickets() {
        // spec Scenario「追加 validation 不改寫既有輪」＋「legacy ticket 後 SHALL
        // 能追加 validation round」。
        let store = store_with_change();
        add_round(&REVIEW, &store, "demo", &structured_round("discovery", &"a".repeat(64))).expect("r1");
        let before = store.read_artifact("demo", REVIEW_DOC).expect("ticket");
        let round =
            add_round(&REVIEW, &store, "demo", &structured_round("validation", &"b".repeat(64))).expect("r2");
        assert_eq!(round, 2);
        let after = store.read_artifact("demo", REVIEW_DOC).expect("ticket");
        assert!(after.starts_with(&before), "append-only across structured rounds");
        let ticket = show(&REVIEW, &store, "demo").expect("parses");
        assert_eq!(ticket.last_round().phase, Some(RoundPhase::Validation));

        let legacy_store = store_with_change();
        add_round(&REVIEW, &legacy_store, "demo", ROUND_1).expect("legacy r1");
        add_round(&REVIEW, &legacy_store, "demo", &structured_round("validation", &"c".repeat(64)))
            .expect("validation may follow a legacy ticket");
    }

    #[test]
    fn validation_is_rejected_on_a_fresh_ticket() {
        // 無任何輪次可驗收：首輪 validation 拒絕、零寫入。
        let store = store_with_change();
        let err = add_round(&REVIEW, &store, "demo", &structured_round("validation", &"a".repeat(64)))
            .expect_err("fresh-ticket validation must be rejected");
        assert!(err.to_string().contains("discovery"), "error names the required phase: {err}");
        assert_eq!(*store.artifact_writes.borrow(), 0);
    }

    #[test]
    fn legacy_round_parses_with_null_phase_and_patch() {
        // spec Scenario「legacy round 保持相容」：兩欄缺席解析為 None，既有行為不變。
        let store = store_with_change();
        add_round(&REVIEW, &store, "demo", ROUND_1).expect("legacy round");
        let ticket = show(&REVIEW, &store, "demo").expect("parses");
        assert_eq!(ticket.rounds[0].phase, None);
        assert_eq!(ticket.rounds[0].patch_hash, None);
    }

    // --- spec「審查工單的建立與追加」：套用規則記錄（`**Rules**:`／`**Rule**:`）---

    /// discovery 輪：Phase／Patch 之後接 `rules` 這幾行規則記錄，再接 Scope 與一條 finding。
    fn discovery_with_rules(rules: &str) -> String {
        format!(
            "**Phase**: discovery\n**Patch**: sha256:{}\n{rules}**Scope**: src/lib.rs\n\n\
             - [WARNING] src/lib.rs — possible Feature Envy\n",
            "a".repeat(64)
        )
    }

    fn rules(
        baseline: crate::config::ReviewBaseline,
        critical: &[&str],
        warning: &[&str],
        suggestion: &[&str],
    ) -> crate::config::ReviewConfig {
        let list = |l: &[&str]| l.iter().map(|s| s.to_string()).collect();
        crate::config::ReviewConfig {
            baseline,
            critical: list(critical),
            warning: list(warning),
            suggestion: list(suggestion),
        }
    }

    #[test]
    fn discovery_round_records_applied_rules() {
        // spec Scenario「首輪記錄套用規則」：三行規則記錄逐字落進 Round 1，
        // 解析成 baseline 與依嚴重度分組的規則原文。
        let store = store_with_change();
        let lines = "**Rules**: extend\n\
                     **Rule**: CRITICAL 所有 SQL 一律用參數化查詢，不得用字串拼接\n\
                     **Rule**: WARNING 新增的公開 API 要有對應的測試\n";
        add_round(&REVIEW, &store, "demo", &discovery_with_rules(lines)).expect("round with rules");
        let doc = store.read_artifact("demo", REVIEW_DOC).expect("ticket");
        assert!(doc.contains(lines), "rule lines are carried verbatim: {doc}");
        let ticket = show(&REVIEW, &store, "demo").expect("parses");
        assert_eq!(
            ticket.rounds[0].rules,
            Some(rules(
                crate::config::ReviewBaseline::Extend,
                &["所有 SQL 一律用參數化查詢，不得用字串拼接"],
                &["新增的公開 API 要有對應的測試"],
                &[],
            ))
        );
    }

    #[test]
    fn rule_text_is_trimmed_and_keeps_its_order_within_a_severity() {
        // design D2：同一嚴重度內依出現順序保留；原文去頭尾空白。
        let store = store_with_change();
        let lines = "**Rules**: replace\n\
                     **Rule**: CRITICAL   不得把金鑰或密碼寫死在程式碼裡  \n\
                     **Rule**: SUGGESTION 偏好以提早返回取代深層巢狀\n\
                     **Rule**: CRITICAL 所有 SQL 一律用參數化查詢，不得用字串拼接\n";
        add_round(&REVIEW, &store, "demo", &discovery_with_rules(lines)).expect("round with rules");
        let ticket = show(&REVIEW, &store, "demo").expect("parses");
        assert_eq!(
            ticket.rounds[0].rules,
            Some(rules(
                crate::config::ReviewBaseline::Replace,
                &["不得把金鑰或密碼寫死在程式碼裡", "所有 SQL 一律用參數化查詢，不得用字串拼接"],
                &[],
                &["偏好以提早返回取代深層巢狀"],
            ))
        );
    }

    #[test]
    fn rounds_without_rule_lines_parse_with_no_rules() {
        // 兩種行皆選填：structured 與 legacy 輪不帶規則記錄時 rules 為 None。
        let store = store_with_change();
        add_round(&REVIEW, &store, "demo", &structured_round("discovery", &"a".repeat(64))).expect("r1");
        add_round(&REVIEW, &store, "demo", &structured_round("validation", &"b".repeat(64))).expect("r2");
        let ticket = show(&REVIEW, &store, "demo").expect("parses");
        assert!(ticket.rounds.iter().all(|r| r.rules.is_none()));

        let legacy = store_with_change();
        add_round(&REVIEW, &legacy, "demo", ROUND_1).expect("legacy round");
        assert_eq!(show(&REVIEW, &legacy, "demo").expect("parses").rounds[0].rules, None);
    }

    #[test]
    fn malformed_rule_records_are_rejected_without_writing() {
        // spec Example「拒絕的規則記錄」：每列各自被拒絕，stderr 點名該行的問題，
        // 工單零寫入。
        let cases: &[(&str, &[&str])] = &[
            ("**Rules**: Extend\n", &["extend", "replace"]),
            ("**Rules**: extend\n**Rules**: extend\n", &["multiple `**Rules**:`"]),
            ("**Rule**: WARNING 要有測試\n", &["`**Rules**:`"]),
            ("**Rules**: extend\n**Rule**: NOTE 要有測試\n", &["CRITICAL", "WARNING", "SUGGESTION"]),
            ("**Rules**: replace\n**Rule**: CRITICAL\n", &["rule text"]),
        ];
        for (lines, expected) in cases {
            let store = store_with_change();
            let err = add_round(&REVIEW, &store, "demo", &discovery_with_rules(lines))
                .expect_err("malformed rule record must be rejected");
            assert!(
                err.downcast_ref::<crate::command::InvalidContent>().is_some(),
                "{lines:?} is a caller content error: {err}"
            );
            for word in *expected {
                assert!(err.to_string().contains(word), "{lines:?}: error must mention {word:?}: {err}");
            }
            assert_eq!(*store.artifact_writes.borrow(), 0, "{lines:?}: refusal must not write");
        }
    }

    #[test]
    fn rule_record_edge_values_fail_closed() {
        // sharp-edges 檢查（任務 1.3）：大小寫不符的 severity、空值、只有空白的原文
        // （含全形空白）都拒絕且零寫入。
        for lines in [
            "**Rules**: extend\n**Rule**: critical 要有測試\n",
            "**Rules**:\n",
            "**Rules**: extend\n**Rule**:\n",
            "**Rules**: extend\n**Rule**: WARNING \u{3000} \n",
        ] {
            let store = store_with_change();
            assert!(
                add_round(&REVIEW, &store, "demo", &discovery_with_rules(lines)).is_err(),
                "{lines:?} must be rejected"
            );
            assert_eq!(*store.artifact_writes.borrow(), 0, "{lines:?}: refusal must not write");
        }
    }

    #[test]
    fn rule_record_whitespace_crlf_and_duplicates_have_defined_results() {
        // sharp-edges 檢查（任務 1.3）：
        // - 冒號後無空白、token 前後空白與全形空白（Unicode 空白）照 trim 處理；
        // - severity 與原文之間的全形空白也算分隔；原文內部的全形空白保留；
        // - CRLF 行尾不殘留 `\r`；
        // - 相同的規則行照記錄保留兩條（config 清單本身允許重複）。
        let store = store_with_change();
        let lines = "**Rules**:replace\u{3000}\r\n\
                     **Rule**: CRITICAL\u{3000}金鑰\u{3000}不得寫死\r\n\
                     **Rule**: WARNING 要有測試\r\n\
                     **Rule**: WARNING 要有測試\r\n";
        add_round(&REVIEW, &store, "demo", &discovery_with_rules(lines)).expect("round with rules");
        let ticket = show(&REVIEW, &store, "demo").expect("parses");
        assert_eq!(
            ticket.rounds[0].rules,
            Some(rules(
                crate::config::ReviewBaseline::Replace,
                &["金鑰\u{3000}不得寫死"],
                &["要有測試", "要有測試"],
                &[],
            ))
        );

        // 前綴本身區分大小寫：`**rules**:` 與 `**phase**:` 一樣是一般文字行，不算記錄。
        let prose = store_with_change();
        add_round(&REVIEW, &prose, "demo", &discovery_with_rules("**rules**: extend\n")).expect("prose line");
        assert_eq!(show(&REVIEW, &prose, "demo").expect("parses").rounds[0].rules, None);
    }

    #[test]
    fn rule_records_are_rejected_outside_a_discovery_round() {
        // spec Scenario「規則記錄只能出現在 discovery 輪」：validation 輪與 legacy 輪
        // 帶 `**Rules**:` 都拒絕，既有工單位元級不變。
        let store = store_with_change();
        add_round(&REVIEW, &store, "demo", &structured_round("discovery", &"a".repeat(64))).expect("r1");
        let before = store.read_artifact("demo", REVIEW_DOC).expect("ticket");
        let validation = format!(
            "**Phase**: validation\n**Patch**: sha256:{}\n**Rules**: extend\n**Scope**: src/lib.rs\n",
            "b".repeat(64)
        );
        let legacy = "**Rules**: extend\n**Scope**: src/lib.rs\n";
        for content in [validation.as_str(), legacy] {
            let err = add_round(&REVIEW, &store, "demo", content)
                .expect_err("rules outside discovery must be rejected");
            assert!(err.to_string().contains("discovery"), "error names the discovery round: {err}");
            assert_eq!(store.read_artifact("demo", REVIEW_DOC).as_deref(), Some(before.as_str()));
        }
    }

    #[test]
    fn round_to_json_carries_the_rules_object() {
        // design D3：`rules` 序列化為 { baseline, critical, warning, suggestion }，
        // 沒有記錄的輪為明確 null（另見檔首的 wire 形狀測試）。
        let store = store_with_change();
        let lines = "**Rules**: replace\n**Rule**: SUGGESTION 偏好以提早返回取代深層巢狀\n";
        add_round(&REVIEW, &store, "demo", &discovery_with_rules(lines)).expect("r1");
        add_round(&REVIEW, &store, "demo", &structured_round("validation", &"b".repeat(64))).expect("r2");
        let ticket = show(&REVIEW, &store, "demo").expect("parses");
        assert_eq!(
            ticket.rounds[0].to_json()["rules"],
            serde_json::json!({
                "baseline": "replace",
                "critical": [],
                "warning": [],
                "suggestion": ["偏好以提早返回取代深層巢狀"],
            })
        );
        let last = ticket.last_round().to_json();
        assert!(last.as_object().expect("object").contains_key("rules"), "rules key is always present");
        assert_eq!(last["rules"], serde_json::Value::Null);
    }

    // --- spec「內容指紋錨與失效判定」---

    #[test]
    fn content_fingerprint_normalizes_crlf_and_detects_change() {
        // 行尾 CRLF→LF 正規化後雜湊（git autocrlf 環境不誤降級）；內容不同則不同。
        assert_eq!(content_fingerprint("a\r\nb\r\n"), content_fingerprint("a\nb\n"));
        assert_ne!(content_fingerprint("a\nb\n"), content_fingerprint("a\nc\n"));
        let hex = content_fingerprint("");
        assert_eq!(hex.len(), 64, "sha-256 hex digest");
        assert!(hex.chars().all(|c| c.is_ascii_hexdigit()));
    }

    #[test]
    fn content_fingerprint_bytes_branches_on_utf8_readability() {
        // spec Example「指紋分流表」三列：UTF-8(LF)＝既有文字規則、UTF-8(CRLF)
        // 與同內容 LF 版雜湊相同、非 UTF-8 位元組＝原始位元組 SHA-256。
        assert_eq!(content_fingerprint_bytes(FILE_A.as_bytes()), content_fingerprint(FILE_A));
        assert_eq!(content_fingerprint_bytes(b"a\r\nb\r\n"), content_fingerprint("a\nb\n"));
        let png: &[u8] = &[0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0xFF, 0x00];
        let raw_sha = {
            use sha2::{Digest, Sha256};
            format!("{:x}", Sha256::digest(png))
        };
        assert_eq!(content_fingerprint_bytes(png), raw_sha, "no line-ending normalization");
    }

    /// 指紋的對照資料（user-documentation「SDK 文件說明伺服端匯入、釋放認領的掛鉤與蓋章指紋」）：
    /// SDK 文件的 JS 指紋函式對同樣三份位元組要得到同樣的值，Node 的 host.spec.ts 釘同一張表。
    const FINGERPRINT_SAMPLES: [(&[u8], &str); 3] = [
        // 開頭有 BOM 的 UTF-8：BOM 保留，不剝掉。
        (b"\xEF\xBB\xBFhello\n", "42c1e65b2c948bb754efb6ac171319d6e97ecb3d9afd4f20bd91b3ded25183c0"),
        // 行尾是 CRLF 的文字：換成 LF 後再算。
        (b"line one\r\nline two\r\n", "e9024f1a07d29d52ad3aa5e1a18e94db1f3a9fd32b89e39d47c472cd99071e13"),
        // 不是 UTF-8：原始位元組，裡面的 CR LF 不換。
        (&[0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0xFF, 0x00], "dbe1f5fa9495a8b8cfbc43377e7436cd26c273696b8807d3737633994c9760d2"),
    ];

    #[test]
    fn content_fingerprint_bytes_gives_the_values_the_sdk_docs_pin() {
        for (bytes, want) in FINGERPRINT_SAMPLES {
            assert_eq!(content_fingerprint_bytes(bytes), want, "{bytes:?}");
        }
    }

    #[test]
    fn content_fingerprint_bytes_boundaries_bom_empty_and_type_flip() {
        // 分流邊界：BOM 與空位元組都是合法 UTF-8（走文字規則）；蓋章後檔案在
        // 文字↔binary 間轉換，指紋必變 → 失效判定 stale（兩個方向各釘一次）。
        assert_eq!(content_fingerprint_bytes(b"\xEF\xBB\xBFa\r\n"), content_fingerprint("\u{feff}a\n"));
        assert_eq!(content_fingerprint_bytes(b""), content_fingerprint(""));
        let path = "crates/a/src/lib.rs";
        let counts = code_counts(5, 5);
        let text_stamped = stamped_meta(5, &[(path, &content_fingerprint(FILE_A))]);
        let now_binary: &[(&str, &[u8])] = &[(path, BIN_A)];
        assert_eq!(
            freshness(&REVIEW, &text_stamped, &counts, &byte_files(now_binary)),
            Freshness::Stale,
            "text stamp, file turned binary"
        );
        let bin_stamped = stamped_meta(5, &[(path, &content_fingerprint_bytes(BIN_A))]);
        assert_eq!(
            freshness(&REVIEW, &bin_stamped, &counts, &files(&[(path, FILE_A)])),
            Freshness::Stale,
            "binary stamp, file turned text"
        );
    }

    /// 帶完整章的 meta：tasks_total 任務錨＋entries 內容錨。
    fn stamped_meta(tasks_total: usize, entries: &[(&str, &str)]) -> ChangeMeta {
        let mut y = format!(
            "schema: spec-driven\nreviewed_at: 2026-08-01\nreviewed_by: Rev <r@example.com>\nreviewed_with: claude\nreviewed_tasks_total: {tasks_total}\nreviewed_scope:\n"
        );
        for (p, h) in entries {
            y.push_str(&format!("  - path: {p}\n    hash: {h}\n"));
        }
        ChangeMeta::from_text(Some(&y)).expect("meta parses")
    }

    #[test]
    fn freshness_all_anchors_match_is_fresh() {
        let h = content_fingerprint(FILE_A);
        let meta = stamped_meta(5, &[("crates/a/src/lib.rs", h.as_str())]);
        assert_eq!(freshness(&REVIEW, &meta, &code_counts(5, 5), &files(REPO)), Freshness::Fresh);
    }

    #[test]
    fn freshness_modified_scope_file_is_stale() {
        // spec Example「指紋比對」：檔案追加一行 → 現值雜湊不為 H1 → stale。
        let h1 = content_fingerprint(FILE_A);
        let meta = stamped_meta(5, &[("crates/a/src/lib.rs", h1.as_str())]);
        let grown = format!("{FILE_A}fn extra() {{}}\n");
        let now = [("crates/a/src/lib.rs", grown.as_str())];
        assert_eq!(freshness(&REVIEW, &meta, &code_counts(5, 5), &files(&now)), Freshness::Stale);
    }

    #[test]
    fn freshness_missing_scope_file_is_stale() {
        // spec：任一 scope 檔內容雜湊不符「含檔案已不存在」→ stale。
        let h = content_fingerprint(FILE_A);
        let meta = stamped_meta(5, &[("crates/a/src/lib.rs", h.as_str())]);
        assert_eq!(freshness(&REVIEW, &meta, &code_counts(5, 5), &files(&[])), Freshness::Stale);
    }

    #[test]
    fn freshness_line_ending_change_stays_fresh() {
        // spec Scenario「行尾差異不觸發失效」：LF → CRLF 仍 fresh。
        let h = content_fingerprint(FILE_A);
        let meta = stamped_meta(5, &[("crates/a/src/lib.rs", h.as_str())]);
        let crlf = FILE_A.replace('\n', "\r\n");
        let now = [("crates/a/src/lib.rs", crlf.as_str())];
        assert_eq!(freshness(&REVIEW, &meta, &code_counts(5, 5), &files(&now)), Freshness::Fresh);
    }

    #[test]
    fn freshness_task_anchor_breaks_on_recount_or_uncheck() {
        // spec：任務狀態不再是「蓋章當時任務總數的全完成」→ stale——新增任務
        //（總數變）與退勾（未全完成）皆觸發。
        let h = content_fingerprint(FILE_A);
        let meta = stamped_meta(5, &[("crates/a/src/lib.rs", h.as_str())]);
        assert_eq!(freshness(&REVIEW, &meta, &code_counts(6, 6), &files(REPO)), Freshness::Stale, "task count grew");
        assert_eq!(freshness(&REVIEW, &meta, &code_counts(5, 4), &files(REPO)), Freshness::Stale, "task unchecked");
    }

    #[test]
    fn freshness_ignores_manual_task_toggles() {
        // spec Scenario「蓋章後補勾手動任務不失效」：蓋章當時 5 個任務（4 寫碼全勾
        // ＋1 個未勾 [M]），事後補勾該 [M] → 兩種狀態都 fresh。
        let h = content_fingerprint(FILE_A);
        let meta = stamped_meta(5, &[("crates/a/src/lib.rs", h.as_str())]);
        let counts = |md: &str| crate::tasks::counts(&crate::tasks::parse(md));
        let open = "- [x] a\n- [x] b\n- [x] c\n- [x] d\n- [ ] [M] 手測\n";
        let checked = "- [x] a\n- [x] b\n- [x] c\n- [x] d\n- [x] [M] 手測\n";
        assert_eq!(freshness(&REVIEW, &meta, &counts(open), &files(REPO)), Freshness::Fresh, "手測未勾");
        assert_eq!(freshness(&REVIEW, &meta, &counts(checked), &files(REPO)), Freshness::Fresh, "手測補勾");
    }

    #[test]
    fn freshness_unstamped_meta_is_unknown() {
        // 缺席讀作未審查：無章的 meta 沒有可判定的錨。
        let meta = ChangeMeta::from_text(Some(META)).expect("meta parses");
        assert_eq!(freshness(&REVIEW, &meta, &code_counts(5, 5), &files(REPO)), Freshness::Unknown);
    }
}

/// 驗證站：同一組動詞帶 `&VERIFY`，外加 `add_round` 的任務全完成守門
/// （刻意不對稱）、五個 `verified_*` 欄位，以及與審查站互不遮蔽的斷言。
mod verify {
    use super::super::*;
    use super::{files, freshness};
    use crate::teststore::TestStore;

    const META: &str = "schema: spec-driven\ncreated: 2026-07-01\n";
    const TASKS_5_DONE: &str = "- [x] 1 a\n- [x] 2 b\n- [x] 3 c\n- [x] 4 d\n- [x] 5 e\n";
    const TASKS_4_OF_5: &str = "- [x] 1 a\n- [x] 2 b\n- [x] 3 c\n- [x] 4 d\n- [ ] 5 e\n";
    /// 四個寫碼任務全勾、第五個是未勾的 `[M]` 手測——寫碼任務全完成預測子成立。
    const TASKS_CODE_DONE_MANUAL_OPEN: &str =
        "- [x] 1 a\n- [x] 2 b\n- [x] 3 c\n- [x] 4 d\n- [ ] [M] 5 手測\n";

    const ROUND_1: &str = "**Scope**: crates/a/src/lib.rs, crates/b/src/util.rs\n\n- [CRITICAL] crates/a/src/lib.rs — requirement R2 has no implementation\n- [SUGGESTION] crates/b/src/util.rs — design says otherwise\n";
    const ROUND_2: &str = "**Scope**: crates/a/src/lib.rs\n\n- [WARNING] crates/a/src/lib.rs — scenario 3 untested\n";
    const SUGGESTION_ROUND: &str =
        "**Scope**: crates/b/src/util.rs\n\n- [SUGGESTION] crates/b/src/util.rs — design says otherwise\n";

    /// total 個寫碼任務、前 done 個已勾（無 `[M]`）——失效判定的計數輸入。
    fn code_counts(total: usize, done: usize) -> crate::tasks::Counts {
        let md: String =
            (0..total).map(|i| if i < done { "- [x] t\n" } else { "- [ ] t\n" }).collect();
        crate::tasks::counts(&crate::tasks::parse(&md))
    }

    /// 任務全數完成的 change——驗證工單的前提（design D3）。
    fn finished_change() -> TestStore {
        let store = TestStore::with_meta("demo", META);
        store.put_artifact("demo", "tasks.md", TASKS_5_DONE);
        store
    }

    fn structured_round(phase: &str, hex: &str) -> String {
        format!(
            "**Phase**: {phase}\n**Patch**: sha256:{hex}\n**Scope**: src/lib.rs\n\n- [CRITICAL] src/lib.rs — requirement R2 has no implementation\n"
        )
    }

    // --- spec「驗證工單的建立與追加」---

    #[test]
    fn add_round_refuses_until_every_task_is_done() {
        // spec Scenario「任務未全完成即拒絕落工單」＋design D3：verify 檢查可中途
        // 跑，但盤點輪不得落工單——4/5 → 非零拒絕、零寫入、無檔案建立。
        let store = TestStore::with_meta("demo", META);
        store.put_artifact("demo", "tasks.md", TASKS_4_OF_5);
        let err = add_round(&VERIFY, &store, "demo", ROUND_1).expect_err("incomplete tasks must refuse");
        let msg = err.to_string();
        assert!(msg.contains("4/5"), "error must show the count: {msg}");
        assert!(
            err.downcast_ref::<crate::command::Refusal>().is_some(),
            "typed Refusal so the runtime classifies refused"
        );
        assert_eq!(*store.artifact_writes.borrow(), 0, "refusal must not write");
        assert!(!store.artifact_exists("demo", VERIFY_DOC), "no ticket may appear");
    }

    #[test]
    fn add_round_lands_the_ticket_when_only_manual_tasks_remain() {
        // spec Scenario「僅餘手動任務可落工單」：寫碼 4/4 全勾、一個 [M] 未勾 → 放行。
        let store = TestStore::with_meta("demo", META);
        store.put_artifact("demo", "tasks.md", TASKS_CODE_DONE_MANUAL_OPEN);
        assert_eq!(add_round(&VERIFY, &store, "demo", ROUND_1).expect("manual-only remainder lands"), 1);
        assert!(store.artifact_exists("demo", VERIFY_DOC), "ticket must be created");
    }

    #[test]
    fn add_round_refusal_names_the_code_task_counts() {
        // spec「驗證工單的建立與追加」：拒絕訊息點名寫碼任務——手測任務不計入。
        let store = TestStore::with_meta("demo", META);
        store.put_artifact("demo", "tasks.md", "- [x] a\n- [ ] b\n- [ ] [M] 手測\n");
        let err = add_round(&VERIFY, &store, "demo", ROUND_1).expect_err("open code task must refuse");
        let msg = err.to_string();
        assert!(msg.contains("1/2"), "counts must exclude the [M] task: {msg}");
        assert!(msg.contains("code task"), "message must name code tasks: {msg}");
    }

    #[test]
    fn add_round_creates_ticket_with_round_1_on_first_call() {
        // spec Scenario「首輪建立工單」：任務全完成＋合法內容 → 建檔且自 Round 1 起算。
        let store = finished_change();
        let round = add_round(&VERIFY, &store, "demo", ROUND_1).expect("first round");
        assert_eq!(round, 1);
        let doc = store.read_artifact("demo", VERIFY_DOC).expect("ticket must be created");
        assert!(doc.starts_with("# Verify — demo\n"), "station title heads the ticket: {doc}");
        assert!(doc.contains("## Round 1"), "fixed skeleton must carry the round header: {doc}");
        assert!(
            doc.contains("**Scope**: crates/a/src/lib.rs"),
            "round content must be carried verbatim: {doc}"
        );
    }

    #[test]
    fn add_round_appends_round_2_keeping_round_1_byte_identical() {
        // spec Scenario「追加輪次不改寫既有輪」：append-only，Round 1 位元級不變。
        let store = finished_change();
        add_round(&VERIFY, &store, "demo", ROUND_1).expect("first round");
        let after_first = store.read_artifact("demo", VERIFY_DOC).expect("ticket");
        let round = add_round(&VERIFY, &store, "demo", ROUND_2).expect("second round");
        assert_eq!(round, 2);
        let after_second = store.read_artifact("demo", VERIFY_DOC).expect("ticket");
        assert!(
            after_second.starts_with(&after_first),
            "append-only: Round 1 must stay byte-identical\nbefore: {after_first}\nafter: {after_second}"
        );
        assert!(after_second.contains("## Round 2"));
    }

    #[test]
    fn add_round_rejects_content_without_scope_without_writing() {
        // spec Scenario「內容缺少 Scope」：缺 `**Scope**:`（或清單為空）→ 拒絕、零寫入。
        let store = finished_change();
        for bad in ["", "   \n", "- [CRITICAL] a.rs — no scope line\n", "**Scope**:  \n"] {
            let Err(err) = add_round(&VERIFY, &store, "demo", bad) else {
                panic!("content {bad:?} must be rejected");
            };
            assert!(err.to_string().contains("**Scope**:"), "error must explain the format: {err}");
        }
        assert_eq!(*store.artifact_writes.borrow(), 0, "refusal must not write");
        assert!(!store.artifact_exists("demo", VERIFY_DOC));
    }

    #[test]
    fn add_round_rejects_missing_change_and_unsafe_names() {
        // 沿 in-progress add／set_board_rank 的同款防護：不存在的 change 與
        // 非單一路徑段名稱皆拒絕、零寫入。
        let store = finished_change();
        let err = add_round(&VERIFY, &store, "ghost", ROUND_1).expect_err("missing change must be rejected");
        assert!(err.to_string().contains("ghost"), "error must name the change: {err}");
        // A store that probes a directory finds one for each of these.
        for name in ["../evil", "", ".", "archive"] {
            store.metas.borrow_mut().insert(name.into(), "schema: spec-driven\n".into());
            store.put_artifact(name, "tasks.md", "- [x] 1 a\n");
            let err = add_round(&VERIFY, &store, name, ROUND_1).expect_err("no change name");
            // A path is refused as a name; the other three are no change that is
            // there, as in a store that has no folders to probe.
            let path = name == "../evil";
            let words = if path { "invalid change name" } else { "change not found" };
            assert_eq!(err.to_string(), format!("{words}: {name}"));
            assert_eq!(err.is::<super::NotFound>(), !path, "{name}");
        }
        assert_eq!(*store.artifact_writes.borrow(), 0, "refusal must not write");
    }

    #[test]
    fn structured_round_rejects_unpaired_or_malformed_fields_without_writing() {
        // spec Scenario「phase 與 patch 必須成對」＋格式驗證：兩欄只出現其一、
        // phase token 無效、hash 非 64 lowercase hex → 非零拒絕且工單零寫入。
        let store = finished_change();
        let hex = "a".repeat(64);
        for bad in [
            "**Phase**: discovery\n**Scope**: src/lib.rs\n".to_string(),
            format!("**Patch**: sha256:{hex}\n**Scope**: src/lib.rs\n"),
            structured_round("exploration", &hex),
            structured_round("discovery", "zz"),
            structured_round("discovery", &"A".repeat(64)),
            format!("**Phase**: discovery\n**Patch**: {hex}\n**Scope**: src/lib.rs\n"),
        ] {
            assert!(add_round(&VERIFY, &store, "demo", &bad).is_err(), "content {bad:?} must be rejected");
        }
        assert_eq!(*store.artifact_writes.borrow(), 0, "refusals must not write");
        assert!(!store.artifact_exists("demo", VERIFY_DOC));
    }

    #[test]
    fn structured_discovery_round_parses_phase_and_patch_hash() {
        // spec Scenario「追加 structured validation」的前半：Round 1 是 discovery，
        // phase／patch 進工單原文並解析回值。
        let store = finished_change();
        let hex = "a".repeat(64);
        add_round(&VERIFY, &store, "demo", &structured_round("discovery", &hex)).expect("structured round");
        let ticket = show(&VERIFY, &store, "demo").expect("ticket parses");
        assert_eq!(ticket.rounds[0].phase, Some(RoundPhase::Discovery));
        assert_eq!(ticket.rounds[0].patch_hash.as_deref(), Some(format!("sha256:{hex}").as_str()));
        let doc = store.read_artifact("demo", VERIFY_DOC).expect("ticket doc");
        assert!(doc.contains("**Phase**: discovery"), "{doc}");
        assert!(doc.contains(&format!("**Patch**: sha256:{hex}")), "{doc}");
    }

    #[test]
    fn discovery_then_validation_is_the_only_allowed_sequence() {
        // spec Scenario「第二個 discovery 被拒絕」＋「追加 structured validation」：
        // structured Round 1 只能是 discovery，其後只能是 validation；第二個
        // discovery 拒絕且工單位元級不變。
        let store = finished_change();
        add_round(&VERIFY, &store, "demo", &structured_round("discovery", &"a".repeat(64))).expect("r1");
        let before = store.read_artifact("demo", VERIFY_DOC).expect("ticket");
        let err = add_round(&VERIFY, &store, "demo", &structured_round("discovery", &"b".repeat(64)))
            .expect_err("a second discovery must be rejected");
        assert!(err.to_string().contains("validation"), "error explains the sequence: {err}");
        assert_eq!(store.read_artifact("demo", VERIFY_DOC).as_deref(), Some(before.as_str()));

        let round = add_round(&VERIFY, &store, "demo", &structured_round("validation", &"c".repeat(64)))
            .expect("validation may follow discovery");
        assert_eq!(round, 2);
        let after = store.read_artifact("demo", VERIFY_DOC).expect("ticket");
        assert!(after.starts_with(&before), "append-only across structured rounds");
        assert_eq!(show(&VERIFY, &store, "demo").expect("parses").last_round().phase, Some(RoundPhase::Validation));
    }

    #[test]
    fn validation_is_rejected_on_a_fresh_ticket() {
        // 無任何輪次可驗收：首輪 validation 拒絕、零寫入。
        let store = finished_change();
        let err = add_round(&VERIFY, &store, "demo", &structured_round("validation", &"a".repeat(64)))
            .expect_err("fresh-ticket validation must be rejected");
        assert!(err.to_string().contains("discovery"), "error names the required phase: {err}");
        assert_eq!(*store.artifact_writes.borrow(), 0);
    }

    #[test]
    fn legacy_round_parses_with_null_phase_and_patch() {
        // spec Scenario「legacy round 保持相容」：兩欄缺席解析為 None，行為不變。
        let store = finished_change();
        add_round(&VERIFY, &store, "demo", ROUND_1).expect("legacy round");
        let ticket = show(&VERIFY, &store, "demo").expect("parses");
        assert_eq!(ticket.rounds[0].phase, None);
        assert_eq!(ticket.rounds[0].patch_hash, None);
    }

    #[test]
    fn add_round_rejects_scope_paths_that_escape_the_repo_root() {
        // Scope 是指紋讀檔的路徑來源；remote 模式的工單來自 server，等於由 server
        // 指定 client 讀哪個本機檔——守門落在文法層（兩站共用同一道）。
        let store = finished_change();
        for bad in [
            "**Scope**: /etc/passwd\n",
            "**Scope**: ../../../etc/passwd\n",
            "**Scope**: C:\\Windows\\win.ini\n",
        ] {
            let Err(err) = add_round(&VERIFY, &store, "demo", bad) else {
                panic!("scope {bad:?} must be rejected");
            };
            assert!(
                err.to_string().contains("repo-root relative"),
                "error must explain the requirement: {err}"
            );
        }
        assert_eq!(*store.artifact_writes.borrow(), 0, "refusal must not write");
    }

    // --- spec「驗證工單的讀取」---

    #[test]
    fn show_round_trips_rounds_scope_findings_and_last_round() {
        // spec Scenario「讀取 JSON」的解析核心：rounds 長度、每輪 index、scope 清單
        // 與分級 findings 逐欄位；lastRound 指向末輪。
        let store = finished_change();
        add_round(&VERIFY, &store, "demo", ROUND_1).expect("round 1");
        add_round(&VERIFY, &store, "demo", ROUND_2).expect("round 2");
        let ticket = show(&VERIFY, &store, "demo").expect("ticket parses");
        assert_eq!(ticket.rounds.len(), 2);
        let r1 = &ticket.rounds[0];
        assert_eq!(r1.index, 1);
        assert_eq!(
            r1.scope,
            vec!["crates/a/src/lib.rs".to_string(), "crates/b/src/util.rs".to_string()]
        );
        assert_eq!(
            r1.findings,
            vec![
                Finding {
                    severity: Severity::Critical,
                    path: "crates/a/src/lib.rs".to_string(),
                    text: "requirement R2 has no implementation".to_string(),
                },
                Finding {
                    severity: Severity::Suggestion,
                    path: "crates/b/src/util.rs".to_string(),
                    text: "design says otherwise".to_string(),
                },
            ]
        );
        let last = ticket.last_round();
        assert_eq!(last.index, 2);
        assert_eq!(last.scope, vec!["crates/a/src/lib.rs".to_string()]);
        assert_eq!(last.findings.len(), 1);
        assert_eq!(last.findings[0].severity, Severity::Warning);
        assert_eq!(last.findings[0].text, "scenario 3 untested");
    }

    #[test]
    fn show_errors_when_change_has_no_ticket() {
        // spec Scenario「無工單」：錯誤說明該 change 無「驗證」工單——站別詞不得
        // 說成 review，否則使用者被送去看另一個站的工單。
        let store = finished_change();
        let err = show(&VERIFY, &store, "demo").expect_err("no ticket must error");
        assert!(err.to_string().contains("no verify ticket"), "error must say so: {err}");
        assert!(
            err.downcast_ref::<NotFound>().is_some(),
            "typed NotFound so the server maps 404"
        );
    }

    // --- spec「放棄驗證」---

    #[test]
    fn discard_deletes_the_verify_ticket_and_leaves_meta_untouched() {
        // spec Scenario「放棄既有工單」：工單刪除、`.meta.yaml` 位元級不變。
        let store = finished_change();
        add_round(&VERIFY, &store, "demo", ROUND_1).expect("round 1");
        discard(&VERIFY, &store, "demo").expect("discard");
        assert!(!store.artifact_exists("demo", VERIFY_DOC), "ticket must be gone");
        assert_eq!(store.meta("demo"), META, "metadata must stay byte-identical");
        assert_eq!(*store.meta_writes.borrow(), 0, "discard must not write metadata");
    }

    #[test]
    fn discard_leaves_the_review_ticket_alone() {
        // 兩站互不遮蔽：放棄驗證不得動到審查工單（cleanup namespace 站別化的
        // 引擎面；snapshot 面由 CLI 測試覆蓋）。
        let store = finished_change();
        add_round(&VERIFY, &store, "demo", ROUND_1).expect("verify round");
        add_round(&REVIEW, &store, "demo", ROUND_1).expect("review round");
        let review_doc = store.read_artifact("demo", REVIEW_DOC).expect("ticket");
        discard(&VERIFY, &store, "demo").expect("discard");
        assert!(!store.artifact_exists("demo", VERIFY_DOC), "verify ticket must be gone");
        assert_eq!(
            store.read_artifact("demo", REVIEW_DOC).as_deref(),
            Some(review_doc.as_str()),
            "the review ticket must survive byte-identically"
        );
    }

    #[test]
    fn discard_errors_when_no_ticket() {
        // spec：無工單時非零 exit code。
        let store = finished_change();
        let err = discard(&VERIFY, &store, "demo").expect_err("no ticket must error");
        assert!(err.to_string().contains("no verify ticket"), "error must say so: {err}");
    }

    // --- spec「驗證蓋章守門與蓋章效果」---

    const CLEAN_ROUND: &str = "**Scope**: crates/a/src/lib.rs\n";
    const FILE_A: &str = "fn a() {}\n";
    const FILE_B: &str = "fn b() {}\n";
    const REPO: &[(&str, &str)] =
        &[("crates/a/src/lib.rs", FILE_A), ("crates/b/src/util.rs", FILE_B)];

    /// repo 檔案存在替身：與 `files` 共用同一張表。
    fn present<'a>(map: &'a [(&'a str, &'a str)]) -> impl Fn(&str) -> bool + 'a {
        move |p: &str| map.iter().any(|(k, _)| *k == p)
    }

    /// 非 UTF-8 位元組替身（PNG 式檔頭；0x89 開頭即非法 UTF-8）。
    const BIN_A: &[u8] = &[0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0xFF, 0x00];

    /// repo 位元組讀取替身：binary scope 案例用（文字案例走 `files`）。
    fn byte_files<'a>(map: &'a [(&'a str, &'a [u8])]) -> impl Fn(&str) -> Option<Vec<u8>> + 'a {
        move |p: &str| map.iter().find(|(k, _)| *k == p).map(|(_, v)| v.to_vec())
    }

    /// repo 檔案存在替身：與 `byte_files` 共用同一張表。
    fn byte_present<'a>(map: &'a [(&'a str, &'a [u8])]) -> impl Fn(&str) -> bool + 'a {
        move |p: &str| map.iter().any(|(k, _)| *k == p)
    }

    fn stamp_demo(store: &TestStore, accept: bool) -> Result<()> {
        stamp(
            &VERIFY,
            store,
            "demo",
            accept,
            Some("Ver <v@example.com>"),
            Some("claude"),
            None,
            &files(REPO),
            &present(REPO),
        )
    }

    #[test]
    fn stamp_refuses_unresolved_findings_without_accept() {
        // spec Scenario「末輪有未解 findings 且未帶 --accept」：拒絕並提示 --accept
        // 或先修正重驗；站別祈使詞為 re-verify（審查站是 re-review）。
        let store = finished_change();
        add_round(&VERIFY, &store, "demo", ROUND_1).expect("round with findings");
        let err = stamp_demo(&store, false).expect_err("unresolved findings must refuse");
        let msg = err.to_string();
        assert!(msg.contains("--accept"), "error must offer --accept: {msg}");
        assert!(msg.contains("re-verify"), "station word must be the verify one: {msg}");
        assert_eq!(*store.meta_writes.borrow(), 0);
        assert!(store.artifact_exists("demo", VERIFY_DOC), "ticket must survive refusal");
    }

    #[test]
    fn stamp_refuses_when_tasks_regress_after_the_ticket_was_opened() {
        // 守門 (1) 與審查站同一條：工單開立後任務被退勾 → 4/5 拒絕，訊息用
        // 「verify stamp」而非另一站的動詞。
        let store = finished_change();
        add_round(&VERIFY, &store, "demo", CLEAN_ROUND).expect("round 1");
        store.put_artifact("demo", "tasks.md", TASKS_4_OF_5);
        let err = stamp_demo(&store, false).expect_err("incomplete tasks must refuse");
        let msg = err.to_string();
        assert!(msg.contains("4/5"), "error must show the count: {msg}");
        assert!(msg.contains("verify stamp"), "error must name the verb: {msg}");
        assert_eq!(store.meta("demo"), META, "metadata must stay byte-identical");
        assert_eq!(*store.meta_writes.borrow(), 0);
        assert!(store.artifact_exists("demo", VERIFY_DOC), "ticket must survive refusal");
    }

    #[test]
    fn stamp_lands_when_only_manual_tasks_remain_and_anchors_the_full_total() {
        // spec Scenario「僅餘手動任務可蓋章」：寫碼全勾、[M] 未勾 → 蓋章成功，
        // verified_tasks_total 記全任務總數（含 [M]）。
        let store = finished_change();
        add_round(&VERIFY, &store, "demo", CLEAN_ROUND).expect("round 1");
        store.put_artifact("demo", "tasks.md", TASKS_CODE_DONE_MANUAL_OPEN);
        stamp_demo(&store, false).expect("manual-only remainder must stamp");
        let meta = crate::model::ChangeMeta::from_text(Some(&store.meta("demo"))).expect("meta");
        assert_eq!(meta.verified_tasks_total, Some(5), "anchor counts the [M] task too");
        assert!(!store.artifact_exists("demo", VERIFY_DOC), "ticket must be deleted");
    }

    #[test]
    fn stamp_clean_round_writes_five_fields_and_deletes_the_ticket() {
        // spec Scenario「乾淨蓋章」：五個 verified 欄位齊備、`verify.md` 不存在。
        let store = finished_change();
        add_round(&VERIFY, &store, "demo", ROUND_1).expect("round 1 with findings");
        add_round(&VERIFY, &store, "demo", CLEAN_ROUND).expect("round 2 clean");
        stamp_demo(&store, false).expect("clean stamp");
        assert!(!store.artifact_exists("demo", VERIFY_DOC), "ticket must be deleted");
        let raw = store.meta("demo");
        let meta = crate::model::ChangeMeta::from_text(Some(&raw)).expect("meta parses");
        assert_eq!(meta.verified_at.as_deref(), Some(crate::util::today().as_str()));
        assert_eq!(meta.verified_by.as_deref(), Some("Ver <v@example.com>"));
        assert_eq!(meta.verified_with.as_deref(), Some("claude"));
        assert_eq!(meta.verified_tasks_total, Some(5));
        assert!(!meta.verified_scope.is_empty(), "scope fingerprints must be recorded");
        assert!(raw.starts_with(META), "existing fields preserved byte-for-byte: {raw}");
    }

    #[test]
    fn stamp_writes_the_task_anchor_from_the_ticket_moment() {
        // spec Example「蓋章寫入的任務錨」：8 個任務、7 個寫碼任務全勾、1 個
        // `[M]` 未勾 → `verified_tasks_total` 為 8（未勾的 [M] 也計入錨）。
        let store = TestStore::with_meta("demo", META);
        let tasks: String = (1..=7).map(|i| format!("- [x] {i} t\n")).collect::<String>()
            + "- [ ] [M] 8 hand check\n";
        store.put_artifact("demo", "tasks.md", &tasks);
        add_round(&VERIFY, &store, "demo", CLEAN_ROUND).expect("clean round 1");
        stamp_demo(&store, false).expect("stamp");
        let meta = crate::model::ChangeMeta::from_text(Some(&store.meta("demo"))).expect("parses");
        assert_eq!(meta.verified_tasks_total, Some(8));
    }

    #[test]
    fn stamp_with_accept_overrides_findings_and_stamps() {
        // spec「`--accept` SHALL 僅豁免後者」：帶保留蓋章 → 章寫入且工單刪除。
        let store = finished_change();
        add_round(&VERIFY, &store, "demo", ROUND_1).expect("round with findings");
        stamp_demo(&store, true).expect("--accept must stamp");
        assert!(!store.artifact_exists("demo", VERIFY_DOC), "ticket must be deleted");
        let meta = crate::model::ChangeMeta::from_text(Some(&store.meta("demo"))).expect("parses");
        assert!(meta.verified_at.is_some());
    }

    #[test]
    fn stamp_allows_a_suggestion_only_last_round() {
        // spec Scenario「僅 SUGGESTION 的末輪乾淨蓋章」：SUGGESTION 不是必修，
        // 無 `--accept` 也放行——五欄寫入且工單刪除。分界計數本身歸
        // station.rs 的守門測試；這裡釘站別 wiring 與蓋章效果。
        let store = finished_change();
        add_round(&VERIFY, &store, "demo", SUGGESTION_ROUND).expect("suggestion-only round");
        stamp_demo(&store, false).expect("suggestion-only round must stamp clean");
        assert!(!store.artifact_exists("demo", VERIFY_DOC), "ticket must be deleted");
        let meta = crate::model::ChangeMeta::from_text(Some(&store.meta("demo"))).expect("parses");
        assert_eq!(meta.verified_at.as_deref(), Some(crate::util::today().as_str()));
        assert_eq!(meta.verified_by.as_deref(), Some("Ver <v@example.com>"));
        assert_eq!(meta.verified_with.as_deref(), Some("claude"));
        assert_eq!(meta.verified_tasks_total, Some(5));
        assert!(!meta.verified_scope.is_empty(), "scope fingerprints must be recorded");
    }

    #[test]
    fn stamp_leaves_the_review_station_untouched() {
        // 兩站互不遮蔽：驗證蓋章不得動到審查工單或 `reviewed_*` 欄位。
        const STAMPED: &str = "schema: spec-driven\nreviewed_at: 2026-08-01\nreviewed_by: Rev <r@example.com>\nreviewed_with: claude\nreviewed_tasks_total: 5\nreviewed_scope:\n  - path: crates/a/src/lib.rs\n    hash: dead\n";
        let store = TestStore::with_meta("demo", STAMPED);
        store.put_artifact("demo", "tasks.md", TASKS_5_DONE);
        add_round(&REVIEW, &store, "demo", CLEAN_ROUND).expect("review round");
        add_round(&VERIFY, &store, "demo", CLEAN_ROUND).expect("verify round");
        stamp_demo(&store, false).expect("verify stamp");
        assert!(!store.artifact_exists("demo", VERIFY_DOC), "verify ticket must be gone");
        assert!(
            store.artifact_exists("demo", REVIEW_DOC),
            "the review ticket must survive a verify stamp"
        );
        let raw = store.meta("demo");
        let meta = crate::model::ChangeMeta::from_text(Some(&raw)).expect("meta parses");
        assert_eq!(meta.reviewed_at.as_deref(), Some("2026-08-01"), "review stamp intact: {raw}");
        assert_eq!(meta.reviewed_scope.len(), 1, "review anchors intact: {raw}");
        assert_eq!(meta.reviewed_scope[0].hash, "dead");
        assert!(meta.verified_at.is_some(), "verify stamp landed: {raw}");
    }

    #[test]
    fn stamp_scope_is_the_sorted_union_of_all_rounds() {
        // spec「驗證指紋錨與失效判定」：指紋範圍＝工單各輪 Scope 聯集（去重、排序）。
        let store = finished_change();
        add_round(&VERIFY, &store, "demo", ROUND_1).expect("round 1: a + b");
        add_round(&VERIFY, &store, "demo", CLEAN_ROUND).expect("round 2: a only");
        stamp_demo(&store, false).expect("stamp");
        let meta = crate::model::ChangeMeta::from_text(Some(&store.meta("demo"))).expect("parses");
        let paths: Vec<&str> = meta.verified_scope.iter().map(|e| e.path.as_str()).collect();
        assert_eq!(paths, vec!["crates/a/src/lib.rs", "crates/b/src/util.rs"]);
        assert_eq!(meta.verified_scope[0].hash, content_fingerprint(FILE_A));
        assert_eq!(meta.verified_scope[1].hash, content_fingerprint(FILE_B));
    }

    #[test]
    fn restamp_replaces_verified_fields_without_duplication() {
        // 重驗後重蓋：五欄位原位更新（含多行 verified_scope 區塊），不留重複鍵，
        // 其餘欄位（含審查章）逐位元組保留。
        let old = "schema: spec-driven\ncreated: 2026-07-01\nverified_at: 2026-07-10\nverified_by: Old <o@example.com>\nverified_with: codex\nverified_tasks_total: 3\nverified_scope:\n  - path: old/file.rs\n    hash: deadbeef\nboard_rank: n\n";
        let store = TestStore::with_meta("demo", old);
        store.put_artifact("demo", "tasks.md", TASKS_5_DONE);
        add_round(&VERIFY, &store, "demo", CLEAN_ROUND).expect("round");
        stamp_demo(&store, false).expect("re-stamp");
        let raw = store.meta("demo");
        assert_eq!(raw.matches("verified_at:").count(), 1, "no duplicate keys: {raw}");
        assert_eq!(raw.matches("verified_scope:").count(), 1, "no duplicate keys: {raw}");
        assert!(!raw.contains("old/file.rs"), "stale scope block must be gone: {raw}");
        assert!(raw.contains("board_rank: n\n"), "unrelated fields survive: {raw}");
        let meta = crate::model::ChangeMeta::from_text(Some(&raw)).expect("re-stamped meta parses");
        assert_eq!(meta.verified_tasks_total, Some(5));
        assert_eq!(meta.verified_scope.len(), 1);
        assert_eq!(meta.verified_scope[0].path, "crates/a/src/lib.rs");
    }

    #[test]
    fn stamp_normalizes_backslash_paths_into_meta() {
        // spec「路徑正規化…與審查站位元級同構」：Windows 路徑 `\` → `/` 後入章，
        // 否則同一檔在兩個平台指紋成兩筆、章永遠 stale。
        let store = finished_change();
        add_round(&VERIFY, &store, "demo", "**Scope**: crates\\a\\src\\lib.rs\n").expect("round");
        stamp_demo(&store, false).expect("stamp");
        let meta = crate::model::ChangeMeta::from_text(Some(&store.meta("demo"))).expect("parses");
        assert_eq!(meta.verified_scope[0].path, "crates/a/src/lib.rs");
    }

    #[test]
    fn stamp_quotes_scalars_so_yaml_metacharacters_survive() {
        // 身分／工具／path 以未引號純量直寫會注入欄位或炸掉整份 meta——而工單已在
        // 同一步刪除，無從回復。寫入端負責引號（與審查站同一道 yaml_scalar）。
        let store = TestStore::with_meta("demo", META);
        store.put_artifact("demo", "tasks.md", TASKS_5_DONE);
        add_round(&VERIFY, &store, "demo", "**Scope**: src/@odd #1.rs\n").expect("round");
        let repo: &[(&str, &str)] = &[("src/@odd #1.rs", FILE_A)];
        stamp(
            &VERIFY,
            &store,
            "demo",
            false,
            Some("Ver: the #1 <v@example.com>\nboard_rank: injected"),
            Some("codex: cli"),
            None,
            &files(repo),
            &present(repo),
        )
        .expect("stamp");
        let raw = store.meta("demo");
        let meta = crate::model::ChangeMeta::from_text(Some(&raw)).expect("meta must parse: {raw}");
        assert_eq!(meta.verified_scope[0].path, "src/@odd #1.rs", "path round-trips: {raw}");
        assert_eq!(meta.verified_with.as_deref(), Some("codex: cli"), "{raw}");
        assert!(!raw.contains("\nboard_rank: injected"), "no field injection: {raw}");
    }

    #[test]
    fn stamp_records_byte_hash_for_non_utf8_scope_and_freshness_tracks_bytes() {
        // spec Scenario「非 UTF-8 scope 檔可蓋章」：兩站算出的指紋完全一樣——共用
        // station 同一份實作（規格稱「位元級同構」）；位元組變動 → stale、未變 →
        // fresh。
        let store = finished_change();
        add_round(&VERIFY, &store, "demo", "**Scope**: assets/logo.png\n").expect("round");
        let repo: &[(&str, &[u8])] = &[("assets/logo.png", BIN_A)];
        stamp(&VERIFY, &store, "demo", false, None, None, None, &byte_files(repo), &byte_present(repo))
            .expect("a present non-UTF-8 scope file must stamp");
        let meta = crate::model::ChangeMeta::from_text(Some(&store.meta("demo"))).expect("parses");
        // 位元組規則本身由 review 側的 golden 測試釘住；這裡釘站別 wiring：
        // 章欄位記的就是分流入口算出的值。
        assert_eq!(meta.verified_scope[0].hash, content_fingerprint_bytes(BIN_A));
        let counts = code_counts(5, 5);
        assert_eq!(freshness(&VERIFY, &meta, &counts, &byte_files(repo)), Freshness::Fresh);
        const BIN_A_FLIPPED: &[u8] = &[0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0xFF, 0x01];
        let changed: &[(&str, &[u8])] = &[("assets/logo.png", BIN_A_FLIPPED)];
        assert_eq!(freshness(&VERIFY, &meta, &counts, &byte_files(changed)), Freshness::Stale);
    }

    #[test]
    fn stamp_still_refuses_unreadable_and_all_gone_scope() {
        // 既有語意維持：讀不到就拒絕蓋章，這條沒有因為指紋分流而放寬。兩條
        // 拒章路由訊息不同，分別比對區別性措辭——只查路徑會讓路由接錯仍綠燈。
        let store = finished_change();
        add_round(&VERIFY, &store, "demo", CLEAN_ROUND).expect("round");
        let err = stamp(&VERIFY, &store, "demo", false, None, None, None, &|_: &str| None, &|_: &str| true)
            .expect_err("present but unreadable must refuse");
        let msg = err.to_string();
        assert!(msg.contains("crates/a/src/lib.rs"), "names the file: {msg}");
        assert!(msg.contains("must be present and readable"), "I/O route wording: {msg}");
        let err = stamp(&VERIFY, &store, "demo", false, None, None, None, &|_: &str| None, &|_: &str| false)
            .expect_err("all-gone union must refuse");
        let msg = err.to_string();
        assert!(msg.contains("crates/a/src/lib.rs"), "names the file: {msg}");
        assert!(msg.contains("gone from the work tree"), "all-gone route wording: {msg}");
        assert_eq!(*store.meta_writes.borrow(), 0);
    }

    #[test]
    fn stamp_refuses_on_corrupt_meta_and_without_a_ticket() {
        // 沿 set_board_rank 的 fail-closed gate：壞 metadata 不得被疊寫；無工單
        // 不可蓋章。
        let store = finished_change();
        let err = stamp_demo(&store, false).expect_err("no ticket must refuse");
        assert!(err.to_string().contains("no verify ticket"), "{err}");

        const BAD: &str = ": : :\n\t bad yaml [unclosed\n";
        let corrupt = TestStore::with_meta("demo", BAD);
        corrupt.put_artifact("demo", "tasks.md", TASKS_5_DONE);
        add_round(&VERIFY, &corrupt, "demo", CLEAN_ROUND).expect("round");
        let err = stamp_demo(&corrupt, false).expect_err("corrupt meta must refuse");
        assert!(
            err.to_string().contains("speclink/changes/demo/.meta.yaml"),
            "error must name the metadata file: {err}"
        );
        assert_eq!(corrupt.meta("demo"), BAD);
        assert_eq!(*corrupt.meta_writes.borrow(), 0);
        assert!(corrupt.artifact_exists("demo", VERIFY_DOC), "ticket must survive refusal");
    }

    // --- spec「驗證指紋錨與失效判定」---

    /// 帶完整驗證章的 meta：tasks_total 任務錨＋entries 內容錨。
    fn stamped_meta(tasks_total: usize, entries: &[(&str, &str)]) -> crate::model::ChangeMeta {
        let mut y = format!(
            "schema: spec-driven\nverified_at: 2026-08-01\nverified_by: Ver <v@example.com>\nverified_with: claude\nverified_tasks_total: {tasks_total}\nverified_scope:\n"
        );
        for (p, h) in entries {
            y.push_str(&format!("  - path: {p}\n    hash: {h}\n"));
        }
        crate::model::ChangeMeta::from_text(Some(&y)).expect("meta parses")
    }

    #[test]
    fn freshness_matches_the_review_station_bit_for_bit() {
        // spec「路徑正規化與行尾 CRLF→LF 後 SHA-256 規則 SHALL 與審查站位元級
        // 同構（共用同一實作）」：同一組錨與現值，兩站判定必須逐一相同。
        let h = content_fingerprint(FILE_A);
        let path = "crates/a/src/lib.rs";
        let grown = format!("{FILE_A}fn extra() {{}}\n");
        let crlf = FILE_A.replace('\n', "\r\n");
        let cases: &[(&str, &[(&str, &str)], usize, usize, Freshness)] = &[
            ("all anchors match", REPO, 5, 5, Freshness::Fresh),
            ("scope file modified", &[(path, "")], 5, 5, Freshness::Stale),
            ("scope file gone", &[], 5, 5, Freshness::Stale),
            ("task count grew", REPO, 6, 6, Freshness::Stale),
            ("task unchecked", REPO, 5, 4, Freshness::Stale),
        ];
        for (label, repo, total, complete, want) in cases {
            let repo: Vec<(&str, &str)> = repo
                .iter()
                .map(|(p, c)| (*p, if *p == path && c.is_empty() { grown.as_str() } else { *c }))
                .collect();
            let verified = stamped_meta(5, &[(path, h.as_str())]);
            assert_eq!(
                freshness(&VERIFY, &verified, &code_counts(*total, *complete), &files(&repo)),
                *want,
                "verify station, case: {label}"
            );
            let reviewed = crate::model::ChangeMeta {
                reviewed_at: verified.verified_at.clone(),
                reviewed_tasks_total: verified.verified_tasks_total,
                reviewed_scope: verified.verified_scope.clone(),
                ..Default::default()
            };
            assert_eq!(
                freshness(&REVIEW, &reviewed, &code_counts(*total, *complete), &files(&repo)),
                *want,
                "review station must agree, case: {label}"
            );
        }
        // spec Scenario「行尾差異不觸發失效」：LF → CRLF 仍 fresh。
        let now = [(path, crlf.as_str())];
        let meta = stamped_meta(5, &[(path, h.as_str())]);
        assert_eq!(freshness(&VERIFY, &meta, &code_counts(5, 5), &files(&now)), Freshness::Fresh);

        // spec Scenario「蓋章後補勾手動任務不失效」：勾 [M] 前後皆 fresh。
        let counts = |md: &str| crate::tasks::counts(&crate::tasks::parse(md));
        let open = "- [x] a\n- [x] b\n- [x] c\n- [x] d\n- [ ] [M] 手測\n";
        let checked = "- [x] a\n- [x] b\n- [x] c\n- [x] d\n- [x] [M] 手測\n";
        assert_eq!(freshness(&VERIFY, &meta, &counts(open), &files(REPO)), Freshness::Fresh, "手測未勾");
        assert_eq!(freshness(&VERIFY, &meta, &counts(checked), &files(REPO)), Freshness::Fresh, "手測補勾");

        // binary 分支的兩站同構直接釘在同一張表：位元組章在兩站以同一分流
        // 實作判定——未變 fresh、變動 stale，判定逐一相同。
        const BIN_FLIPPED: &[u8] = &[0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0xFF, 0x01];
        let bin_cases: &[(&str, &[(&str, &[u8])], Freshness)] = &[
            ("binary unchanged", &[(path, BIN_A)], Freshness::Fresh),
            ("binary bytes flipped", &[(path, BIN_FLIPPED)], Freshness::Stale),
        ];
        let h_bin = content_fingerprint_bytes(BIN_A);
        for (label, now, want) in bin_cases {
            let verified = stamped_meta(5, &[(path, h_bin.as_str())]);
            assert_eq!(
                freshness(&VERIFY, &verified, &code_counts(5, 5), &byte_files(now)),
                *want,
                "verify station, case: {label}"
            );
            let reviewed = crate::model::ChangeMeta {
                reviewed_at: verified.verified_at.clone(),
                reviewed_tasks_total: verified.verified_tasks_total,
                reviewed_scope: verified.verified_scope.clone(),
                ..Default::default()
            };
            assert_eq!(
                freshness(&REVIEW, &reviewed, &code_counts(5, 5), &byte_files(now)),
                *want,
                "review station must agree, case: {label}"
            );
        }
    }

    #[test]
    fn freshness_reads_absence_as_unverified() {
        // 缺席讀作未驗證：無驗證章的 meta 沒有可判定的錨，即使審查章齊備。
        const REVIEWED_ONLY: &str = "schema: spec-driven\nreviewed_at: 2026-08-01\nreviewed_tasks_total: 5\nreviewed_scope:\n  - path: crates/a/src/lib.rs\n    hash: dead\n";
        let meta = crate::model::ChangeMeta::from_text(Some(REVIEWED_ONLY)).expect("parses");
        assert_eq!(freshness(&VERIFY, &meta, &code_counts(5, 5), &files(REPO)), Freshness::Unknown);
    }
}

/// 合併時沿用章（stamp-survives-merge D4、D5）。
mod carry {
    use super::files as tree;
    use super::*;

    const HEAD: &str = "0123456789abcdef0123456789abcdef01234567";
    const APP: &str = "app.txt";
    const KEPT: &str = "src/kept.rs";
    const OLD: &str = "src/old.rs";
    const BOTH: [&Station; 2] = [&REVIEW, &VERIFY];

    /// 一站的章：任務 1 個、輪數 2，涵蓋 `paths`，每個檔的指紋都是 `stamped`。
    fn stamp_block(st: &Station, paths: &[&str]) -> String {
        let p = st.meta_prefix;
        let scope: String =
            paths.iter().map(|path| format!("  - path: {path}\n    hash: {}\n", content_fingerprint("stamped"))).collect();
        format!(
            "{p}_at: 2026-12-20T10:00:00+08:00\n{p}_by: R <r@example.com>\n{p}_with: claude\n\
             {p}_tasks_total: 1\n{p}_rounds: 2\n{p}_outstanding: 1\n{p}_commit: \"fedcba9\"\n{p}_scope:\n{scope}"
        )
    }

    fn stamped_store(stations: &[&Station], paths: &[&str]) -> TestStore {
        let blocks: String = stations.iter().map(|st| stamp_block(st, paths)).collect();
        let store = TestStore::with_meta("demo", &format!("{META}{blocks}"));
        store.put_artifact("demo", "tasks.md", "- [x] 1 a\n");
        store
    }

    fn file(path: &str, status: CarryStatus, content: Option<&str>) -> CarryFile {
        CarryFile { path: path.into(), status, hash: content.map(content_fingerprint), recorded: None }
    }

    /// 核對與寫入：每一站都拿到同一份判定。
    fn run(store: &TestStore, files: &[CarryFile]) -> Result<CarryState> {
        let gate = carry_gate(store, "demo")?;
        let verdicts: Vec<_> =
            gate.stations.iter().map(|station| CarryVerdicts { station, files: files.to_vec() }).collect();
        super::carry(store, &gate, &verdicts, HEAD)
    }

    fn meta_of(store: &TestStore) -> ChangeMeta {
        ChangeMeta::from_text(Some(&store.meta("demo"))).expect("the metadata parses")
    }

    fn done() -> crate::tasks::Counts {
        crate::tasks::counts(&crate::tasks::parse("- [x] 1 a\n"))
    }

    #[test]
    fn a_carried_stamp_is_fresh_and_keeps_the_facts_of_the_check() {
        // Scenario「沿用後章有效」（兩站同規則）。
        let store = stamped_store(&BOTH, &[APP, KEPT]);
        let files =
            [file(APP, CarryStatus::SameEdit, Some("merged")), file(KEPT, CarryStatus::Unchanged, Some("stamped"))];
        assert_eq!(run(&store, &files).expect("carried"), CarryState::Carried);
        assert_eq!(*store.meta_writes.borrow(), 1, "one write for both stamps");
        let meta = meta_of(&store);
        for st in BOTH {
            let stamp = meta.stamp(st);
            let noun = st.noun;
            let scope: Vec<(&str, &str)> = stamp.scope.iter().map(|e| (e.path.as_str(), e.hash.as_str())).collect();
            let (merged, kept) = (content_fingerprint("merged"), content_fingerprint("stamped"));
            assert_eq!(scope, [(APP, merged.as_str()), (KEPT, kept.as_str())], "{noun}");
            assert_eq!(stamp.commit, Some(HEAD), "{noun}");
            assert!(stamp.carried_at.is_some_and(crate::util::is_offset_stamp), "{noun}: {:?}", stamp.carried_at);
            // 當初那次檢查的事實不變。
            assert_eq!(stamp.at_time, Some("2026-12-20T10:00:00+08:00"), "{noun}");
            assert_eq!((stamp.by, stamp.with), (Some("R <r@example.com>"), Some("claude")), "{noun}");
            assert_eq!((stamp.tasks_total, stamp.outstanding, stamp.rounds), (Some(1), Some(1), Some(2)), "{noun}");
            // 內容錨與新的內容相符；沿用之後再改檔照樣失效。
            assert_eq!(freshness(st, &meta, &done(), &tree(&[(APP, "merged"), (KEPT, "stamped")])), Freshness::Fresh);
            assert_eq!(
                freshness(st, &meta, &done(), &tree(&[(APP, "edited again"), (KEPT, "stamped")])),
                Freshness::Stale,
                "{noun}"
            );
        }
        assert!(store.meta("demo").starts_with(META), "the other fields stay: {}", store.meta("demo"));
    }

    #[test]
    fn unchanged_files_and_no_ticket_write_nothing() {
        let store = stamped_store(&BOTH, &[APP]);
        let before = store.meta("demo");
        let files = [file(APP, CarryStatus::Unchanged, Some("stamped"))];
        assert_eq!(run(&store, &files).expect("still valid"), CarryState::Unchanged);
        assert_eq!((store.meta("demo"), *store.meta_writes.borrow()), (before, 0));
    }

    #[test]
    fn one_changed_file_in_one_station_writes_nothing() {
        let store = stamped_store(&BOTH, &[APP]);
        add_round(&REVIEW, &store, "demo", &format!("**Scope**: {APP}\n")).expect("recheck round");
        let before = store.meta("demo");
        let gate = carry_gate(&store, "demo").expect("gate");
        let judged = |i: usize, status| CarryVerdicts {
            station: &gate.stations[i],
            files: vec![file(APP, status, Some("merged"))],
        };
        let verdicts = [judged(0, CarryStatus::Rechecked), judged(1, CarryStatus::Changed)];
        let state = super::carry(&store, &gate, &verdicts, HEAD).expect("a verdict, not an error");
        assert_eq!(state, CarryState::NeedsRecheck);
        assert_eq!((store.meta("demo"), *store.meta_writes.borrow()), (before, 0));
        assert!(store.artifact_exists("demo", REVIEW_DOC), "the recheck ticket stays");
    }

    #[test]
    fn a_recheck_ticket_is_consumed_and_its_rounds_added() {
        // Scenario「複查工單被消耗並累加輪數」：工單涵蓋、原本不在章內的檔加入章。
        for st in BOTH {
            let store = stamped_store(&[st], &[APP]);
            add_round(st, &store, "demo", &format!("**Scope**: {APP}, src/fix.rs\n")).expect("recheck round");
            let files = [
                file(APP, CarryStatus::Rechecked, Some("merged")),
                file("src/fix.rs", CarryStatus::Rechecked, Some("fixed")),
            ];
            assert_eq!(run(&store, &files).expect("carried"), CarryState::Carried);
            assert!(!store.artifact_exists("demo", st.doc), "{}: the ticket is consumed", st.noun);
            let meta = meta_of(&store);
            let stamp = meta.stamp(st);
            assert_eq!(stamp.rounds, Some(3), "{}", st.noun);
            let paths: Vec<&str> = stamp.scope.iter().map(|e| e.path.as_str()).collect();
            assert_eq!(paths, [APP, "src/fix.rs"], "{}", st.noun);
        }
    }

    #[test]
    fn a_ticket_is_consumed_even_when_every_file_is_unchanged() {
        // D4：指令成功時，有章那一站的未結工單一律消耗。
        let store = stamped_store(&BOTH, &[APP]);
        add_round(&VERIFY, &store, "demo", &format!("**Scope**: {APP}\n")).expect("recheck round");
        let files = [file(APP, CarryStatus::Unchanged, Some("stamped"))];
        assert_eq!(run(&store, &files).expect("carried"), CarryState::Carried);
        assert!(!store.artifact_exists("demo", VERIFY_DOC));
        let meta = meta_of(&store);
        assert_eq!((meta.reviewed_rounds, meta.verified_rounds), (Some(2), Some(3)));
    }

    #[test]
    fn a_rechecked_file_that_is_gone_moves_to_the_missing_list() {
        // Scenario「複查後檔案已刪除」。
        for st in BOTH {
            let store = stamped_store(&[st], &[APP, OLD]);
            add_round(st, &store, "demo", &format!("**Scope**: {OLD}\n")).expect("recheck round");
            let files =
                [file(APP, CarryStatus::Unchanged, Some("stamped")), file(OLD, CarryStatus::Rechecked, None)];
            assert_eq!(run(&store, &files).expect("carried"), CarryState::Carried);
            let meta = meta_of(&store);
            let stamp = meta.stamp(st);
            assert!(stamp.scope.iter().all(|e| e.path != OLD), "{}", st.noun);
            assert_eq!(stamp.missing, [OLD], "{}", st.noun);
        }
    }

    #[test]
    fn the_missing_list_drops_a_file_that_is_back_and_keeps_the_rest() {
        let st = &REVIEW;
        let block = format!("{}reviewed_missing:\n  - src/back.rs\n  - src/gone.rs\n", stamp_block(st, &[APP]));
        let store = TestStore::with_meta("demo", &format!("{META}{block}"));
        store.put_artifact("demo", "tasks.md", "- [x] 1 a\n");
        add_round(st, &store, "demo", &format!("**Scope**: {APP}, src/back.rs\n")).expect("recheck round");
        let files = [
            file(APP, CarryStatus::Rechecked, Some("merged")),
            file("src/back.rs", CarryStatus::Rechecked, Some("back")),
        ];
        run(&store, &files).expect("carried");
        let meta = meta_of(&store);
        assert_eq!(meta.stamp(st).missing, ["src/gone.rs"]);
        assert!(meta.stamp(st).scope.iter().any(|e| e.path == "src/back.rs"));
    }

    #[test]
    fn a_station_without_a_stamp_is_left_alone() {
        // Scenario「只有另一站有章」：不寫欄位，也不動它的工單。
        for (st, other) in [(&REVIEW, &VERIFY), (&VERIFY, &REVIEW)] {
            let store = stamped_store(&[st], &[APP]);
            add_round(other, &store, "demo", &format!("**Scope**: {APP}\n\n- [WARNING] {APP} — open\n"))
                .expect("the other station is still at work");
            let gate = carry_gate(&store, "demo").expect("gate");
            assert_eq!(gate.stations.len(), 1, "{}", st.noun);
            assert_eq!(gate.stations[0].station.noun, st.noun);
            run(&store, &[file(APP, CarryStatus::SameEdit, Some("merged"))]).expect("carried");
            assert!(!store.meta("demo").contains(other.meta_prefix), "{}: {}", st.noun, store.meta("demo"));
            assert!(store.artifact_exists("demo", other.doc), "{}: its ticket stays", other.noun);
        }
    }

    #[test]
    fn a_ticket_that_cannot_be_deleted_leaves_the_stamps_untouched() {
        // 刪第一張失敗：零寫入。刪第二張失敗：章維持舊指紋。
        for failing in [REVIEW_DOC, VERIFY_DOC] {
            let store = stamped_store(&BOTH, &[APP]);
            for st in BOTH {
                add_round(st, &store, "demo", &format!("**Scope**: {APP}\n")).expect("recheck round");
            }
            let before = store.meta("demo");
            *store.fail_artifact_delete.borrow_mut() = Some(failing.to_string());
            run(&store, &[file(APP, CarryStatus::Rechecked, Some("merged"))]).expect_err("the delete fails");
            assert_eq!((store.meta("demo"), *store.meta_writes.borrow()), (before, 0), "{failing}");
            assert!(store.artifact_exists("demo", failing), "{failing}");
            assert_eq!(store.artifact_exists("demo", REVIEW_DOC), failing == REVIEW_DOC, "review goes first");
        }
    }

    #[test]
    fn a_failed_metadata_write_leaves_the_old_fingerprints() {
        let store = stamped_store(&BOTH, &[APP]);
        let before = store.meta("demo");
        *store.fail_meta_write.borrow_mut() = Some("demo".to_string());
        run(&store, &[file(APP, CarryStatus::SameEdit, Some("merged"))]).expect_err("the write fails");
        assert_eq!(store.meta("demo"), before);
        for st in BOTH {
            assert_eq!(freshness(st, &meta_of(&store), &done(), &tree(&[(APP, "merged")])), Freshness::Stale);
        }
    }

    #[test]
    fn a_new_stamp_drops_the_carry_record() {
        // Scenario「重新蓋章移除沿用記錄」。
        for st in BOTH {
            let store = stamped_store(&[st], &[APP]);
            run(&store, &[file(APP, CarryStatus::SameEdit, Some("merged"))]).expect("carried");
            let key = format!("{}_carried_at:", st.meta_prefix);
            assert!(store.meta("demo").contains(&key), "{}", st.noun);
            add_round(st, &store, "demo", &format!("**Scope**: {APP}\n")).expect("a full round");
            let files = tree(&[(APP, "merged")]);
            stamp(st, &store, "demo", false, None, None, None, &files, &|p| files(p).is_some()).expect("stamped");
            assert!(!store.meta("demo").contains(&key), "{}: {}", st.noun, store.meta("demo"));
        }
    }

    // --- 前置檢查：不成立就不核對 ---

    /// 前置檢查拒絕的訊息；拒絕時什麼都沒寫。
    fn refused(store: &TestStore, change: &str) -> String {
        let before = store.meta("demo");
        let err = carry_gate(store, change).err().expect("refused");
        assert_eq!((store.meta("demo"), *store.meta_writes.borrow()), (before, 0));
        err.to_string()
    }

    #[test]
    fn a_change_without_a_stamp_is_refused_even_with_a_ticket() {
        let store = stamped_store(&[], &[]);
        assert!(refused(&store, "demo").contains("no quality stamp to carry"));
        add_round(&REVIEW, &store, "demo", &format!("**Scope**: {APP}\n")).expect("round");
        assert!(refused(&store, "demo").contains("no quality stamp to carry"));
        assert!(refused(&store, "ghost").contains("change not found: ghost"));
        assert!(refused(&store, "../demo").contains("invalid change name"));
    }

    #[test]
    fn open_code_tasks_or_another_task_count_are_refused() {
        for (tasks, named) in [("- [ ] 1 a\n", "0/1 code tasks"), ("- [x] 1 a\n- [x] 2 b\n", "1 task(s)")] {
            let store = stamped_store(&[&VERIFY], &[APP]);
            store.put_artifact("demo", "tasks.md", tasks);
            let message = refused(&store, "demo");
            assert!(message.contains(named) && message.contains("verify"), "{message}");
        }
    }

    #[test]
    fn a_must_fix_finding_in_the_last_round_is_refused_even_when_accepted() {
        for line in ["- [CRITICAL] app.txt — broken", "- [WARNING] app.txt — fragile (accepted)"] {
            let store = stamped_store(&BOTH, &[APP]);
            add_round(&VERIFY, &store, "demo", &format!("**Scope**: {APP}\n\n{line}\n")).expect("round");
            let message = refused(&store, "demo");
            assert!(message.contains("verify ticket") && message.contains("1 outstanding must-fix"), "{message}");
            assert!(store.artifact_exists("demo", VERIFY_DOC), "the ticket stays");
        }
        // SUGGESTION 不擋，修好的上一輪也不擋。
        let store = stamped_store(&BOTH, &[APP]);
        let round = |findings: &str| format!("**Scope**: {APP}\n\n{findings}\n");
        add_round(&VERIFY, &store, "demo", &round("- [WARNING] app.txt — fragile")).expect("round 1");
        add_round(&VERIFY, &store, "demo", &round("- [SUGGESTION] app.txt — nit")).expect("round 2");
        let gate = carry_gate(&store, "demo").expect("gate");
        let ticket = gate.stations[1].ticket.as_ref().expect("the open ticket");
        assert_eq!((ticket.paths.as_slice(), ticket.rounds), (&[APP.to_string()][..], 2));
    }

    #[test]
    fn a_write_between_the_gate_and_the_carry_is_refused_and_kept() {
        // The comparison with git takes a while, and one process can hold other
        // calls on the same change: what one of them wrote must not be lost.
        let round = format!("**Scope**: {APP}\n\n- [SUGGESTION] app.txt — nit\n");
        type Write = fn(&TestStore, &str);
        let writes: [(&str, Write); 2] = [
            ("the metadata", |store, _| {
                let written = format!("{}owner: me\n", store.meta("demo"));
                store.metas.borrow_mut().insert("demo".into(), written);
            }),
            ("the ticket", |store, round| {
                add_round(&VERIFY, store, "demo", round).expect("another round");
            }),
        ];
        for (what, write) in writes {
            let store = stamped_store(&BOTH, &[APP]);
            add_round(&VERIFY, &store, "demo", &round).expect("round 1");
            let gate = carry_gate(&store, "demo").expect("gate");
            write(&store, &round);
            let (meta, ticket) = (store.meta("demo"), store.read_artifact("demo", VERIFY_DOC));
            let files = [file(APP, CarryStatus::SameEdit, Some("new\n"))];
            let verdicts: Vec<_> =
                gate.stations.iter().map(|station| CarryVerdicts { station, files: files.to_vec() }).collect();
            let err = super::carry(&store, &gate, &verdicts, HEAD).expect_err(what);
            assert!(err.is::<crate::command::Refusal>(), "{what}: {err}");
            let message = err.to_string();
            assert!(message.contains("'demo'") && message.contains("speclink review carry"), "{what}: {message}");
            assert_eq!((store.meta("demo"), store.read_artifact("demo", VERIFY_DOC)), (meta, ticket), "{what}");
        }
    }
}
