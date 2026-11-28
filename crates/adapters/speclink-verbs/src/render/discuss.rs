//! Output of the discuss family: every discussion subcommand.

use serde::Serialize;
use serde_json::{json, Value};
use speclink_core::command::{
    DiscussArchiveOutcome, DiscussConcludeOutcome, DiscussPromoteOutcome, DiscussRestoreOutcome,
    DiscussRoundOutcome, DiscussSetCutOutcome, DiscussShowOutcome,
};
use speclink_core::discuss::{DiscussionHit, DiscussionInfo};

use super::{JsonForm, Paint, PathLines, RenderOptions, Rendered, Text};

/// The lines of `discuss new`, by name. `path` is absent for a caller with no
/// local folder (a host that embeds the engine): the record's key in the store
/// is no file the reader can open, so the Path line is left out.
#[derive(Debug, Clone, Copy)]
pub struct NewDiscussionLines<'a> {
    pub slug: &'a str,
    pub topic: &'a str,
    pub path: Option<&'a str>,
}

/// `discuss new`: the success line, the topic, and the path when given.
pub fn new_human(lines: NewDiscussionLines<'_>, paint: &Paint) -> Text {
    let mut t = Text::default();
    outln!(t, "{} Created discussion: {}", paint.green("✓"), lines.slug);
    outln!(t, "  Topic: {}", lines.topic);
    if let Some(path) = lines.path {
        outln!(t, "  Path: {path}");
    }
    t
}

/// `discuss new --json` is the new record's info, its `path` included
/// whatever `paths` says: `paths` decides the Path line of the human form only.
pub fn new(info: &DiscussionInfo, paths: PathLines, options: RenderOptions) -> Rendered {
    let path = (paths == PathLines::Printed).then_some(info.path.as_str());
    new_from(info, NewDiscussionLines { slug: &info.slug, topic: &info.topic, path }, options)
}

/// `discuss new` where the JSON form is the source's own shape: remote mode
/// prints the server's response as it came, with no field the server did not
/// send.
pub fn new_from<T: Serialize + ?Sized>(
    json: &T,
    lines: NewDiscussionLines<'_>,
    options: RenderOptions,
) -> Rendered {
    Rendered::of(options, Some(JsonForm::pretty(json)), |paint| new_human(lines, paint))
}

/// `discuss list --json`.
pub fn list_json(items: &[DiscussionInfo]) -> Value {
    json!({ "discussions": items })
}

/// `discuss list`: one line per record, or a one-line notice when there is
/// none. `archived` picks the wording.
pub fn list_human(items: &[DiscussionInfo], archived: bool) -> Text {
    let mut t = Text::default();
    if items.is_empty() {
        let what = if archived { "archived discussions" } else { "discussions" };
        outln!(t, "No {what} found.");
        return t;
    }
    let heading = if archived { "Archived discussions:" } else { "Discussions:" };
    outln!(t, "{heading}");
    for d in items {
        outln!(t, "  • {} [{}] ({} rounds) — {}", d.slug, d.status, d.rounds, d.topic);
    }
    t
}

pub fn list(items: &[DiscussionInfo], archived: bool, options: RenderOptions) -> Rendered {
    Rendered::of(options, Some(JsonForm::pretty(&list_json(items))), |_| list_human(items, archived))
}

/// `discuss search --json`: `{ "hits": [...] }`, with or without hits.
pub fn search_json(hits: &[DiscussionHit]) -> Value {
    json!({ "hits": hits })
}

/// `discuss search`: one line per hit in the list's idiom, then one indented
/// line per match (`<where> <kind>: <text>`). Zero hits is a one-line notice.
pub fn search_human(terms: &[String], hits: &[DiscussionHit], paint: &Paint) -> Text {
    let mut t = Text::default();
    let query = terms.join(" ");
    if hits.is_empty() {
        outln!(t, "No discussions match \"{query}\".");
        return t;
    }
    outln!(t, "Discussions matching \"{query}\":");
    for hit in hits {
        let d = &hit.info;
        let place = if d.archived { "archived" } else { "live" };
        outln!(t, "  • {} [{}, {place}] ({}) — {}", d.slug, d.status, d.created, d.topic);
        for m in &hit.matches {
            outln!(t, "      {} {}: {}", paint.dim(&m.where_), m.kind, m.text);
        }
    }
    t
}

pub fn search(terms: &[String], hits: &[DiscussionHit], options: RenderOptions) -> Rendered {
    Rendered::of(options, Some(JsonForm::pretty(&search_json(hits))), |paint| {
        search_human(terms, hits, paint)
    })
}

/// `discuss show --json`: the record's info and its text.
pub fn show_json(show: &DiscussShowOutcome) -> Value {
    json!({ "info": show.info, "content": show.content })
}

/// `discuss show`: the record as it is stored.
pub fn show_human(show: &DiscussShowOutcome) -> Text {
    let mut t = Text::default();
    out!(t, "{}", show.content);
    t
}

pub fn show(show: &DiscussShowOutcome, options: RenderOptions) -> Rendered {
    Rendered::of(options, Some(JsonForm::pretty(&show_json(show))), |_| show_human(show))
}

