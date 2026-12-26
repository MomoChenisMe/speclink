//! The two quality stations: review and verify.
//!
//! The clap subcommands of both are normalized into one [`StationVerb`], so
//! the two stations share a single ticket flow instead of duplicating it. The
//! stations' own words and their snapshot namespace are in [`StationSide`].

use anyhow::{bail, Result};
use speclink_core as core;
use speclink_host::change_diff::{self, split_scope};

use crate::facts::{station_change_not_found, coded, engine_command, git_precondition, reworded, Run};
use crate::remote::RemoteRun;
use core::command::ErrorCode;
use core::station::{CarryState, CarryVerdicts};
use core::store::Store;
use speclink_remote::{convert, RemoteError};
use speclink_verbs::families::station::{ReviewArgs, ReviewCommands, VerifyArgs, VerifyCommands};
use speclink_verbs::render::station::{self as render, StationAction};
use speclink_verbs::render::{JsonForm, Paint, Rendered, Text};
use speclink_verbs::{ParsedVerb, ToCommand, VerbInputs};

/// 兩個品質站共用的動詞：clap 的兩個子命令 enum 各自保留自己的說明文字與
/// 旗標可用性（verify 無 `prepare` 與 `carry`），在此正規化為同一組動詞，
/// 往下只有一份實作。
#[derive(Clone, Copy)]
pub(super) struct StationVerb<'v> {
    /// The verb this one stands for: how it reads stdin is in there.
    verb: &'v ParsedVerb,
    side: &'static StationSide,
    change: &'v str,
    act: StationAct<'v>,
}
#[derive(Clone, Copy)]
enum StationAct<'v> {
    Scope { json: bool, base: Option<&'v str>, candidate_hash: Option<&'v str>, include_hunk: &'v [String] },
    AddRound,
    Show { json: bool, detail: bool },
    Stamp { accept: bool, agent: Option<&'v str> },
    Discard,
}
/// 一個品質站在這一層的全部站別差異：引擎常數組（工單檔名、meta 前綴、
/// 訊息用詞）與 host-local snapshot namespace。
struct StationSide {
    station: &'static core::station::Station,
    ns: change_diff::StationNs,
}
static REVIEW: StationSide =
    StationSide { station: &core::station::REVIEW, ns: change_diff::StationNs::Review };
static VERIFY: StationSide =
    StationSide { station: &core::station::VERIFY, ns: change_diff::StationNs::Verify };

/// `review` 的子指令。`prepare`（Apply baseline 的兩站共用入口）與 `carry`
/// （兩站共用的一次沿用）只掛在 review 底下，不屬於單一站的工單流程。
#[derive(Clone, Copy)]
pub(super) enum ReviewVerb<'v> {
    Ticket(StationVerb<'v>),
    Prepare(PrepareReq<'v>),
    Carry(CarryReq<'v>),
}
pub(super) fn review_verb<'v>(verb: &'v ParsedVerb, a: &'v ReviewArgs) -> ReviewVerb<'v> {
    let (change, act) = match &a.command {
        ReviewCommands::Prepare { change, base, from } => {
            return ReviewVerb::Prepare(PrepareReq { change, base: base.as_deref(), from: from.as_deref() })
        }
        ReviewCommands::Carry { change, base, stamped, json } => {
            return ReviewVerb::Carry(CarryReq { change, base, stamped, json: *json })
        }
        ReviewCommands::Scope { change, json, base, candidate_hash, include_hunk } => {
            (change, scope_act(*json, base, candidate_hash, include_hunk))
        }
        ReviewCommands::AddRound { change, .. } => (change, StationAct::AddRound),
        ReviewCommands::Show { change, json, detail } => (change, StationAct::Show { json: *json, detail: *detail }),
        ReviewCommands::Stamp { change, accept, agent } => {
            (change, StationAct::Stamp { accept: *accept, agent: agent.as_deref() })
        }
        ReviewCommands::Discard { change } => (change, StationAct::Discard),
    };
    ReviewVerb::Ticket(StationVerb { verb, side: &REVIEW, change, act })
}
pub(super) fn verify_verb<'v>(verb: &'v ParsedVerb, a: &'v VerifyArgs) -> StationVerb<'v> {
    let (change, act) = match &a.command {
        VerifyCommands::Scope { change, json, base, candidate_hash, include_hunk } => {
            (change, scope_act(*json, base, candidate_hash, include_hunk))
        }
        VerifyCommands::AddRound { change, .. } => (change, StationAct::AddRound),
        VerifyCommands::Show { change, json, detail } => (change, StationAct::Show { json: *json, detail: *detail }),
        VerifyCommands::Stamp { change, accept, agent } => {
            (change, StationAct::Stamp { accept: *accept, agent: agent.as_deref() })
        }
        VerifyCommands::Discard { change } => (change, StationAct::Discard),
    };
    StationVerb { verb, side: &VERIFY, change, act }
}
fn scope_act<'v>(
    json: bool,
    base: &'v Option<String>,
    candidate_hash: &'v Option<String>,
    include_hunk: &'v [String],
) -> StationAct<'v> {
    StationAct::Scope { json, base: base.as_deref(), candidate_hash: candidate_hash.as_deref(), include_hunk }
}
/// `review prepare` 的參數：不帶旗標是 Apply 起點；`--base`（可帶 `--from`）
/// 以可信 commit 重設基準並承接快照。
#[derive(Clone, Copy)]
pub(super) struct PrepareReq<'v> {
    change: &'v str,
    base: Option<&'v str>,
    from: Option<&'v std::path::Path>,
}
/// `review prepare` 的本機臂（驗證站無此動詞：Apply baseline 兩站共用）。
pub(super) fn prepare(run: &Run, req: PrepareReq) -> Result<()> {
    let store = run.store();
    if !core::model::change_exists(&store, req.change) {
        return Err(station_change_not_found(req.change));
    }
    // started 判讀走 fail-closed 解析：壞 meta 不得被讀作「未開始」。
    let raw_meta = store.read_change_meta(req.change);
    let meta = core::model::ChangeMeta::from_text(raw_meta.as_deref())
        .map_err(|e| coded(ErrorCode::InvalidConfig, e))?;
    let ticket_open = |st: &core::station::Station| Ok(store.artifact_exists(req.change, st.doc));
    run_prepare(run, &req, meta.started_at.is_some(), ticket_open)
}
#[derive(Clone, Copy)]
pub(super) struct CarryReq<'v> {
    change: &'v str,
    base: &'v str,
    stamped: &'v str,
    json: bool,
}
/// `review carry`：合併（rebase）後沿用兩站的章。守門與寫入在引擎，讀 git 與工作目錄的
/// 核對在 host，這裡只把兩邊接起來。
pub(super) fn carry(run: &Run, req: CarryReq) -> Result<()> {
    let store = run.store();
    let gate = core::station::carry_gate(&store, req.change)?;
    let checked = speclink_host::stamp_carry::assess(run.ws(), req.base, req.stamped, &gate.stations)
        .map_err(git_precondition)?;
    let state = core::station::carry(&store, &gate, &checked.stations, &checked.head)?;
    report_carry(run, req, state, &checked.stations)
}
/// 一次沿用的輸出與收尾，兩種專案共用。
fn report_carry(run: &Run, req: CarryReq, state: CarryState, stations: &[CarryVerdicts]) -> Result<()> {
    let rendered = render::carry(req.change, state, stations, run.options(req.json));
    if state == CarryState::NeedsRecheck {
        // The files to recheck are the failure's own message.
        let message = rendered.stderr.trim_end().to_string();
        return needs_decision(run, Rendered { stderr: String::new(), ..rendered }, message);
    }
    run.emit(rendered);
    // A consumed ticket ends its station's loop, the same as a stamp does.
    for side in [&REVIEW, &VERIFY] {
        if stations.iter().any(|v| v.station.station.id == side.station.id && v.station.ticket.is_some()) {
            clear_snapshots(run, side, req.change);
        }
    }
    Ok(())
}
/// A result that is a failure and has a structured value the caller goes on
/// with (the files, the hunks, the fingerprints): the value carries the
/// failure's text as `failure`, the stdout text does not.
fn needs_decision(run: &Run, mut rendered: Rendered, message: String) -> Result<()> {
    if let Some(value) = &mut rendered.json {
        value["failure"] = serde_json::json!(message);
    }
    run.emit(rendered);
    Err(coded(ErrorCode::Refused, message))
}
/// 兩站的本機臂。
pub(super) fn ticket(run: &Run, StationVerb { verb, side, change, act }: StationVerb) -> Result<()> {
    let store = run.store();
    let st = side.station;
    match act {
        StationAct::Scope { json, base, candidate_hash, include_hunk } => {
            if !core::model::change_exists(&store, change) {
                return Err(station_change_not_found(change));
            }
            let ticket = store
                .artifact_exists(change, st.doc)
                .then(|| core::station::show(st, &store, change))
                .transpose()?
                .map(|t| change_diff::TicketBinding {
                    patch_hash_chain: patch_hash_chain(
                        t.rounds.iter().map(|r| r.patch_hash.as_deref()),
                    ),
                    finding_paths: t
                        .last_round()
                        .findings
                        .iter()
                        .map(|f| f.path.clone())
                        .collect(),
                });
            let names = store.list_changes().into_iter().map(|c| c.name).collect();
            let claims = local_touched_claims(&store, change, names);
            let req = change_diff::ScopeRequest {
                change: change.to_string(),
                touched_paths: claims.touched_paths,
                other_claims: claims.other_claims,
                ticket,
                base_override: base.map(str::to_string),
                candidate_hash: candidate_hash.map(str::to_string),
                include_hunks: include_hunk.to_vec(),
                station: side.ns,
            };
            run_scope(run, st, &req, json)?;
        }
        StationAct::AddRound => {
            let content = run.stdin(verb.stdin_policy()).unwrap_or_default();
            // 查無 change 或工單都讀作「沒有既有輪次」——查無的報錯留給 add_round。
            let existing = match core::station::show(st, &store, change) {
                Ok(ticket) => ticket.rounds,
                Err(e) if e.is::<core::station::NotFound>() => Vec::new(),
                Err(e) => return Err(e),
            };
            ensure_finding_paths(run, st, &existing, &content)?;
            let round = core::station::add_round(st, &store, change, &content)?;
            emit_action(run, st, StationAction::AddRound(round), change);
        }
        StationAct::Show { json, detail } => {
            // 人眼路徑與 `--json --detail` 都要原文；`--json` 本身只要解析後的工單。
            // 三條路都是同一次讀取。
            let (ticket, doc) = core::station::show_with_content(st, &store, change)?;
            run.emit(render::show(st, change, &ticket, doc.as_deref(), detail, run.options(json)));
        }
        StationAct::Stamp { accept, agent } => {
            if verb.brings_stamp_scope() {
                stamp_given_scope(run, &store, verb)?;
            } else {
                stamp_checkout(run, &store, st, change, accept, agent)?;
            }
            emit_action(run, st, StationAction::Stamp, change);
            clear_snapshots(run, side, change);
        }
        StationAct::Discard => {
            core::station::discard(st, &store, change)?;
            emit_action(run, st, StationAction::Discard, change);
            clear_snapshots(run, side, change);
        }
    }
    Ok(())
}
/// 蓋章，指紋由這個 checkout 的檔案算出。
fn stamp_checkout(
    run: &Run,
    store: &dyn Store,
    st: &core::station::Station,
    change: &str,
    accept: bool,
    agent: Option<&str>,
) -> Result<()> {
    let root = &run.ws().root;
    let read_file = |p: &str| core::util::read_bytes_opt(&root.join(p));
    let file_exists = |p: &str| root.join(p).is_file();
    // The stamp records HEAD only when the ticket's scope union has the
    // same content on HEAD as in the work tree. No ticket to read gives
    // no commit; the engine's stamp reports the missing ticket.
    let head = core::station::show(st, store, change).ok().and_then(|ticket| {
        let scopes = ticket.rounds.iter().flat_map(|r| r.scope.iter().map(String::as_str));
        let (present, gone) = split_scope(root, scopes);
        core::tasks::head_commit_for_scope(root, &present, &gone)
    });
    core::station::stamp(
        st,
        store,
        change,
        accept,
        run.actor().as_deref(),
        agent,
        head.as_deref(),
        &read_file,
        &file_exists,
    )?;
    Ok(())
}
/// 帶 `--stdin` 的蓋章：指紋由呼叫端給，照引擎命令的守門蓋章。CLI 不認得這個旗標。
fn stamp_given_scope(run: &Run, store: &dyn Store, verb: &ParsedVerb) -> Result<()> {
    let stdin = run.stdin(verb.stdin_policy());
    let cmd = engine_command(verb.to_command(VerbInputs { stdin, ..Default::default() }))?;
    let _: core::command::StampOutcome = run.execute(store, cmd)?;
    Ok(())
}
/// 三個「動作完成」動詞的成功行。這三個動詞沒有 --json 旗標。
fn emit_action(run: &Run, st: &core::station::Station, action: StationAction, change: &str) {
    run.emit(render::action(st, action, change, run.options(false)));
}
/// add-round 寫入前的 finding 路徑檢查（本機／remote 兩臂共用）：規則是引擎的
/// 純函式，免檢查前綴取自 host 範圍解析同一份排除清單（規格目錄與 `.speclink`）。違規即
/// invalid_argv 非零、零寫入，stderr 逐條點名。
fn ensure_finding_paths(
    run: &Run,
    st: &core::station::Station,
    existing: &[core::station::Round],
    content: &str,
) -> Result<()> {
    let exempt = change_diff::non_review_dirs(run.ws());
    let violations = core::station::finding_path_violations(st, existing, content, &exempt)?;
    if violations.is_empty() {
        return Ok(());
    }
    let lines: Vec<String> = violations.iter().map(|v| format!("  - {v}")).collect();
    bail!(core::command::InvalidContent(format!(
        "finding paths rejected — nothing was written to the {} ticket:\n{}",
        st.noun,
        lines.join("\n")
    )));
}
/// `review prepare` 的唯一實作（local／remote 共用）：sidecar 全在本地
/// checkout，只有「是否已開工」這件事實由各自的 store 提供。
///
/// initial／kept 靜默（spec：stdout 為空）；late／unavailable 以 stderr 警告但
/// 仍 exit 0，讓 apply 可以繼續。`--base` 走重設：工單是否未結由各自的 store
/// 回答（`ticket_open`），host 只管 Git 與 sidecar。
fn run_prepare(
    run: &Run,
    req: &PrepareReq,
    started: bool,
    ticket_open: impl Fn(&core::station::Station) -> Result<bool>,
) -> Result<()> {
    let change = req.change;
    // The snapshot's folder is named after the change.
    core::model::ensure_change_name(change)?;
    if let Some(base) = req.base {
        let mut open = Vec::new();
        for side in [&REVIEW, &VERIFY] {
            if ticket_open(side.station)? {
                open.push(side.station.noun);
            }
        }
        let relative_to = &run.checkout.relative_to;
        let from = req.from.map(|given| change_diff::CarrySource { given, relative_to });
        change_diff::prepare_at(run.ws(), change, base, &open, from).map_err(git_precondition)?;
        return Ok(());
    }
    match change_diff::prepare(run.ws(), change, started)? {
        change_diff::PrepareOutcome::Captured(_)
        | change_diff::PrepareOutcome::KeptExisting(_) => {}
        change_diff::PrepareOutcome::Late(_) => run.warn(format!(
            "Warning: baseline for '{change}' was captured late (the change already started) \
             — review scope will need an explicit trusted --base fixed point"
        )),
        change_diff::PrepareOutcome::Unavailable(_) => run.warn(
            "Warning: no git checkout found — baseline recorded as unavailable; review scope \
             will need an explicit trusted --base fixed point"
        ),
    }
    Ok(())
}
/// 工單各輪的 patchHash 鏈（新→舊）——validation 回走重建 adjacent 段的依據。
/// 末輪沒有 patchHash（legacy 輪）時回空鏈：驗證輪據此 fail closed，不拿更早
/// 一輪的快照冒充末輪。
fn patch_hash_chain<'a>(
    rounds: impl DoubleEndedIterator<Item = Option<&'a str>>,
) -> Vec<String> {
    let mut newest_first = rounds.rev();
    match newest_first.next() {
        Some(Some(last)) => {
            std::iter::once(last).chain(newest_first.flatten()).map(str::to_string).collect()
        }
        _ => Vec::new(),
    }
}
/// 一輪 scope 請求的認領輸入：本 change 的 touched 與其他 active change 的
/// 重疊認領，由兩臂各自的 evidence 來源算好帶進來。
#[derive(Default)]
struct ScopeClaims {
    touched_paths: Vec<String>,
    other_claims: Vec<change_diff::ActiveClaim>,
}
/// 本機的認領來源：本 change 與其他 active change 的 touched 都讀 host-local
/// 的 evidence 記錄；記錄缺席＝零認領。
fn local_touched_claims(
    store: &dyn Store,
    change: &str,
    other_change_names: Vec<String>,
) -> ScopeClaims {
    let touched_paths = core::tasks::TouchedRecord::load(store, change).all_files();
    let other_claims = other_change_names
        .into_iter()
        .filter(|name| name != change)
        .filter_map(|name| {
            let paths = core::tasks::TouchedRecord::load(store, &name).all_files();
            (!paths.is_empty())
                .then_some(change_diff::ActiveClaim { change: name, paths })
        })
        .collect();
    ScopeClaims { touched_paths, other_claims }
}
/// remote 模式的認領來源（design D1、D4）：本 change 與其他 active change 的
/// touched 都經 typed client 讀 server 的 change evidence——remote 下本地沒有
/// evidence 檔。任一讀取失敗即中止（design D6）：靜默降級成空認領會把連線
/// 問題偽裝成 needsInput。空 entries 是正常狀態（從未記錄）＝零認領。
fn remote_touched_claims(
    run: &RemoteRun,
    change: &str,
    other_change_names: &[String],
) -> Result<ScopeClaims> {
    let touched_paths = remote_evidence_files(run, change)?;
    // server 是外部邊界：本 change 的認領會進 git pathspec，magic 前綴（:）
    // 會靜默縮小審查面、不能靠 git 喊停，越界（..）與絕對路徑一併在這裡
    // 指名拒絕。other claims 只做重疊比對、不進 git，不設限。
    if let Some(bad) = touched_paths.iter().find(|p| hostile_pathspec(p)) {
        bail!(
            "evidence for change '{change}' claims a path that cannot enter the review scope: {bad}"
        );
    }
    let mut other_claims = Vec::new();
    for name in other_change_names.iter().filter(|name| *name != change) {
        let paths = remote_evidence_files(run, name)?;
        if !paths.is_empty() {
            other_claims
                .push(change_diff::ActiveClaim { change: name.clone(), paths });
        }
    }
    Ok(ScopeClaims { touched_paths, other_claims })
}
/// 一個 change 的 server evidence → touched 聯集。錯誤指名是哪個 change 的
/// evidence 讀不到（RemoteError 只有通用訊息，多 change 讀取下不指名就無從
/// 排查）。聯集語意直接複用引擎的 all_files（design D2；head commit 僅存證，
/// all_files 不消費它——design D3）：wire entry 與引擎 entry 是鏡射形狀
///（server 端 pinned），逐欄搬運、不解讀。
fn remote_evidence_files(run: &RemoteRun, change: &str) -> Result<Vec<String>> {
    let resp = run
        .client()
        .change_evidence(change)
        .map_err(|e| {
            let message = format!("could not read change evidence for '{change}': {e}");
            reworded(e, message)
        })?;
    let entries = resp
        .entries
        .into_iter()
        .map(|e| core::tasks::EvidenceEntry {
            task_id: e.task_id,
            task_desc: e.task_desc,
            actor: e.actor,
            repo: e.repo,
            head_commit: e.head_commit,
            touched_files: e.touched_files,
            recorded_at: e.recorded_at,
        })
        .collect();
    Ok(core::tasks::TouchedRecord { entries, ..Default::default() }.all_files())
}
/// 進 git pathspec 前的邊界檢查：magic 前綴、絕對路徑與 `..` 越界。
fn hostile_pathspec(p: &str) -> bool {
    p.starts_with(':') || p.starts_with('/') || p.split(['/', '\\']).any(|seg| seg == "..")
}
/// scope 的解析與呈現（local／remote／兩站共用——resolved payload 逐位元同形的
/// 唯一保證）。needsInput 送出結構化的值後以失敗收場。
///
/// scope 的輸出文字留在這裡，不在 speclink-verbs：它由 speclink-host 的型別組成（檔案與
/// hunk、需要決定的原因），而 speclink-verbs 不依賴那個 crate。
fn run_scope(run: &Run, st: &core::station::Station, req: &change_diff::ScopeRequest, json: bool) -> Result<()> {
    core::model::ensure_change_name(&req.change)?;
    let options = run.options(json);
    match change_diff::resolve_scope(run.ws(), req).map_err(git_precondition)? {
        change_diff::ScopeOutcome::Resolved(r) => {
            let value = JsonForm::pretty(&serde_json::json!({
                "change": r.change,
                "phase": r.phase.as_str(),
                "state": "resolved",
                "baseCommit": r.base_commit,
                "candidateHash": r.candidate_hash,
                "patchHash": r.patch_hash,
                "paths": r.paths,
                "files": r.files,
                "patch": r.patch,
                "outOfScopeChanged": r.out_of_scope_changed,
            }));
            run.emit(Rendered::of(options, Some(value), |paint| resolved_human(st, &r, paint)));
            Ok(())
        }
        change_diff::ScopeOutcome::NeedsInput(n) => {
            let value = JsonForm::pretty(&serde_json::json!({
                "change": n.change,
                "phase": n.phase.as_str(),
                "state": "needsInput",
                "candidateHash": n.candidate_hash,
                "ambiguousPaths": n.ambiguous_paths,
                "files": n.files,
            }));
            // The human form is the failure's message alone.
            let rendered = Rendered::of(options, Some(value), |_| Text::default());
            needs_decision(run, rendered, scope_needs_input_message(st, &n))
        }
    }
}
fn resolved_human(st: &core::station::Station, r: &change_diff::ResolvedScope, paint: &Paint) -> Text {
    let hunk_count: usize = r.files.iter().map(|f| f.hunks.len()).sum();
    let mut stdout = format!(
        "{} Frozen {} scope for change '{}'\n  Patch: {}\n  Scope: {} file(s), {} hunk(s){}\n",
        paint.green("✓"),
        r.phase.as_str(),
        r.change,
        r.patch_hash,
        r.paths.len(),
        hunk_count,
        attribution_breakdown(&r.files)
    );
    // 範圍外變動＝從未進本站檢查面的候選檔又動了：轉知使用者，不入檢查面。
    if !r.out_of_scope_changed.is_empty() {
        stdout.push_str(&format!(
            "  Changed outside the {} scope: {}\n",
            st.noun_phrase,
            r.out_of_scope_changed.join(", ")
        ));
    }
    Text { stdout, stderr: String::new() }
}
/// 驗證輪計數行的三類出身補述（design D4）：discovery 沒有上輪可歸因，回空字串。
fn attribution_breakdown(files: &[change_diff::FileDelta]) -> String {
    use speclink_host::change_diff::Attribution;
    let count = |a: Attribution| files.iter().filter(|f| f.attribution == Some(a)).count();
    let (finding, adjacent, new) =
        (count(Attribution::Finding), count(Attribution::Adjacent), count(Attribution::New));
    if finding + adjacent + new == 0 {
        return String::new();
    }
    format!(" — {finding} finding, {adjacent} adjacent, {new} new")
}
/// stamp／discard 後清本站的 host-local snapshots（Apply baseline 與另一站的
/// snapshots 保留——design D8）。清除失敗僅警告——canonical 工單／metadata
/// mutation 已完成，不回滾。
fn clear_snapshots(run: &Run, side: &StationSide, change: &str) {
    if let Err(e) = change_diff::clear_snapshots(run.ws(), change, side.ns) {
        run.warn(format!(
            "Warning: could not clear {} snapshots for '{change}': {e}",
            side.station.noun_phrase
        ));
    }
}
/// needsInput 的 stderr 說明：原因、ambiguous paths 與三種處置（可信 --base、
/// hash-pinned --include-hunk、隔離 worktree）。
fn scope_needs_input_message(
    st: &core::station::Station,
    n: &change_diff::ScopeNeedsInput,
) -> String {
    use speclink_host::change_diff::AmbiguityReason;
    let mut lines = vec![format!("{} scope for '{}' needs input:", st.noun, n.change)];
    for reason in &n.reasons {
        lines.push(match reason {
            AmbiguityReason::BaselineMissing => {
                "  - no Apply baseline was captured for this change".to_string()
            }
            AmbiguityReason::BaselineLate => {
                "  - the baseline was captured late (change already started)".to_string()
            }
            AmbiguityReason::BaselineUnavailable => {
                "  - the baseline has no usable git fixed point".to_string()
            }
            AmbiguityReason::BaseUnresolvable(e) => format!("  - {e}"),
            AmbiguityReason::DirtyAtStart(paths) => {
                format!("  - touched paths were already dirty at start: {}", paths.join(", "))
            }
            AmbiguityReason::ActiveOverlap { change, paths } => format!(
                "  - active change '{change}' also claims: {}",
                paths.join(", ")
            ),
            AmbiguityReason::EmptyTouched => {
                "  - no touched files recorded — the whole worktree is never auto-reviewed"
                    .to_string()
            }
        });
    }
    if !n.ambiguous_paths.is_empty() {
        lines.push(format!("  ambiguous paths: {}", n.ambiguous_paths.join(", ")));
    }
    lines.push("resolve it explicitly by one of:".to_string());
    // Only discovery ever needs input: a validation round resolves its scope by
    // content movement against the frozen snapshot chain, so all three
    // disposals here address a discovery fixed point.
    lines.push("  1. pass a trusted fixed point with --base <rev>".to_string());
    lines.push(
        "  2. pin hunks with --candidate-hash <sha256> and --include-hunk <id> (repeatable)"
            .to_string(),
    );
    lines.push("  3. redo the work in an isolated worktree".to_string());
    lines.join("\n")
}
#[cfg(test)]
mod patch_hash_chain_tests {
    //! Ticket→TicketBinding 的 patchHash 鏈組裝（spec「frozen snapshot 綁定
    //! discovery 與 validation patch」的回走鏈輸入）：新→舊、legacy 空洞跳過、
    //! 末輪 legacy＝空鏈（驗證輪據此 fail closed，不拿舊輪冒充末輪）。
    use super::patch_hash_chain;

