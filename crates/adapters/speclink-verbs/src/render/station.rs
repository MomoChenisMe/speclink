//! Output of the two quality stations: review and verify. The stations share
//! every output; the station's own words come from its constants.

use serde_json::{json, Value};
use speclink_core::station::{CarryFile, CarryState, CarryStatus, CarryVerdicts, Round, Station, Ticket};

use super::{JsonForm, Paint, RenderOptions, Rendered, Text};

/// The three verbs that end with one success line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StationAction {
    /// A round was recorded; the number is its index.
    AddRound(usize),
    Stamp,
    Discard,
}

/// The structured value of an action: `add-round` reports the round, `stamp`
/// the change. `discard` has none.
pub fn action_json(action: StationAction, change: &str) -> Option<Value> {
    match action {
        StationAction::AddRound(round) => Some(json!({ "change": change, "round": round })),
        StationAction::Stamp => Some(json!({ "change": change })),
        StationAction::Discard => None,
    }
}

/// `add-round`, `stamp` and `discard`: one success line in the station's
/// words.
pub fn action_human(st: &Station, action: StationAction, change: &str, paint: &Paint) -> Text {
    let mut t = Text::default();
    // The action phrase differs; the frame around it is the same.
    let did = match action {
        StationAction::AddRound(round) => format!("Recorded {} Round {round}", st.noun_phrase),
        StationAction::Stamp => format!("Stamped {}", st.noun_phrase),
        StationAction::Discard => format!("Discarded {} ticket", st.noun_phrase),
    };
    outln!(t, "{} {did} for change '{change}'", paint.green("✓"));
    t
}

pub fn action(st: &Station, action: StationAction, change: &str, options: RenderOptions) -> Rendered {
    let json = action_json(action, change).map(|value| JsonForm::pretty(&value));
    Rendered::of(options, json, |paint| action_human(st, action, change, paint))
}

/// `show --json`: the ticket's rounds. The field set and the null meanings
/// are a public contract; the ticket's text is in it with `--detail` only.
pub fn ticket_json(change: &str, ticket: &Ticket) -> Value {
    json!({
        "change": change,
        "rounds": ticket.rounds.iter().map(Round::to_json).collect::<Vec<_>>(),
        "lastRound": ticket.rounds.last().map(Round::to_json),
    })
}

/// `show`: the ticket's text when there is one. Without it (an old server
/// that sends no text) a structured summary is printed instead.
pub fn show_human(st: &Station, change: &str, ticket: &Ticket, doc: Option<&str>) -> Text {
    if let Some(doc) = doc {
        return ticket_text_human(doc);
    }
    let mut t = Text::default();
    outln!(t, "{} — {change}", st.title);
    for r in &ticket.rounds {
        outln!(t, "\nRound {}", r.index);
        if let Some(phase) = &r.phase {
            outln!(t, "  Phase: {}", phase.as_str());
        }
        if let Some(hash) = &r.patch_hash {
            outln!(t, "  Patch: {hash}");
        }
        if !r.scope.is_empty() {
            outln!(t, "  Scope: {}", r.scope.join(", "));
        }
        for f in &r.findings {
            outln!(t, "  - [{}] {} — {}", f.severity.as_str(), f.path, f.text);
        }
    }
    t
}

/// `show`. With `detail` (`--json --detail`) the JSON form also carries the
/// ticket's text as `content`, when there is one to give; the human form is
/// the same either way.
pub fn show(
    st: &Station,
    change: &str,
    ticket: &Ticket,
    doc: Option<&str>,
    detail: bool,
    options: RenderOptions,
) -> Rendered {
    let mut json = ticket_json(change, ticket);
    if let (true, Some(doc)) = (detail, doc) {
        json["content"] = json!(doc);
    }
    Rendered::of(options, Some(JsonForm::pretty(&json)), |_| show_human(st, change, ticket, doc))
}

fn ticket_text_human(doc: &str) -> Text {
    let mut t = Text::default();
    out!(t, "{doc}");
    t
}

/// The human form of `show` for a caller that holds the ticket's text and
/// does not parse the ticket: the text as it is stored.
pub fn ticket_text(doc: &str, options: RenderOptions) -> Rendered {
    Rendered::of(options, None, |_| ticket_text_human(doc))
}

