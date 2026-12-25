use std::fs::{self, File};
use std::os::unix::fs::PermissionsExt;

use serde_json::{json, Value};

use super::*;
use crate::board::tests::{change, discussion, in_worktree, project, with_web, worktree, write};
use crate::link::fake_core::FakeCore;
use crate::tests::{listed, open, Setup};

const SPEC: &str = "speclink/specs/export-csv/spec.md";

fn spec(purpose: &str, headings: &[&str]) -> String {
    let requirements: String = headings.iter().map(|heading| format!("### Requirement: {heading}\n\n系統 SHALL 照做。\n\n")).collect();
    format!("# export-csv Specification\n\n## Purpose\n\n{purpose}\n\n## Requirements\n\n{requirements}")
}

/// 依送出的順序，每個專案的名單。
fn read(setup: &Setup) -> Vec<Value> {
    let mut sent = Vec::new();
    setup.herd.search_entries(|listing| sent.push(serde_json::to_value(listing).unwrap()));
    sent
}

/// `acme-web` 的名單裡，這一種的每一項。
fn of_kind(setup: &Setup, kind: &str) -> Vec<Value> {
    let entries = read(setup)[0]["entries"].take();
    entries.as_array().unwrap().iter().filter(|entry| entry["kind"] == kind).cloned().collect()
}

#[test]
fn every_kind_has_its_name_and_the_line_that_describes_it() {
    let (setup, web) = with_web(|_, web| {
        change(web, "bulk-export", "", &[false]);
        change(web, "archive/2026-06-29-add-export", "", &[true]);
        change(web, "archive/2026-06-30-add-rate-limit", "", &[true]);
        discussion(web, "export-format");
        write(web, SPEC, &spec("把資料匯出成 CSV。", &["匯出大量資料", "檔名帶日期"]));
        write(web, "speclink/manual/export.md", "---\ntitle: 匯出\nsection: 日常操作\norder: 1\nkeywords: [csv]\nsources: [export-csv]\n---\n\n# 匯出\n");
    });
    assert_eq!(
        read(&setup),
        [json!({
            "project": web,
            "entries": [
                { "kind": "change", "name": "bulk-export", "line": "客戶要整批匯出。" },
                { "kind": "discussion", "name": "export-format", "line": "匯出" },
                { "kind": "spec", "name": "export-csv", "line": "把資料匯出成 CSV。", "headings": ["匯出大量資料", "檔名帶日期"] },
                { "kind": "manual", "name": "export", "line": "匯出" },
                { "kind": "archived", "name": "2026-06-30-add-rate-limit", "line": null },
                { "kind": "archived", "name": "2026-06-29-add-export", "line": null },
            ],
            "failed": null,
        })]
    );
}

#[test]
fn specs_are_listed_by_name_whatever_order_the_folder_gives() {
    let names = ["orders", "export-csv", "zones", "api-rate-limit", "login", "billing", "manual", "audit-log"];
    let (setup, _) = with_web(|_, web| {
        for name in names {
            write(web, &format!("speclink/specs/{name}/spec.md"), &spec("用途。", &[]));
        }
    });
    let mut sorted = names;
    sorted.sort_unstable();
    let listed: Vec<_> = of_kind(&setup, "spec").iter().map(|spec| spec["name"].as_str().unwrap().to_string()).collect();
    assert_eq!(listed, sorted);
}

#[test]
fn the_rest_of_a_document_is_not_in_the_list() {
    let (setup, _) = with_web(|_, web| {
        change(web, "bulk-export", "", &[false]);
        write(web, "speclink/changes/bulk-export/proposal.md", "## Why\n\n客戶要整批匯出。\n\n佇列滿了就逾時。\n\n## What Changes\n\n- 改成背景執行\n");
        write(web, SPEC, &spec("把資料匯出成 CSV。", &["檔名帶日期"]));
    });
    let sent = read(&setup)[0].to_string();
    assert!(sent.contains("客戶要整批匯出。") && sent.contains("檔名帶日期"), "{sent}");
    for text in ["逾時", "背景執行", "照做"] {
        assert!(!sent.contains(text), "{text}: {sent}");
    }
}

#[test]
fn a_change_in_a_worktree_is_read_from_there() {
    let (setup, web) = with_web(|_, web| {
        change(web, "bulk-export", "", &[false]);
        in_worktree(web, "bulk-export");
    });
    let copy = worktree(&web, "bulk-export");
    write(&copy, "speclink/changes/bulk-export/proposal.md", "## Why\n\n改成背景匯出。\n");
    let changes = of_kind(&setup, "change");
    assert_eq!(changes, [json!({ "kind": "change", "name": "bulk-export", "line": "改成背景匯出。", "worktree": copy })]);
}

