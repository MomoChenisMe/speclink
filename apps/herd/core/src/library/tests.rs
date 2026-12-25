use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

use serde_json::json;

use super::*;
use crate::board::tests::{change, discussion, project, with_web, write};
use crate::detail::Document;
use crate::tests::Setup;

const RATE_LIMIT: &str = "# api-rate-limit Specification

## Purpose

每個帳號每分鐘的請求上限。

## Requirements

### Requirement: 超過上限

系統 SHALL 回傳 429。

#### Scenario: 第 61 次

- **WHEN** 同一分鐘送出第 61 次
- **THEN** 回傳 429

<!-- @trace
source: add-rate-limit
updated: 2026-06-30T10:00:00+08:00
-->
";
const EXPORT_PAGE: &str = "---
title: 匯出
section: 日常操作
order: 1
keywords: [csv]
sources: [api-rate-limit]
generated: 2026-06-01
---

# 匯出

按「匯出」。
";
const SPEC: &str = "speclink/specs/api-rate-limit/spec.md";
const PAGE: &str = "speclink/manual/export.md";
const ARCHIVED: &str = "2026-06-30-add-rate-limit";
const TICKET: &str = "# Review — add-rate-limit\n\n## Round 1\n\n**Scope**: src/limit.rs\n\n- [WARNING] src/limit.rs — 沒有測試\n";

fn in_archive(artifact: &str) -> String {
    format!("speclink/changes/archive/{ARCHIVED}/{artifact}")
}

/// 有兩份規格、一頁手冊與一個已封存變更的 `acme-web`。
fn with_library() -> (Setup, PathBuf) {
    with_web(|_, web| {
        write(web, SPEC, RATE_LIMIT);
        write(web, "speclink/specs/export-csv/spec.md", "# export-csv Specification\n\n## Purpose\n\n匯出。\n");
        write(web, PAGE, EXPORT_PAGE);
        change(web, &format!("archive/{ARCHIVED}"), "", &[true]);
        write(web, &in_archive("specs/api-rate-limit/spec.md"), "## ADDED Requirements\n");
        write(web, &in_archive("review.md"), TICKET);
    })
}

#[test]
fn every_page_reads_like_the_desktop_one() {
    let (setup, web) = with_library();
    let herd = &setup.herd;
    let specs = herd.list_specs(&web).unwrap();
    assert_eq!(specs, query::list_specs_at(&web));
    let rate_limit = specs["specs"].as_array().unwrap().iter().find(|spec| spec["id"] == "api-rate-limit").unwrap();
    assert_eq!(rate_limit["requirementCount"], 1);
    assert_eq!(rate_limit["purposeExcerpt"], "每個帳號每分鐘的請求上限。");
    assert_eq!(herd.spec_document(&web, "api-rate-limit"), Ok(Some(RATE_LIMIT.to_string())));

    let index = herd.list_manual_pages(&web).unwrap();
    assert_eq!(index, manual::list_manual_pages_at(&web));
    assert_eq!((&index["present"], &index["pages"][0]["slug"]), (&json!(true), &json!("export")));
    assert_eq!(index["pages"][0]["stale"], true);
    let page = herd.manual_page(&web, "export").unwrap();
    assert_eq!(page, manual::manual_page_at(&web, "export"));
    assert!(page.unwrap().trim_start().starts_with("# 匯出"));

    for artifact in ["proposal.md", "tasks.md", "specs/api-rate-limit/spec.md"] {
        let text = herd.archived_document(&web, ARCHIVED, artifact).unwrap();
        assert_eq!(text, query::archived_document_at(&web, ARCHIVED, artifact), "{artifact}");
        assert!(text.is_some(), "{artifact}");
    }
    assert_eq!(herd.archived_capabilities(&web, ARCHIVED), Ok(vec!["api-rate-limit".to_string()]));
    for station in ["review", "verify", "proposal"] {
        let ticket = herd.archived_ticket(&web, ARCHIVED, station).unwrap();
        assert_eq!(ticket, query::archived_station_ticket_at(&web, ARCHIVED, station), "{station}");
        assert_eq!(ticket.is_some(), station == "review", "{station}");
    }
}

#[test]
fn what_was_never_written_is_empty_and_not_an_error() {
    let (setup, web) = with_web(|_, web| change(web, &format!("archive/{ARCHIVED}"), "", &[true]));
    let herd = &setup.herd;
    assert_eq!(herd.list_specs(&web), Ok(json!({ "specs": [] })));
    let index = herd.list_manual_pages(&web).unwrap();
    assert_eq!((&index["present"], &index["reason"], &index["pages"]), (&json!(false), &json!(null), &json!([])));
    assert_eq!(herd.spec_document(&web, "api-rate-limit"), Ok(None));
    assert_eq!(herd.manual_page(&web, "export"), Ok(None));
    assert_eq!(herd.archived_document(&web, ARCHIVED, "design.md"), Ok(None));
    assert_eq!(herd.archived_capabilities(&web, ARCHIVED), Ok(Vec::new()));
    assert_eq!(herd.archived_ticket(&web, ARCHIVED, "review"), Ok(None));
}