    #[test]
    fn newest_first_and_legacy_gaps_skipped() {
        let rounds = [Some("sha256:r1"), None, Some("sha256:r3")];
        assert_eq!(
            patch_hash_chain(rounds.iter().map(|h| *h)),
            vec!["sha256:r3".to_string(), "sha256:r1".to_string()],
            "鏈序新→舊，中段 legacy 輪跳過"
        );
    }

    #[test]
    fn legacy_last_round_yields_an_empty_chain_even_with_older_hashes() {
        let rounds = [Some("sha256:r1"), Some("sha256:r2"), None];
        assert_eq!(
            patch_hash_chain(rounds.iter().map(|h| *h)),
            Vec::<String>::new(),
            "末輪無 hash 時不得拿舊輪快照冒充末輪"
        );
        assert_eq!(patch_hash_chain([None].iter().map(|h| *h)), Vec::<String>::new());
        assert_eq!(
            patch_hash_chain(std::iter::empty::<Option<&str>>()),
            Vec::<String>::new(),
            "空工單＝空鏈"
        );
    }
}
/// `review prepare` 的 remote 面：sidecar 仍在本地 checkout，先做 remote read
/// （存在＋startedAt），失敗即零 sidecar effects。listing 的 status 只由任務
/// 完成度推導，不能當「已開工」讀。
pub(super) fn remote_prepare(run: &RemoteRun, req: PrepareReq) -> Result<()> {
    let summary = run
        .client()
        .list_changes()?
        .changes
        .into_iter()
        .find(|c| c.name == req.change)
        .ok_or_else(|| station_change_not_found(req.change))?;
    let ticket_open = |st: &core::station::Station| {
        Ok(run.client().station_ticket_if_any(st.noun, req.change)?.is_some())
    };
    run_prepare(run, &req, summary.started_at.is_some(), ticket_open)
}
/// `review carry` 的 remote 臂：章與工單在 Server，git 與檔案在這個 checkout。核對和本機
/// 臂是同一份；有東西要寫才送出判定，由 Server 確認它們講的是目前的章與工單。
pub(super) fn remote_carry(run: &RemoteRun, req: CarryReq) -> Result<()> {
    // 舊 Server 沒有這兩個端點：讀 git 之前就說清楚（remote-stale-stamp-guard D6）。
    if !run.specs.carries_stamps {
        return Err(coded(
            ErrorCode::Refused,
            "this server does not support carrying quality stamps over — nothing was written; after the merge, \
             run the stamped stations again, or update the server first",
        ));
    }
    let stations = convert::carry_stations(run.client().stamps(req.change)?)?;
    // 路徑是 Server 給的，接下來要拿去讀這個 checkout 的檔。
    for station in &stations {
        station.covered().into_keys().try_for_each(core::station::ensure_repo_relative)?;
    }
    let checked = speclink_host::stamp_carry::assess(run.ws(), req.base, req.stamped, &stations)
        .map_err(git_precondition)?;
    let state = core::station::carry_state(&checked.stations);
    if state == CarryState::Carried {
        let request = convert::carry_request(&checked.head, &checked.stations);
        let written = run.client().carry_stamps(req.change, &request).map_err(|e| match e.reason.as_deref() {
            // 別人的寫入和這一次在 Server 上撞在一起：對使用者來說和章已經換過是同一件事。
            Some("revision_conflict") => {
                coded(ErrorCode::Refused, core::station::written_while_compared(req.change))
            }
            // 沒有收到 Server 對這次寫入的回答：章可能已經沿用。這時原指令會說章的內容不在
            // --stamped 上，把人導向重跑兩站，所以在這裡說清楚怎麼確認。
            _ if e.status.is_none_or(|status| status >= 500) => RemoteError {
                message: format!(
                    "{}\nthe stamps may be carried over already — when the server answers again, run this command \
                     with `--stamped HEAD`: if it succeeds, they are; if it fails, run it as before",
                    e.message
                ),
                ..e
            }
            .into(),
            _ => e.into(),
        })?;
        if written.state != state.as_str() {
            bail!("the server answered '{}' to a carry it should have written — nothing is known to be carried over", written.state);
        }
    }
    report_carry(run, req, state, &checked.stations)
}
/// 兩個品質站的 remote 動詞（唯一實作落點）：工單經 typed client 的站別端點
/// 讀寫，scope 仍由本地 checkout 的 Host resolver 解析——server 不收 patch、
/// 不收 snapshot，也沒有 Git endpoint。
pub(super) fn remote_ticket(run: &RemoteRun, StationVerb { verb, side, change, act }: StationVerb) -> Result<()> {
    let st = side.station;
    let noun = st.noun;
    match act {
        StationAct::Scope { json, base, candidate_hash, include_hunk } => {
            // 同一 Host resolver：remote 提供 active changes、ticket 與 evidence
            // 事實，Git、baseline、snapshot 全在本地 checkout。
            let changes = run.client().list_changes()?.changes;
            if !changes.iter().any(|c| c.name == change) {
                return Err(station_change_not_found(change));
            }
            let ticket = run.client().station_ticket_if_any(noun, change)?.map(|t| {
                change_diff::TicketBinding {
                    patch_hash_chain: patch_hash_chain(
                        t.rounds.iter().map(|r| r.patch_hash.as_deref()),
                    ),
                    finding_paths: t
                        .last_round
                        .findings
                        .iter()
                        .map(|f| f.path.clone())
                        .collect(),
                }
            });
            let names: Vec<String> = changes.into_iter().map(|c| c.name).collect();
            // validation 輪（ticket 已存在）由凍結快照鏈解析、不消費認領——
            // 不為它讀 evidence，evidence 的失敗面就不會進必然成功的路徑。
            let claims = match &ticket {
                Some(_) => ScopeClaims::default(),
                None => remote_touched_claims(run, change, &names)?,
            };
            let req = change_diff::ScopeRequest {
                change: change.to_string(),
                touched_paths: claims.touched_paths,
                other_claims: claims.other_claims,
                ticket,
                base_override: base.map(str::to_string),
                candidate_hash: candidate_hash.map(str::to_string),
                include_hunks: include_hunk.to_vec(),
                station: side.ns,
            };
            run_scope(run, st, &req, json)
        }
        StationAct::AddRound => {
            let content = run.stdin(verb.stdin_policy()).unwrap_or_default();
            let existing = match run.client().station_ticket_if_any(noun, change)? {
                Some(ticket) => to_station_ticket(ticket)?.rounds,
                None => Vec::new(),
            };
            ensure_finding_paths(run, st, &existing, &content)?;
            let round = run.client().station_add_round(noun, change, &content)?.round;
            // u64→usize：支援平台皆 64-bit，無損（不為不可能的情境設防）。
            emit_action(run, st, StationAction::AddRound(round as usize), change);
            Ok(())
        }
        StationAct::Show { json, detail } => {
            let resp = run.client().station_ticket(noun, change)?;
            // 人眼＋有原文＝純轉印，不碰結構化欄位——這正是原文上 wire 的目的：
            // server 詞彙比 CLI 新（未知 token、新形狀）也不影響印出工單本文。
            // 解析（與其 fail-loud）只留給真正讀 token 的兩條路：--json 與退化摘要。
            if !json {
                if let Some(doc) = &resp.content {
                    run.emit(render::ticket_text(doc, run.options(false)));
                    return Ok(());
                }
            }
            // `--json --detail` gives the text the response carries; an old
            // server sends none, and the key is left out.
            let content = resp.content.clone();
            let ticket = to_station_ticket(resp)?;
            run.emit(render::show(st, change, &ticket, content.as_deref(), detail, run.options(json)));
            Ok(())
        }
        StationAct::Stamp { accept, agent } => {
            let StampFacts { scope, missing, head } = if verb.brings_stamp_scope() {
                given_stamp_facts(run, verb)?
            } else {
                checkout_stamp_facts(run, noun, change)?
            };
            run.client().station_stamp(noun, change, accept, agent, head.as_deref(), &scope, &missing)?;
            emit_action(run, st, StationAction::Stamp, change);
            clear_snapshots(run, side, change);
            Ok(())
        }
        StationAct::Discard => {
            run.client().station_discard(noun, change)?;
            emit_action(run, st, StationAction::Discard, change);
            clear_snapshots(run, side, change);
            Ok(())
        }
    }
}
/// What goes to the Server with a stamp: it has no work tree, so it checks the
/// paths against the ticket and records the rest as it comes.
struct StampFacts {
    scope: Vec<speclink_protocol::command::ReviewScopeEntryDto>,
    missing: Vec<String>,
    head: Option<String>,
}
/// 指紋歸屬（design D4a）：工作樹持有者是這裡——先取工單算 Scope 聯集（鏡射
/// 引擎的正規化：`\`→`/`、去重、排序），逐檔讀 checkout 內容算雜湊，隨請求上
/// wire；server 驗集合相等、不重算。
fn checkout_stamp_facts(run: &RemoteRun, noun: &str, change: &str) -> Result<StampFacts> {
    let ticket = run.client().station_ticket(noun, change)?;
    // 修正可能刪除／改名早輪檢查過的檔：仍存在者算雜湊，已消失者以
    // missing 明示宣告——server 無工作樹，分割由這裡的存在性判定。
    let root = &run.ws().root;
    let (present, missing) =
        split_scope(root, ticket.rounds.iter().flat_map(|r| r.scope.iter().map(String::as_str)));
    let read_file = |p: &str| core::util::read_bytes_opt(&root.join(p));
    let scope = core::station::fingerprint_scope(&present, &read_file)?
        .into_iter()
        .map(|(path, hash)| speclink_protocol::command::ReviewScopeEntryDto { path, hash })
        .collect();
    // HEAD goes with the request only when the scope's content matches it.
    let head = core::tasks::head_commit_for_scope(root, &present, &missing);
    Ok(StampFacts { scope, missing, head })
}
/// 帶 `--stdin` 的蓋章：指紋由呼叫端給，不讀這個 checkout 的檔案。
fn given_stamp_facts(run: &RemoteRun, verb: &ParsedVerb) -> Result<StampFacts> {
    let stdin = run.stdin(verb.stdin_policy());
    let (scope, missing, head) = match engine_command(verb.to_command(VerbInputs { stdin, ..Default::default() }))? {
        core::command::Command::ReviewStamp { scope, missing, head_commit, .. }
        | core::command::Command::VerifyStamp { scope, missing, head_commit, .. } => (scope, missing, head_commit),
        _ => unreachable!("a stamp gives a stamp command"),
    };
    let scope = scope
        .into_iter()
        .map(|entry| speclink_protocol::command::ReviewScopeEntryDto { path: entry.path, hash: entry.hash })
        .collect();
    Ok(StampFacts { scope, missing, head })
}
/// The wire ticket reshaped into the engine's ticket, so `--json` goes through
/// the one payload assembly whose field set is the public contract (and the
/// document body, which is not part of that contract, cannot leak into it).
///
/// An unrecognized phase token is an error, not a silent `None`: it means the
/// server speaks a round vocabulary this CLI does not, and rendering it as a
/// legacy round would state something false about the ticket.
fn to_station_ticket(
    resp: speclink_protocol::command::ReviewTicketResponse,
) -> Result<core::station::Ticket> {
    // 引擎工單的不變量是至少一輪；wire 形狀上允許空陣列，所以這裡是明確
    // 錯誤，不是留給 last_round() 的 expect 去炸。
    if resp.rounds.is_empty() {
        anyhow::bail!(
            "the server returned a ticket with no rounds for change '{}' — cannot render it",
            resp.change
        );
    }
    let rounds = resp
        .rounds
        .into_iter()
        .map(to_station_round)
        .collect::<Result<Vec<_>>>()?;
    Ok(core::station::Ticket { rounds })
}
/// server 端詞彙比這支 CLI 新——靜默吞掉會渲染出錯誤事實，一律報錯。
fn unknown_ticket_token(kind: &str, token: &str) -> anyhow::Error {
    anyhow::anyhow!(
        "unknown {kind} '{token}' from the server — this CLI is older than the server's ticket format"
    )
}
fn to_station_round(
    r: speclink_protocol::command::ReviewRoundDto,
) -> Result<core::station::Round> {
    let phase = match r.phase.as_deref() {
        None => None,
        Some(token) => Some(
            core::station::RoundPhase::parse(token)
                .ok_or_else(|| unknown_ticket_token("round phase", token))?,
        ),
    };
    let findings = r
        .findings
        .into_iter()
        .map(|f| {
            let severity = core::station::Severity::parse(&f.severity)
                .ok_or_else(|| unknown_ticket_token("finding severity", &f.severity))?;
            Ok(core::station::Finding { severity, path: f.path, text: f.text })
        })
        .collect::<Result<Vec<_>>>()?;
    let rules = match r.rules {
        None => None,
        Some(rules) => Some(core::config::ReviewConfig {
            baseline: core::config::ReviewBaseline::parse(&rules.baseline)
                .ok_or_else(|| unknown_ticket_token("rules baseline", &rules.baseline))?,
            critical: rules.critical,
            warning: rules.warning,
            suggestion: rules.suggestion,
        }),
    };
    Ok(core::station::Round {
        index: r.index as usize,
        phase,
        patch_hash: r.patch_hash,
        rules,
        scope: r.scope,
        findings,
    })
}
#[cfg(test)]
mod station_round_tests {
    //! remote 輪次 DTO → 引擎 `Round`：server 端詞彙比這支 CLI 新時一律報錯。
    use super::to_station_round;
    use speclink_protocol::command::{ReviewRoundDto, ReviewRulesDto};

    fn round_with_baseline(baseline: &str) -> ReviewRoundDto {
        ReviewRoundDto {
            index: 1,
            phase: Some("discovery".into()),
            patch_hash: Some(format!("sha256:{}", "a".repeat(64))),
            rules: Some(ReviewRulesDto {
                baseline: baseline.into(),
                critical: vec![],
                warning: vec!["要有測試".into()],
                suggestion: vec![],
            }),
            scope: vec!["src/lib.rs".into()],
            findings: vec![],
        }
    }

    #[test]
    fn rules_map_back_to_the_engine_config() {
        let round = to_station_round(round_with_baseline("replace")).expect("known baseline");
        let rules = round.rules.expect("rules carried");
        assert_eq!(rules.baseline, speclink_core::config::ReviewBaseline::Replace);
        assert_eq!(rules.warning, vec!["要有測試".to_string()]);
    }

    #[test]
    fn an_unknown_baseline_from_the_server_is_an_error() {
        let err = to_station_round(round_with_baseline("strict")).expect_err("unknown baseline");
        let msg = err.to_string();
        assert!(msg.contains("strict") && msg.contains("older than the server"), "{msg}");
    }
}