#[test]
fn what_is_missing_from_a_spec_or_a_proposal_is_left_out() {
    let (setup, _) = with_web(|_, web| {
        change(web, "bulk-export", "", &[false]);
        fs::remove_file(web.join("speclink/changes/bulk-export/proposal.md")).unwrap();
        write(web, SPEC, &spec("TBD - created by archiving change 'add-export'. Update Purpose after archive.", &[]));
    });
    assert_eq!(of_kind(&setup, "change")[0]["line"], Value::Null);
    assert_eq!(of_kind(&setup, "spec"), [json!({ "kind": "spec", "name": "export-csv", "line": null, "headings": [] })]);
}

#[test]
fn projects_are_sent_one_by_one_and_a_failing_one_does_not_stop_the_rest() {
    let setup = open(FakeCore::start(), |_, root| {
        let (web, gone, plain, broken) = (project(root, "acme-web"), root.join("docs-site"), root.join("notes"), root.join("broken"));
        change(&web, "bulk-export", "", &[false]);
        write(&plain, "README.md", "# 沒有 Speclink\n");
        write(&broken, ".speclink.yaml", "tools: [");
        let api = project(root, "acme-api");
        change(&api, "add-api-tokens", "", &[false]);
        listed(root, &[&web, &gone, &plain, &broken, &api]);
    });
    let sent = read(&setup);
    let names: Vec<_> = sent.iter().map(|one| Path::new(one["project"].as_str().unwrap()).file_name().unwrap().to_str().unwrap()).collect();
    assert_eq!(names, ["acme-web", "docs-site", "notes", "broken", "acme-api"]);
    let counts: Vec<_> = sent.iter().map(|one| one["entries"].as_array().unwrap().len()).collect();
    assert_eq!(counts, [1, 0, 0, 0, 1]);
    let failed: Vec<_> = sent.iter().map(|one| one["failed"].as_str()).collect();
    assert_eq!((failed[0], failed[1], failed[2], failed[4]), (None, Some("error.notFolder"), None, None));
    assert!(failed[3].is_some_and(|reason| !reason.is_empty()));
}

#[test]
fn an_unreadable_folder_is_a_failure_and_the_other_kinds_are_still_listed() {
    let (setup, web) = with_web(|_, web| {
        change(web, "bulk-export", "", &[false]);
        write(web, SPEC, &spec("匯出。", &[]));
    });
    let specs = web.join("speclink/specs");
    fs::set_permissions(&specs, fs::Permissions::from_mode(0o000)).unwrap();
    let sent = read(&setup);
    fs::set_permissions(&specs, fs::Permissions::from_mode(0o755)).unwrap();
    assert_eq!(sent[0]["entries"].as_array().unwrap().len(), 1);
    assert!(sent[0]["failed"].as_str().is_some_and(|reason| !reason.is_empty()));
}

#[test]
fn a_spec_that_cannot_be_read_is_listed_by_name_until_it_can() {
    let (setup, web) = with_web(|_, web| write(web, SPEC, &spec("匯出。", &["檔名"])));
    let allow = |mode| fs::set_permissions(web.join(SPEC), fs::Permissions::from_mode(mode)).unwrap();
    allow(0o000);
    assert_eq!(of_kind(&setup, "spec"), [json!({ "kind": "spec", "name": "export-csv", "line": null, "headings": [] })]);
    allow(0o644);
    assert_eq!(of_kind(&setup, "spec")[0]["headings"], json!(["檔名"]));
}

#[test]
fn a_spec_is_parsed_again_only_after_its_file_changed() {
    let (setup, web) = with_web(|_, web| write(web, SPEC, &spec("舊的。", &["匯出"])));
    let file = web.join(SPEC);
    let written = fs::metadata(&file).unwrap().modified().unwrap();
    let line = || of_kind(&setup, "spec")[0]["line"].clone();
    assert_eq!(line(), "舊的。");

    // 大小與修改時間都沒變：用記住的那一份，沒有再讀。
    write(&web, SPEC, &spec("新的。", &["匯出"]));
    File::options().write(true).open(&file).unwrap().set_modified(written).unwrap();
    assert_eq!(line(), "舊的。");

    File::options().write(true).open(&file).unwrap().set_modified(written + std::time::Duration::from_secs(1)).unwrap();
    assert_eq!(line(), "新的。");
    fs::remove_file(&file).unwrap();
    assert_eq!(of_kind(&setup, "spec"), [] as [Value; 0]);
}