#[test]
fn what_is_there_but_unreadable_is_not_reported_as_missing() {
    let (setup, web) = with_library();
    let herd = &setup.herd;
    let locked = |path: &str, read: &dyn Fn() -> Option<String>| {
        let path = web.join(path);
        let mode = fs::metadata(&path).unwrap().permissions();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o000)).unwrap();
        let error = read();
        fs::set_permissions(&path, mode).unwrap();
        assert!(error.is_some_and(|error| error.contains("denied")), "{}", path.display());
    };
    locked("speclink/specs", &|| herd.list_specs(&web).err());
    locked("speclink/manual", &|| herd.list_manual_pages(&web).err());
    locked(PAGE, &|| herd.manual_page(&web, "export").err());
    locked(&in_archive("proposal.md"), &|| herd.archived_document(&web, ARCHIVED, "proposal.md").err());
    locked(&in_archive("specs"), &|| herd.archived_capabilities(&web, ARCHIVED).err());
    locked(&in_archive("review.md"), &|| herd.archived_ticket(&web, ARCHIVED, "review").err());
    locked(SPEC, &|| {
        // 其他規格照常可看，清單上也還有這一份。
        assert_eq!(herd.list_specs(&web).unwrap()["specs"].as_array().unwrap().len(), 2);
        assert!(herd.spec_document(&web, "export-csv").unwrap().is_some());
        herd.spec_document(&web, "api-rate-limit").err()
    });
}

/// 每一個讀取的結果，只留下錯誤。
fn all(herd: &Herd, project: &Path, name: &str) -> Vec<(&'static str, Option<String>)> {
    vec![
        ("spec", herd.spec_document(project, name).err()),
        ("page", herd.manual_page(project, name).err()),
        ("archived", herd.archived_document(project, name, "proposal.md").err()),
        ("capabilities", herd.archived_capabilities(project, name).err()),
        ("ticket", herd.archived_ticket(project, name, "review").err()),
        ("spec location", herd.document_location(project, &Document::Spec { name: name.to_string() }).err()),
        ("page location", herd.document_location(project, &Document::Manual { name: name.to_string() }).err()),
        ("archived location", herd.document_location(project, &archived(name, "proposal.md")).err()),
    ]
}

fn archived(name: &str, artifact: &str) -> Document {
    Document::Archived { name: name.to_string(), artifact: artifact.to_string() }
}

#[test]
fn nothing_outside_the_list_or_the_spec_folder_is_read() {
    let (setup, web) = with_web(|_, web| {
        write(web, SPEC, RATE_LIMIT);
        write(&project(web.parent().unwrap(), "not-listed"), SPEC, RATE_LIMIT);
    });
    let herd = &setup.herd;
    let elsewhere = setup.root.join("not-listed");
    let not_listed = Some("error.notFolder".to_string());
    assert_eq!(herd.list_specs(&elsewhere).err(), not_listed);
    assert_eq!(herd.list_manual_pages(&elsewhere).err(), not_listed);
    for (what, error) in all(herd, &elsewhere, "api-rate-limit") {
        assert_eq!(error, not_listed, "{what}");
    }
    for name in ["../specs/api-rate-limit", "a/b", "a\\b", "..", "C:api-rate-limit", "/etc", ""] {
        for (what, error) in all(herd, &web, name) {
            assert_eq!(error.as_deref(), Some("error.badName"), "{what} {name}");
        }
    }
    // 檔案的部分可以有資料夾，但是離不開那個已封存的變更。
    change(&web, &format!("archive/{ARCHIVED}"), "", &[true]);
    for artifact in ["../../../specs/api-rate-limit/spec.md", "/etc/hosts", ""] {
        assert_eq!(herd.archived_document(&web, ARCHIVED, artifact), Ok(None), "{artifact}");
        assert_eq!(herd.document_location(&web, &archived(ARCHIVED, artifact)), Ok(None), "{artifact}");
    }
}

#[test]
fn the_three_new_kinds_of_documents_are_opened_where_they_are() {
    let (setup, web) = with_library();
    let kinds = [
        (Document::Spec { name: "api-rate-limit".to_string() }, SPEC.to_string()),
        (Document::Manual { name: "export".to_string() }, PAGE.to_string()),
        (archived(ARCHIVED, "proposal.md"), in_archive("proposal.md")),
    ];
    for (document, relative) in kinds {
        let found = setup.herd.document_location(&web, &document).unwrap().unwrap();
        assert_eq!((Path::new(&found.path), &found.relative), (web.join(&relative).as_path(), &relative));
        assert_eq!(setup.herd.document_to_open(&web, &document), Ok(web.join(&relative)));
        assert_eq!(setup.herd.document_to_reveal(&web, &document), Ok(web.join(&relative)));
        fs::remove_file(web.join(&relative)).unwrap();
        assert_eq!(setup.herd.document_location(&web, &document), Ok(None), "{relative}");
    }
}

#[test]
fn an_archived_discussion_can_still_be_read() {
    let (setup, web) = with_web(|_, web| {
        discussion(web, "export-format");
        fs::create_dir_all(web.join("speclink/discussions/archive")).unwrap();
        let from = web.join("speclink/discussions/export-format.md");
        fs::rename(from, web.join("speclink/discussions/archive/2026-07-01-export-format.md")).unwrap();
    });
    let record = setup.herd.discussion_document(&web, "export-format").unwrap().unwrap();
    assert!(record.content.contains("topic: 匯出"));
    let document = Document::Discussion { name: "export-format".to_string() };
    let found = setup.herd.document_location(&web, &document).unwrap().unwrap();
    assert_eq!(found.relative, "speclink/discussions/archive/2026-07-01-export-format.md");
    // 已經封存的不能再拿來開工。
    assert_eq!(setup.herd.cut_waits(&web, "export-format", "cut 1"), Err("error.discussionGone".to_string()));
}