/// `review carry --json`: every file of every stamped station with its verdict.
fn carry_json(change: &str, state: CarryState, stations: &[CarryVerdicts<'_>]) -> Value {
    let files = |files: &[CarryFile]| {
        files.iter().map(|f| json!({ "path": f.path, "status": f.status.as_str() })).collect::<Vec<_>>()
    };
    json!({
        "change": change,
        "state": state.as_str(),
        "stations": stations
            .iter()
            .map(|v| json!({ "station": v.station.station.noun, "files": files(&v.files) }))
            .collect::<Vec<_>>(),
    })
}

fn carry_human(change: &str, state: CarryState, stations: &[CarryVerdicts<'_>], paint: &Paint) -> Text {
    let mut t = Text::default();
    match state {
        CarryState::Unchanged => {
            outln!(t, "{} The stamps of change '{change}' still hold — no stamped file changed", paint.green("✓"));
        }
        CarryState::Carried => {
            let nouns: Vec<&str> = stations.iter().map(|v| v.station.station.noun).collect();
            // A file both stations cover is one file.
            let updated: std::collections::BTreeSet<&str> = stations
                .iter()
                .flat_map(|v| &v.files)
                .filter(|f| f.status != CarryStatus::Unchanged)
                .map(|f| f.path.as_str())
                .collect();
            outln!(
                t,
                "{} Carried the {} stamp{} of change '{change}' over — {} file{} updated",
                paint.green("✓"),
                nouns.join(" and "),
                if nouns.len() == 1 { "" } else { "s" },
                updated.len(),
                if updated.len() == 1 { "" } else { "s" }
            );
        }
        CarryState::NeedsRecheck => {
            errln!(t, "the stamps of change '{change}' do not cover what the merge brought — recheck these files first:");
            for v in stations {
                let changed: Vec<&str> =
                    v.files.iter().filter(|f| f.status == CarryStatus::Changed).map(|f| f.path.as_str()).collect();
                if !changed.is_empty() {
                    errln!(t, "  {}: {}", v.station.station.noun, changed.join(", "));
                }
            }
            errln!(
                t,
                "nothing was written — record a round over them on each station above, commit, and run this again"
            );
        }
    }
    t
}

/// `review carry`: what became of the stamps of the stations that have one.
/// The files that need a recheck go to stderr with `--json` too: the caller
/// reports that result as a failure.
pub fn carry(
    change: &str,
    state: CarryState,
    stations: &[CarryVerdicts<'_>],
    options: RenderOptions,
) -> Rendered {
    let json = JsonForm::pretty(&carry_json(change, state, stations));
    let text = carry_human(change, state, stations, &Paint::new(options.color));
    let stderr = text.stderr.clone();
    Rendered { stderr, ..Rendered::of(options, Some(json), |_| text) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use speclink_core::station::{CarryStation, Finding, Round, RoundPhase, Severity, REVIEW, VERIFY};

    const PLAIN: Paint = Paint::new(false);
    const COLOR: Paint = Paint::new(true);
    const JSON: RenderOptions = RenderOptions { json: true, color: false };

    #[test]
    fn action_human_uses_the_station_words() {
        let rows = [
            (&REVIEW, StationAction::AddRound(1), "✓ Recorded review Round 1 for change 'ready'\n"),
            (&REVIEW, StationAction::Stamp, "✓ Stamped review for change 'ready'\n"),
            (&REVIEW, StationAction::Discard, "✓ Discarded review ticket for change 'ready'\n"),
            (&VERIFY, StationAction::AddRound(3), "✓ Recorded verification Round 3 for change 'ready'\n"),
            (&VERIFY, StationAction::Stamp, "✓ Stamped verification for change 'ready'\n"),
            (&VERIFY, StationAction::Discard, "✓ Discarded verification ticket for change 'ready'\n"),
        ];
        for (st, action, want) in rows {
            assert_eq!(action_human(st, action, "ready", &PLAIN).stdout, want);
        }
        assert_eq!(
            action_human(&REVIEW, StationAction::Stamp, "ready", &COLOR).stdout,
            "\x1b[32m✓\x1b[0m Stamped review for change 'ready'\n"
        );
    }

    #[test]
    fn action_json_reports_the_round_or_the_change() {
        assert_eq!(action_json(StationAction::AddRound(1), "beta"), Some(json!({ "change": "beta", "round": 1 })));
        assert_eq!(action_json(StationAction::Stamp, "beta"), Some(json!({ "change": "beta" })));
        assert_eq!(action_json(StationAction::Discard, "beta"), None);
        let stamped = action(&VERIFY, StationAction::Stamp, "beta", RenderOptions::default());
        assert_eq!(stamped.stdout, "✓ Stamped verification for change 'beta'\n");
        assert_eq!(stamped.json, Some(json!({ "change": "beta" })));
        let discarded = action(&REVIEW, StationAction::Discard, "beta", JSON);
        assert_eq!(discarded.stdout, "✓ Discarded review ticket for change 'beta'\n");
        assert_eq!(discarded.json, None);
    }

    /// 兩站的判定：`a.rs` 沒變，`app.txt` 在兩站的判定由呼叫端給。
    fn verdicts(review: CarryStatus, verify: CarryStatus) -> [Vec<CarryFile>; 2] {
        [review, verify].map(|status| {
            [("a.rs", CarryStatus::Unchanged), ("app.txt", status)]
                .map(|(path, status)| CarryFile { path: path.into(), status, hash: None, recorded: None })
                .to_vec()
        })
    }

    fn stamped(station: &'static Station) -> CarryStation {
        CarryStation { station, scope: Vec::new(), ticket: None }
    }

    fn carried(state: CarryState, files: &[Vec<CarryFile>; 2], options: RenderOptions) -> Rendered {
        let [review, verify] = [&REVIEW, &VERIFY].map(stamped);
        let of = |station, files: &Vec<CarryFile>| CarryVerdicts { station, files: files.clone() };
        carry("demo", state, &[of(&review, &files[0]), of(&verify, &files[1])], options)
    }

    #[test]
    fn carry_json_lists_every_file_of_every_stamped_station() {
        // spec change-diff-scope「review carry 的指令契約」：`change`／`state`／`stations`
        // 與每站的 `files`（`path`、`status`）。
        let files = verdicts(CarryStatus::Rechecked, CarryStatus::SameEdit);
        let out = carried(CarryState::Carried, &files, JSON);
        assert_eq!(
            out.json,
            Some(json!({
                "change": "demo",
                "state": "carried",
                "stations": [
                    { "station": "review", "files": [
                        { "path": "a.rs", "status": "unchanged" }, { "path": "app.txt", "status": "rechecked" }] },
                    { "station": "verify", "files": [
                        { "path": "a.rs", "status": "unchanged" }, { "path": "app.txt", "status": "sameEdit" }] },
                ],
            }))
        );
        assert!(out.stdout.starts_with("{\n  \"change\": \"demo\",\n  \"state\": \"carried\",\n"), "{}", out.stdout);
        assert_eq!(out.stderr, "");
        for state in [CarryState::Unchanged, CarryState::NeedsRecheck] {
            let files = verdicts(CarryStatus::Changed, CarryStatus::Unchanged);
            let out = carried(state, &files, JSON);
            assert_eq!(out.json.as_ref().unwrap()["state"], state.as_str());
            assert_eq!(serde_json::from_str::<Value>(&out.stdout).ok(), out.json);
        }
    }

    #[test]
    fn carry_human_is_one_line_when_the_stamps_stand() {
        let plain = RenderOptions::default();
        let files = verdicts(CarryStatus::Unchanged, CarryStatus::Unchanged);
        let out = carried(CarryState::Unchanged, &files, plain);
        assert_eq!(out.stdout, "✓ The stamps of change 'demo' still hold — no stamped file changed\n");
        assert_eq!(out.stderr, "");
        // 兩站涵蓋同一個檔只算一次。
        let files = verdicts(CarryStatus::Rechecked, CarryStatus::SameEdit);
        let out = carried(CarryState::Carried, &files, plain);
        assert_eq!(out.stdout, "✓ Carried the review and verify stamps of change 'demo' over — 1 file updated\n");
        assert_eq!(out.stderr, "");
        let color = carried(CarryState::Carried, &files, RenderOptions { json: false, color: true });
        assert!(color.stdout.starts_with("\x1b[32m✓\x1b[0m Carried"), "{:?}", color.stdout);
        // 只有一站有章；工單消耗掉而每個檔都沒變。
        let verify = CarryVerdicts { station: &stamped(&VERIFY), files: files[0][..1].to_vec() };
        let one = carry("demo", CarryState::Carried, &[verify], plain);
        assert_eq!(one.stdout, "✓ Carried the verify stamp of change 'demo' over — 0 files updated\n");
    }

    #[test]
    fn carry_that_needs_a_recheck_names_the_files_of_each_station_on_stderr() {
        let files = verdicts(CarryStatus::Changed, CarryStatus::Changed);
        for (options, stdout_is_empty) in [(RenderOptions::default(), true), (JSON, false)] {
            let out = carried(CarryState::NeedsRecheck, &files, options);
            assert_eq!(out.stdout.is_empty(), stdout_is_empty, "{}", out.stdout);
            assert!(out.stderr.contains("\n  review: app.txt\n  verify: app.txt\n"), "{}", out.stderr);
            assert!(out.stderr.contains("'demo'") && out.stderr.contains("nothing was written"), "{}", out.stderr);
            assert!(!out.stderr.contains("a.rs"), "{}", out.stderr);
        }
        // 只點名要複查的那一站。
        let files = verdicts(CarryStatus::Rechecked, CarryStatus::Changed);
        let out = carried(CarryState::NeedsRecheck, &files, RenderOptions::default());
        assert!(!out.stderr.contains("  review:") && out.stderr.contains("  verify: app.txt"), "{}", out.stderr);
    }

    fn ticket() -> Ticket {
        let finding = |severity: Severity, text: &str| Finding {
            severity,
            path: "src/auth.rs".to_string(),
            text: text.to_string(),
        };
        Ticket {
            rounds: vec![
                Round {
                    index: 1,
                    phase: Some(RoundPhase::Discovery),
                    patch_hash: Some("sha256:abc".to_string()),
                    rules: None,
                    scope: vec!["src/auth.rs".to_string(), "src/billing.rs".to_string()],
                    findings: vec![
                        finding(Severity::Critical, "unwrap on user input"),
                        finding(Severity::Suggestion, "rename helper"),
                    ],
                },
                Round { index: 2, phase: None, patch_hash: None, rules: None, scope: Vec::new(), findings: Vec::new() },
            ],
        }
    }

    #[test]
    fn show_human_is_the_ticket_text_when_there_is_one() {
        let doc = "# Review — ready\n\n## Round 1\n\n**Scope**: src/auth.rs\n";
        assert_eq!(show_human(&REVIEW, "ready", &ticket(), Some(doc)).stdout, doc);
        let text_only = ticket_text(doc, JSON);
        assert_eq!(text_only.stdout, doc);
        assert_eq!(text_only.json, None);
    }

    #[test]
    fn show_human_without_the_text_is_a_structured_summary() {
        assert_eq!(
            show_human(&VERIFY, "ready", &ticket(), None).stdout,
            "Verify — ready\n\nRound 1\n  Phase: discovery\n  Patch: sha256:abc\n  Scope: src/auth.rs, src/billing.rs\n  - [CRITICAL] src/auth.rs — unwrap on user input\n  - [SUGGESTION] src/auth.rs — rename helper\n\nRound 2\n"
        );
    }

    #[test]
    fn ticket_json_carries_every_round_and_the_last_one() {
        let last = json!({ "index": 2, "phase": null, "patchHash": null, "rules": null, "scope": [], "findings": [] });
        let value = ticket_json("ready", &ticket());
        assert_eq!(value["change"], "ready");
        assert_eq!(value["lastRound"], last);
        assert_eq!(value["rounds"][1], last);
        assert_eq!(
            value["rounds"][0],
            json!({
                "index": 1, "phase": "discovery", "patchHash": "sha256:abc", "rules": null,
                "scope": ["src/auth.rs", "src/billing.rs"],
                "findings": [
                    { "severity": "CRITICAL", "path": "src/auth.rs", "text": "unwrap on user input" },
                    { "severity": "SUGGESTION", "path": "src/auth.rs", "text": "rename helper" },
                ],
            })
        );
        let out = show(&REVIEW, "ready", &ticket(), Some("# Review — ready\n"), false, JSON);
        assert!(out.stdout.starts_with("{\n  \"change\": \"ready\",\n  \"lastRound\": {\n"), "{}", out.stdout);
        assert_eq!(out.json, Some(value));
    }

    #[test]
    fn show_json_with_the_detail_adds_the_ticket_text() {
        // spec verb-contract「關卡工單的詳細輸出」：`content` 與人眼輸出的原文逐字相同；
        // 鍵照字母順序，`content` 在 `change` 之後、`lastRound` 之前；其餘三個鍵不變。
        let doc = "# Review — ready\n\n## Round 1\n\n**Scope**: src/auth.rs\n";
        let plain = show(&REVIEW, "ready", &ticket(), Some(doc), false, JSON);
        let detailed = show(&REVIEW, "ready", &ticket(), Some(doc), true, JSON);
        let value = detailed.json.clone().expect("a JSON form");
        assert_eq!(value["content"], doc);
        assert_eq!(value["content"].as_str(), Some(show_human(&REVIEW, "ready", &ticket(), Some(doc)).stdout.as_str()));
        let mut without = value.clone();
        without.as_object_mut().unwrap().remove("content");
        assert_eq!(Some(without), plain.json);
        assert!(detailed.stdout.starts_with("{\n  \"change\": \"ready\",\n  \"content\": "), "{}", detailed.stdout);
        // Without the detail the bytes are the ones before it, with no `content`.
        assert!(!plain.stdout.contains("\"content\""));
        // No text to give (an old server): no `content` key, the rest the same.
        let old = show(&VERIFY, "ready", &ticket(), None, true, JSON);
        assert_eq!(old.json, plain.json);
        // The human form is the text with or without the flag.
        let human = RenderOptions { json: false, color: false };
        assert_eq!(show(&REVIEW, "ready", &ticket(), Some(doc), true, human).stdout, doc);
    }
}