/// `discuss context --json`.
pub fn context_json(slug: &str) -> Value {
    json!({ "slug": slug, "context": "set" })
}

/// `discuss context`: one success line.
pub fn context_human(slug: &str, paint: &Paint) -> Text {
    let mut t = Text::default();
    outln!(t, "{} Set context for discussion '{slug}'", paint.green("✓"));
    t
}

pub fn context(slug: &str, options: RenderOptions) -> Rendered {
    Rendered::of(options, Some(JsonForm::pretty(&context_json(slug))), |paint| context_human(slug, paint))
}

/// What `discuss add-round` reports.
#[derive(Debug, Clone, Copy)]
pub struct RecordedRound<'a> {
    pub slug: &'a str,
    pub round: usize,
    pub mode: &'a str,
}

/// `discuss add-round --json`.
pub fn add_round_json(r: &RecordedRound<'_>) -> Value {
    json!({ "slug": r.slug, "round": r.round, "mode": r.mode })
}

/// `discuss add-round`: one success line.
pub fn add_round_human(r: &RecordedRound<'_>, paint: &Paint) -> Text {
    let mut t = Text::default();
    outln!(t, "{} Recorded round {} ({}) to discussion '{}'", paint.green("✓"), r.round, r.mode, r.slug);
    t
}

pub fn add_round(r: &RecordedRound<'_>, options: RenderOptions) -> Rendered {
    Rendered::of(options, Some(JsonForm::pretty(&add_round_json(r))), |paint| add_round_human(r, paint))
}

/// `discuss add-round`, from the engine's result.
pub fn round_recorded(o: &DiscussRoundOutcome, options: RenderOptions) -> Rendered {
    add_round(&RecordedRound { slug: &o.slug, round: o.round, mode: &o.mode }, options)
}

/// What `discuss conclude` reports.
#[derive(Debug, Clone, Copy)]
pub struct Concluded<'a> {
    pub slug: &'a str,
    /// The changes a re-conclude flagged for re-ingest.
    pub restale_flagged: &'a [String],
    /// The closing step archived the record.
    pub auto_archived: bool,
    /// The record stays live for a later spin-out.
    pub held: bool,
    /// Why the closing step could not archive the record, for a caller that
    /// reports it inside the value. The CLI reports it as its exit error
    /// (see [`closing_error_message`]) and gives `None` here.
    pub closing_error: Option<&'a str>,
}

/// `discuss conclude --json`: `restaleFlagged`, `autoArchived`, `held` and
/// `closingError` appear only when they carry something.
pub fn conclude_json(c: &Concluded<'_>) -> Value {
    let mut payload = json!({ "slug": c.slug, "status": "concluded" });
    if !c.restale_flagged.is_empty() {
        payload["restaleFlagged"] = json!(c.restale_flagged);
    }
    if c.auto_archived {
        payload["autoArchived"] = json!(true);
    }
    if c.held {
        payload["held"] = json!(true);
    }
    if let Some(reason) = c.closing_error {
        payload["closingError"] = json!(reason);
    }
    payload
}

/// `discuss conclude`: the success line, then one line per fact that holds.
pub fn conclude_human(c: &Concluded<'_>, paint: &Paint) -> Text {
    let mut t = Text::default();
    outln!(t, "{} Concluded discussion '{}'", paint.green("✓"), c.slug);
    if !c.restale_flagged.is_empty() {
        outln!(
            t,
            "  Flagged {} change(s) for re-ingest: {}",
            c.restale_flagged.len(),
            c.restale_flagged.join(", ")
        );
    }
    if c.auto_archived {
        outln!(t, "  Auto-archived the record (all promoted changes are archived)");
    }
    if c.held {
        outln!(t, "  Held live (a later spin-out is planned)");
    }
    t
}

pub fn conclude(c: &Concluded<'_>, options: RenderOptions) -> Rendered {
    Rendered::of(options, Some(JsonForm::pretty(&conclude_json(c))), |paint| conclude_human(c, paint))
}

impl<'a> From<&'a DiscussConcludeOutcome> for Concluded<'a> {
    /// The engine's result without its closing error: where that goes is the
    /// caller's decision.
    fn from(o: &'a DiscussConcludeOutcome) -> Self {
        Concluded {
            slug: &o.slug,
            restale_flagged: &o.restale_flagged,
            auto_archived: o.auto_archived,
            held: o.held,
            closing_error: None,
        }
    }
}

/// `discuss conclude`, from the engine's result. A closing step that failed
/// is not part of this output: the caller reports it with
/// [`closing_error_message`].
pub fn concluded(o: &DiscussConcludeOutcome, options: RenderOptions) -> Rendered {
    conclude(&Concluded::from(o), options)
}

/// The error text when the conclusion landed but the closing step could not
/// archive the record. The CLI fails with it after the output.
pub fn closing_error_message(reason: &str) -> String {
    format!("conclude closing step failed to archive the record: {reason}")
}

/// Where an archived record is, as the output shows it.
fn archived_to(file: &str) -> String {
    format!("discussions/archive/{file}")
}

/// `discuss archive --json`.
pub fn archive_json(slug: &str, archived_to: &str) -> Value {
    json!({ "slug": slug, "archived_to": archived_to })
}

/// `discuss archive`: one success line.
pub fn archive_human(slug: &str, archived_to: &str, paint: &Paint) -> Text {
    let mut t = Text::default();
    outln!(t, "{} Archived discussion: {slug} → {archived_to}", paint.green("✓"));
    t
}

pub fn archive(slug: &str, archived_to: &str, options: RenderOptions) -> Rendered {
    Rendered::of(options, Some(JsonForm::pretty(&archive_json(slug, archived_to))), |paint| {
        archive_human(slug, archived_to, paint)
    })
}

/// `discuss archive`, from the engine's result.
pub fn archived(o: &DiscussArchiveOutcome, options: RenderOptions) -> Rendered {
    archive(&o.slug, &archived_to(&o.archived_file), options)
}

/// `discuss restore --json`: the slug, and the name the record had in the
/// archive (no folder).
pub fn restore_json(o: &DiscussRestoreOutcome) -> Value {
    json!({ "slug": o.slug, "restoredFrom": o.restored_from })
}

/// `discuss restore`: the success line, then the archived name.
pub fn restore_human(o: &DiscussRestoreOutcome, paint: &Paint) -> Text {
    let mut t = Text::default();
    outln!(t, "{} Restored discussion: {}", paint.green("✓"), o.slug);
    outln!(t, "  From: {}", o.restored_from);
    t
}

/// `discuss restore`, from the engine's result.
pub fn restored(o: &DiscussRestoreOutcome, options: RenderOptions) -> Rendered {
    Rendered::of(options, Some(JsonForm::pretty(&restore_json(o))), |paint| restore_human(o, paint))
}

/// `discuss set-cut --json`: the cut as the conclusion writes it, the new
/// list, the list it replaced, the names of the new list not spun out yet,
/// and whether the record was written.
pub fn set_cut_json(o: &DiscussSetCutOutcome) -> Value {
    json!({
        "slug": o.slug,
        "cut": o.cut,
        "changes": o.changes,
        "previousChanges": o.previous_changes,
        "unpromoted": o.unpromoted,
        "changed": o.changed,
    })
}

/// `discuss set-cut`: the new list and the one it replaced, or one line when
/// the cut lists these names already.
pub fn set_cut_human(o: &DiscussSetCutOutcome, paint: &Paint) -> Text {
    let mut t = Text::default();
    let changes = o.changes.join(", ");
    if !o.changed {
        outln!(t, "{} {} of discussion {} already lists: {changes}", paint.green("✓"), o.cut, o.slug);
        return t;
    }
    outln!(t, "{} Set {} of discussion {}: {changes}", paint.green("✓"), o.cut, o.slug);
    let was = if o.previous_changes.is_empty() { "(none)".to_string() } else { o.previous_changes.join(", ") };
    outln!(t, "  Was: {was}");
    t
}

/// `discuss set-cut`, from the engine's result.
pub fn cut_set(o: &DiscussSetCutOutcome, options: RenderOptions) -> Rendered {
    Rendered::of(options, Some(JsonForm::pretty(&set_cut_json(o))), |paint| set_cut_human(o, paint))
}

/// `discuss discard --json`.
pub fn discard_json(slug: &str) -> Value {
    json!({ "slug": slug, "status": "discarded" })
}

/// `discuss discard`: one success line.
pub fn discard_human(slug: &str, paint: &Paint) -> Text {
    let mut t = Text::default();
    outln!(t, "{} Discarded discussion: {slug}", paint.green("✓"));
    t
}

pub fn discard(slug: &str, options: RenderOptions) -> Rendered {
    Rendered::of(options, Some(JsonForm::pretty(&discard_json(slug))), |paint| discard_human(slug, paint))
}

/// The new change's directory in both spellings: the human line keeps the
/// platform separators the path was built with, while `--json` is always
/// slashed. The two are the same on Unix and differ on Windows.
#[derive(Debug, Clone, Copy)]
pub struct PromotedPath<'a> {
    pub shown: &'a str,
    pub wire: &'a str,
}

/// What `discuss promote` reports. `path` is absent in remote mode: the new
/// change's directory is a store-side location, so the Path line and the hint
/// after it are both left out.
#[derive(Debug, Clone, Copy)]
pub struct Promoted<'a> {
    pub slug: &'a str,
    pub change: &'a str,
    pub path: Option<PromotedPath<'a>>,
}

/// `discuss promote --json`.
pub fn promote_json(p: &Promoted<'_>) -> Value {
    let mut payload = json!({
        "change": p.change,
        "slug": p.slug,
        "status": "promoted",
    });
    if let Some(path) = &p.path {
        payload["path"] = json!(path.wire);
    }
    payload
}

/// `discuss promote`: the success line, then the path and the next step.
pub fn promote_human(p: &Promoted<'_>, paint: &Paint) -> Text {
    let mut t = Text::default();
    outln!(t, "{} Promoted discussion '{}' → change '{}'", paint.green("✓"), p.slug, p.change);
    if let Some(path) = &p.path {
        outln!(t, "  Path: {}", path.shown);
        outln!(t, "  Proposal prefilled from the conclusion — run /speclink-propose to complete the artifacts");
    }
    t
}

pub fn promote(p: &Promoted<'_>, options: RenderOptions) -> Rendered {
    Rendered::of(options, Some(JsonForm::pretty(&promote_json(p))), |paint| promote_human(p, paint))
}

/// `discuss promote`, from the engine's result. The JSON form always carries
/// `path`. `paths` decides the human form: with a local folder the new
/// change's directory is shown; without one the Path line and the hint are
/// left out, as remote mode does.
pub fn promoted(o: &DiscussPromoteOutcome, paths: PathLines, options: RenderOptions) -> Rendered {
    let shown = o.path.to_string_lossy();
    let wire = speclink_core::util::to_slash(&o.path);
    let with_path =
        Promoted { slug: &o.slug, change: &o.change, path: Some(PromotedPath { shown: &shown, wire: &wire }) };
    let human = match paths {
        PathLines::Printed => with_path,
        PathLines::Omitted => Promoted { path: None, ..with_path },
    };
    Rendered::of(options, Some(JsonForm::pretty(&promote_json(&with_path))), |paint| promote_human(&human, paint))
}

/// `discuss link` or `discuss seal`: the two differ only in their verb and
/// the closing note.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiscussBind {
    Link,
    Seal,
}

impl DiscussBind {
    /// The JSON status, the success line's verb, and its closing note.
    fn parts(self) -> (&'static str, &'static str, &'static str) {
        match self {
            DiscussBind::Link => ("linked", "Linked", ""),
            DiscussBind::Seal => ("sealed", "Sealed", " (marked promoted)"),
        }
    }
}

/// `discuss link --json` and `discuss seal --json`.
pub fn bind_json(bind: DiscussBind, slug: &str, change: &str) -> Value {
    let (status, _, _) = bind.parts();
    json!({
        "change": change,
        "slug": slug,
        "status": status,
    })
}

/// `discuss link` and `discuss seal`: one success line.
pub fn bind_human(bind: DiscussBind, slug: &str, change: &str, paint: &Paint) -> Text {
    let mut t = Text::default();
    let (_, verb, suffix) = bind.parts();
    outln!(t, "{} {verb} discussion '{slug}' → change '{change}'{suffix}", paint.green("✓"));
    t
}

pub fn bind(bind: DiscussBind, slug: &str, change: &str, options: RenderOptions) -> Rendered {
    Rendered::of(options, Some(JsonForm::pretty(&bind_json(bind, slug, change))), |paint| {
        bind_human(bind, slug, change, paint)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use speclink_core::discuss::DiscussionMatch;

    const PLAIN: Paint = Paint::new(false);
    const COLOR: Paint = Paint::new(true);
    const JSON: RenderOptions = RenderOptions { json: true, color: false };

    fn info(slug: &str, topic: &str, status: &str, rounds: usize, archived: bool) -> DiscussionInfo {
        DiscussionInfo {
            slug: slug.to_string(),
            topic: topic.to_string(),
            status: status.to_string(),
            rounds,
            created: "2026-11-11".to_string(),
            created_by: Some("Base Line <base@example.com>".to_string()),
            created_by_id: None,
            modified_at: None,
            kind: None,
            path: format!("/p/speclink/discussions/{slug}.md"),
            archived,
            fields: Default::default(),
            concluded: false,
            head: Default::default(),
        }
    }

    // --- new ---

    #[test]
    fn new_human_prints_the_slug_the_topic_and_the_path() {
        let lines = NewDiscussionLines {
            slug: "fresh-topic",
            topic: "Fresh topic",
            path: Some("/p/speclink/discussions/fresh-topic.md"),
        };
        assert_eq!(
            new_human(lines, &COLOR).stdout,
            "\x1b[32m✓\x1b[0m Created discussion: fresh-topic\n  Topic: Fresh topic\n  Path: /p/speclink/discussions/fresh-topic.md\n"
        );
    }

    #[test]
    fn new_json_is_the_info_and_its_text_keeps_the_field_order() {
        let fresh = info("fresh-topic", "Fresh topic", "open", 0, false);
        assert_eq!(
            new(&fresh, PathLines::Printed, RenderOptions::default()).json.unwrap(),
            json!({
                "slug": "fresh-topic", "topic": "Fresh topic", "status": "open", "rounds": 0,
                "created": "2026-11-11", "createdBy": "Base Line <base@example.com>",
                "path": "/p/speclink/discussions/fresh-topic.md", "archived": false,
            })
        );
        assert_eq!(
            new(&fresh, PathLines::Printed, JSON).stdout,
            "{\n  \"slug\": \"fresh-topic\",\n  \"topic\": \"Fresh topic\",\n  \"status\": \"open\",\n  \"rounds\": 0,\n  \"created\": \"2026-11-11\",\n  \"createdBy\": \"Base Line <base@example.com>\",\n  \"path\": \"/p/speclink/discussions/fresh-topic.md\",\n  \"archived\": false\n}\n"
        );
        assert_eq!(
            new(&fresh, PathLines::Printed, RenderOptions::default()).stdout,
            "✓ Created discussion: fresh-topic\n  Topic: Fresh topic\n  Path: /p/speclink/discussions/fresh-topic.md\n"
        );
    }

    #[test]
    fn new_from_prints_the_source_it_was_given() {
        let lines = NewDiscussionLines { slug: "fresh", topic: "Fresh topic", path: Some("discussions/fresh.md") };
        let wire = json!({ "slug": "fresh", "topic": "Fresh topic", "path": "discussions/fresh.md" });
        let out = new_from(&wire, lines, JSON);
        assert_eq!(out.stdout, "{\n  \"path\": \"discussions/fresh.md\",\n  \"slug\": \"fresh\",\n  \"topic\": \"Fresh topic\"\n}\n");
        assert_eq!(out.json, Some(wire.clone()));
        assert_eq!(
            new_from(&wire, lines, RenderOptions::default()).stdout,
            "✓ Created discussion: fresh\n  Topic: Fresh topic\n  Path: discussions/fresh.md\n"
        );
    }

    // --- list ---

    #[test]
    fn list_human_prints_one_line_per_record_under_the_right_heading() {
        let items = vec![
            info("topic-done", "Topic done", "concluded", 1, false),
            info("topic-live", "Topic live", "open", 2, false),
        ];
        assert_eq!(
            list_human(&items, false).stdout,
            "Discussions:\n  • topic-done [concluded] (1 rounds) — Topic done\n  • topic-live [open] (2 rounds) — Topic live\n"
        );
        assert_eq!(
            list_human(&items[..1], true).stdout,
            "Archived discussions:\n  • topic-done [concluded] (1 rounds) — Topic done\n"
        );
        assert_eq!(list_human(&[], false).stdout, "No discussions found.\n");
        assert_eq!(list_human(&[], true).stdout, "No archived discussions found.\n");
    }

    #[test]
    fn every_json_form_carries_the_fields_of_a_record_that_has_some_and_the_human_forms_do_not() {
        // 規格「討論資訊帶出欄位」：board-search 有欄位 owner。
        let plain = info("board-search", "Board search", "open", 1, false);
        let with = DiscussionInfo { fields: [("owner".to_string(), "alice".to_string())].into(), ..plain.clone() };
        assert_eq!(list_json(&[with.clone(), plain.clone()])["discussions"][0]["fields"], json!({ "owner": "alice" }));
        assert!(list_json(&[with.clone(), plain.clone()])["discussions"][1].get("fields").is_none());
        let shown = |info: &DiscussionInfo| DiscussShowOutcome { info: Some(info.clone()), content: "# T\n".to_string() };
        assert_eq!(show_json(&shown(&with))["info"]["fields"], json!({ "owner": "alice" }));
        assert!(show_json(&shown(&plain))["info"].get("fields").is_none());
        let hit = |info: &DiscussionInfo| DiscussionHit { info: info.clone(), matches: Vec::new() };
        // 搜尋的命中項目把討論資訊攤平在同一層。
        assert_eq!(search_json(&[hit(&with)])["hits"][0]["fields"], json!({ "owner": "alice" }));
        assert!(search_json(&[hit(&plain)])["hits"][0].get("fields").is_none());
        // 人眼輸出不變。
        assert_eq!(list_human(&[with.clone()], false).stdout, list_human(&[plain.clone()], false).stdout);
        assert_eq!(show_human(&shown(&with)).stdout, show_human(&shown(&plain)).stdout);
    }

    #[test]
    fn every_json_form_carries_the_modified_time_and_the_creator_identifier_and_the_human_forms_do_not() {
        // 規格「討論的清單與單項輸出最後修改時間」「討論記錄記下建立者的識別」：清單、show 的
        // info 與搜尋的命中項都帶出；沒有值時沒有鍵。
        let plain = info("auth-flow", "登入流程", "open", 1, false);
        let with = DiscussionInfo {
            modified_at: Some("2026-11-25T14:50:00Z".to_string()),
            created_by_id: Some("u_1".to_string()),
            ..plain.clone()
        };
        let shown = |info: &DiscussionInfo| DiscussShowOutcome { info: Some(info.clone()), content: "# T\n".to_string() };
        let hit = |info: &DiscussionInfo| DiscussionHit { info: info.clone(), matches: Vec::new() };
        for value in [
            list_json(std::slice::from_ref(&with))["discussions"][0].clone(),
            show_json(&shown(&with))["info"].clone(),
            search_json(&[hit(&with)])["hits"][0].clone(),
        ] {
            assert_eq!(value["modifiedAt"], "2026-11-25T14:50:00Z", "{value}");
            assert_eq!(value["createdById"], "u_1", "{value}");
        }
        for value in [
            list_json(std::slice::from_ref(&plain))["discussions"][0].clone(),
            show_json(&shown(&plain))["info"].clone(),
            search_json(&[hit(&plain)])["hits"][0].clone(),
        ] {
            assert!(value.get("modifiedAt").is_none() && value.get("createdById").is_none(), "{value}");
        }
        assert_eq!(list_human(&[with.clone()], false).stdout, list_human(&[plain.clone()], false).stdout);
        assert_eq!(show_human(&shown(&with)).stdout, show_human(&shown(&plain)).stdout);
        assert_eq!(search_human(&["登入".to_string()], &[hit(&with)], &PLAIN), search_human(&["登入".to_string()], &[hit(&plain)], &PLAIN));
    }

    #[test]
    fn list_json_wraps_the_records() {
        let items = vec![info("topic-live", "Topic live", "open", 2, false)];
        assert_eq!(
            list_json(&items),
            json!({ "discussions": [{
                "archived": false, "created": "2026-11-11", "createdBy": "Base Line <base@example.com>",
                "path": "/p/speclink/discussions/topic-live.md", "rounds": 2, "slug": "topic-live",
                "status": "open", "topic": "Topic live",
            }] })
        );
        assert_eq!(list(&[], false, JSON).stdout, "{\n  \"discussions\": []\n}\n");
    }

    // --- search ---

    fn hit() -> DiscussionHit {
        let found = |kind: &str, where_: &str, text: &str| DiscussionMatch {
            kind: kind.to_string(),
            where_: where_.to_string(),
            text: text.to_string(),
        };
        DiscussionHit {
            info: info("topic-old", "Topic old", "concluded", 1, true),
            matches: vec![
                found("topic", "frontmatter", "Topic old"),
                found("ruled-out", "round-1", "**Ruled out**: way B"),
            ],
        }
    }

    #[test]
    fn search_human_prints_each_hit_with_its_matches() {
        let terms = vec!["topic".to_string(), "way".to_string()];
        assert_eq!(
            search_human(&terms, &[hit()], &COLOR).stdout,
            "Discussions matching \"topic way\":\n  • topic-old [concluded, archived] (2026-11-11) — Topic old\n      \x1b[2mfrontmatter\x1b[0m topic: Topic old\n      \x1b[2mround-1\x1b[0m ruled-out: **Ruled out**: way B\n"
        );
        let mut live = hit();
        live.info.archived = false;
        live.matches.clear();
        assert_eq!(
            search_human(&terms, &[live], &PLAIN).stdout,
            "Discussions matching \"topic way\":\n  • topic-old [concluded, live] (2026-11-11) — Topic old\n"
        );
        assert_eq!(
            search_human(&["zzzznomatch".to_string()], &[], &PLAIN).stdout,
            "No discussions match \"zzzznomatch\".\n"
        );
    }

    #[test]
    fn search_json_wraps_the_hits() {
        let value = search_json(&[hit()]);
        assert_eq!(value["hits"][0]["slug"], "topic-old");
        assert_eq!(
            value["hits"][0]["matches"][1],
            json!({ "kind": "ruled-out", "where": "round-1", "text": "**Ruled out**: way B" })
        );
        assert_eq!(search(&[], &[], JSON).stdout, "{\n  \"hits\": []\n}\n");
    }

    // --- show ---

    #[test]
    fn show_human_is_the_record_as_stored_and_show_json_adds_the_info() {
        let shown = DiscussShowOutcome {
            info: Some(info("topic-live", "Topic live", "open", 2, false)),
            content: "---\ntopic: Topic live\n---\n".to_string(),
        };
        assert_eq!(show_human(&shown).stdout, "---\ntopic: Topic live\n---\n");
        let value = show_json(&shown);
        assert_eq!(value["content"], "---\ntopic: Topic live\n---\n");
        assert_eq!(value["info"]["slug"], "topic-live");
        let bare = DiscussShowOutcome { info: None, content: "text".to_string() };
        assert_eq!(show(&bare, JSON).stdout, "{\n  \"content\": \"text\",\n  \"info\": null\n}\n");
    }

    // --- context, add-round, conclude ---

    #[test]
    fn context_and_add_round_are_one_line_each() {
        assert_eq!(
            context_human("topic-live", &COLOR).stdout,
            "\x1b[32m✓\x1b[0m Set context for discussion 'topic-live'\n"
        );
        assert_eq!(context_json("topic-live"), json!({ "slug": "topic-live", "context": "set" }));
        assert_eq!(
            context("topic-live", JSON).stdout,
            "{\n  \"context\": \"set\",\n  \"slug\": \"topic-live\"\n}\n"
        );
        let round = RecordedRound { slug: "topic-live", round: 3, mode: "grill" };
        assert_eq!(
            add_round_human(&round, &COLOR).stdout,
            "\x1b[32m✓\x1b[0m Recorded round 3 (grill) to discussion 'topic-live'\n"
        );
        assert_eq!(add_round_json(&round), json!({ "slug": "topic-live", "round": 3, "mode": "grill" }));
        assert_eq!(
            add_round(&round, JSON).stdout,
            "{\n  \"mode\": \"grill\",\n  \"round\": 3,\n  \"slug\": \"topic-live\"\n}\n"
        );
    }

    #[test]
    fn conclude_adds_a_line_and_a_field_for_each_fact_that_holds() {
        let plain = Concluded {
            slug: "topic-live",
            restale_flagged: &[],
            auto_archived: false,
            held: false,
            closing_error: None,
        };
        assert_eq!(conclude_human(&plain, &COLOR).stdout, "\x1b[32m✓\x1b[0m Concluded discussion 'topic-live'\n");
        assert_eq!(conclude_json(&plain), json!({ "slug": "topic-live", "status": "concluded" }));

        let flagged = vec!["beta".to_string(), "later-part".to_string()];
        let full = Concluded {
            slug: "topic-held",
            restale_flagged: &flagged,
            auto_archived: true,
            held: true,
            closing_error: None,
        };
        assert_eq!(
            conclude_human(&full, &PLAIN).stdout,
            "✓ Concluded discussion 'topic-held'\n  Flagged 2 change(s) for re-ingest: beta, later-part\n  Auto-archived the record (all promoted changes are archived)\n  Held live (a later spin-out is planned)\n"
        );
        assert_eq!(
            conclude_json(&full),
            json!({
                "slug": "topic-held", "status": "concluded",
                "restaleFlagged": ["beta", "later-part"], "autoArchived": true, "held": true,
            })
        );
        let held = Concluded { closing_error: None, held: true, ..plain };
        let held = Concluded { slug: "topic-held", ..held };
        assert_eq!(
            conclude(&held, JSON).stdout,
            "{\n  \"held\": true,\n  \"slug\": \"topic-held\",\n  \"status\": \"concluded\"\n}\n"
        );
        assert_eq!(
            closing_error_message("the file is locked"),
            "conclude closing step failed to archive the record: the file is locked"
        );
    }

    #[test]
    fn conclude_json_carries_the_closing_error_only_when_the_caller_gives_one() {
        let failed = Concluded {
            slug: "topic-held",
            restale_flagged: &[],
            auto_archived: false,
            held: false,
            closing_error: Some("the file is locked"),
        };
        assert_eq!(
            conclude_json(&failed),
            json!({ "slug": "topic-held", "status": "concluded", "closingError": "the file is locked" })
        );
        // The human text is the same either way: the caller reports the failure.
        assert_eq!(conclude_human(&failed, &PLAIN).stdout, "✓ Concluded discussion 'topic-held'\n");
        let fine = Concluded { closing_error: None, ..failed };
        assert_eq!(conclude_json(&fine), json!({ "slug": "topic-held", "status": "concluded" }));
    }

    // --- archive, discard, promote, link, seal ---

    #[test]
    fn archive_and_discard_are_one_line_each() {
        let to = archived_to("2026-11-11-topic-done.md");
        assert_eq!(to, "discussions/archive/2026-11-11-topic-done.md");
        assert_eq!(
            archive_human("topic-done", &to, &COLOR).stdout,
            "\x1b[32m✓\x1b[0m Archived discussion: topic-done → discussions/archive/2026-11-11-topic-done.md\n"
        );
        assert_eq!(
            archive("topic-done", &to, JSON).stdout,
            "{\n  \"archived_to\": \"discussions/archive/2026-11-11-topic-done.md\",\n  \"slug\": \"topic-done\"\n}\n"
        );
        assert_eq!(archive_json("topic-done", &to), json!({ "slug": "topic-done", "archived_to": to }));
        assert_eq!(
            discard_human("topic-live", &COLOR).stdout,
            "\x1b[32m✓\x1b[0m Discarded discussion: topic-live\n"
        );
        assert_eq!(discard_json("topic-live"), json!({ "slug": "topic-live", "status": "discarded" }));
        assert_eq!(
            discard("topic-live", JSON).stdout,
            "{\n  \"slug\": \"topic-live\",\n  \"status\": \"discarded\"\n}\n"
        );
    }

    #[test]
    fn restore_is_two_lines_and_names_the_archived_record() {
        // spec discussion-docs「討論以 restore 動詞搬回進行中」的輸出。
        let o = speclink_core::command::DiscussRestoreOutcome {
            slug: "demo-topic".to_string(),
            restored_from: "2026-11-10-demo-topic.md".to_string(),
        };
        let plain = restored(&o, RenderOptions::default());
        assert_eq!(plain.stdout, "✓ Restored discussion: demo-topic\n  From: 2026-11-10-demo-topic.md\n");
        assert_eq!(plain.stderr, "");
        assert_eq!(
            restored(&o, RenderOptions { json: false, color: true }).stdout,
            "\x1b[32m✓\x1b[0m Restored discussion: demo-topic\n  From: 2026-11-10-demo-topic.md\n"
        );
        let want = json!({ "slug": "demo-topic", "restoredFrom": "2026-11-10-demo-topic.md" });
        assert_eq!(plain.json.as_ref(), Some(&want), "the value is there without --json too");
        let as_json = restored(&o, JSON);
        assert_eq!(as_json.json.as_ref(), Some(&want));
        assert_eq!(
            as_json.stdout,
            "{\n  \"restoredFrom\": \"2026-11-10-demo-topic.md\",\n  \"slug\": \"demo-topic\"\n}\n"
        );
    }

    #[test]
    fn set_cut_is_two_lines_when_written_and_one_when_not() {
        // spec discussion-docs「以 set-cut 動詞改寫結論一刀的變更名稱」的輸出。
        let names = |list: &[&str]| list.iter().map(|n| n.to_string()).collect::<Vec<_>>();
        let outcome = |previous: &[&str], changed: bool| speclink_core::command::DiscussSetCutOutcome {
            slug: "talk-a".to_string(),
            cut: "cut 3".to_string(),
            changes: names(&["b", "c", "d"]),
            previous_changes: names(previous),
            unpromoted: names(&["c", "d"]),
            changed,
        };
        let o = outcome(&["name-a"], true);
        let plain = cut_set(&o, RenderOptions::default());
        assert_eq!(plain.stdout, "✓ Set cut 3 of discussion talk-a: b, c, d\n  Was: name-a\n");
        assert_eq!(plain.stderr, "");
        assert!(!plain.stdout.contains('\x1b'), "--no-color has no ANSI sequence");
        assert_eq!(
            cut_set(&o, RenderOptions { json: false, color: true }).stdout,
            "\x1b[32m✓\x1b[0m Set cut 3 of discussion talk-a: b, c, d\n  Was: name-a\n"
        );
        assert_eq!(
            cut_set(&outcome(&[], true), RenderOptions::default()).stdout,
            "✓ Set cut 3 of discussion talk-a: b, c, d\n  Was: (none)\n"
        );
        assert_eq!(
            cut_set(&outcome(&["b", "c", "d"], false), RenderOptions::default()).stdout,
            "✓ cut 3 of discussion talk-a already lists: b, c, d\n"
        );
        let want = json!({
            "slug": "talk-a", "cut": "cut 3", "changes": ["b", "c", "d"],
            "previousChanges": ["name-a"], "unpromoted": ["c", "d"], "changed": true,
        });
        let as_json = cut_set(&o, JSON);
        assert_eq!(as_json.json.as_ref(), Some(&want));
        assert_eq!(plain.json.as_ref(), Some(&want), "the value is there without --json too");
        let object = serde_json::from_str::<Value>(&as_json.stdout).unwrap();
        let object = object.as_object().unwrap();
        assert_eq!(object.len(), 6, "{object:?}");
        assert!(object["slug"].is_string() && object["cut"].is_string() && object["changed"].is_boolean());
        for key in ["changes", "previousChanges", "unpromoted"] {
            assert!(object[key].as_array().unwrap().iter().all(Value::is_string), "{key}");
        }
    }

    #[test]
    fn promote_prints_the_path_and_the_hint_together_or_not_at_all() {
        let local = Promoted {
            slug: "topic-done",
            change: "topic-done",
            path: Some(PromotedPath { shown: "C:\\p\\changes\\topic-done", wire: "C:/p/changes/topic-done" }),
        };
        assert_eq!(
            promote_human(&local, &COLOR).stdout,
            "\x1b[32m✓\x1b[0m Promoted discussion 'topic-done' → change 'topic-done'\n  Path: C:\\p\\changes\\topic-done\n  Proposal prefilled from the conclusion — run /speclink-propose to complete the artifacts\n"
        );
        assert_eq!(
            promote_json(&local),
            json!({ "change": "topic-done", "slug": "topic-done", "status": "promoted", "path": "C:/p/changes/topic-done" })
        );
        let remote = Promoted { slug: "topic-held", change: "later-part", path: None };
        assert_eq!(
            promote_human(&remote, &PLAIN).stdout,
            "✓ Promoted discussion 'topic-held' → change 'later-part'\n"
        );
        assert_eq!(
            promote(&remote, JSON).stdout,
            "{\n  \"change\": \"later-part\",\n  \"slug\": \"topic-held\",\n  \"status\": \"promoted\"\n}\n"
        );
    }

    #[test]
    fn link_and_seal_differ_in_their_verb_and_closing_note() {
        assert_eq!(
            bind_human(DiscussBind::Link, "topic-done", "beta", &COLOR).stdout,
            "\x1b[32m✓\x1b[0m Linked discussion 'topic-done' → change 'beta'\n"
        );
        assert_eq!(
            bind_human(DiscussBind::Seal, "topic-held", "beta", &PLAIN).stdout,
            "✓ Sealed discussion 'topic-held' → change 'beta' (marked promoted)\n"
        );
        assert_eq!(
            bind_json(DiscussBind::Link, "topic-done", "beta"),
            json!({ "change": "beta", "slug": "topic-done", "status": "linked" })
        );
        assert_eq!(
            bind(DiscussBind::Seal, "topic-held", "beta", JSON).stdout,
            "{\n  \"change\": \"beta\",\n  \"slug\": \"topic-held\",\n  \"status\": \"sealed\"\n}\n"
        );
    }
}
