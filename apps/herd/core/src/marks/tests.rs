use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use serde_json::{json, Value};

use super::*;
use crate::link::fake_core::{eventually, FakeCore};
use crate::projects::unread;
use crate::rows::row;
use crate::tests::{hanging, listed, open, repo, Setup};

/// 左欄的 `acme-web` 底下是這些終端機時，每一個要補上哪些標籤。
fn missing_in_web(terminals: Value) -> Value {
    let terminals: Vec<Terminal> = serde_json::from_value(terminals).unwrap();
    let mut projects = unread(&[PathBuf::from("/work/acme-web")]);
    projects[0].rows = terminals.iter().map(row).collect();
    json!(missing(&projects, &terminals).into_iter().collect::<BTreeMap<_, _>>())
}

/// 三個都補時的樣子。
fn all_three(project: &Path, address: &str) -> Value {
    json!({
        "speclink-herd.project": project,
        "flockbell.source": "speclink-herd",
        "flockbell.open": format!("speclink-herd://agent/{address}"),
    })
}

/// 規格的例子表「要補哪些」。空的來源等於沒有。
#[test]
fn what_is_missing_follows_where_it_came_from() {
    let only_project = || json!({ "speclink-herd.project": "/work/acme-web" });
    for (own, opener, all) in [
        (None, None, true),
        (None, Some("speclink-herd"), true),
        (None, Some("acme-studio"), false),
        (Some("acme-studio"), Some("speclink-herd"), false),
        (Some("speclink-herd"), Some("acme-studio"), true),
        (Some(""), Some("acme-studio"), false),
    ] {
        let from = |source: Option<&str>| source.map_or(json!({}), |source| json!({ "flockbell.source": source }));
        let mut terminals = json!([{ "address": "t2", "labels": from(own), "parent": opener.map(|_| "t1") }]);
        if opener.is_some() {
            terminals.as_array_mut().unwrap().push(json!({ "address": "t1", "labels": from(opener) }));
        }
        let mut expected = if all { all_three(Path::new("/work/acme-web"), "t2") } else { only_project() };
        if own == Some("speclink-herd") {
            expected.as_object_mut().unwrap().remove("flockbell.source");
        }
        assert_eq!(missing_in_web(terminals)["t2"], expected, "{own:?} {opener:?}");
    }
}

/// 中間隔了沒寫來源的也往上找；`parent` 是外部資料，指成一圈或指向不在的都當成沒有。
#[test]
fn the_source_is_looked_for_all_the_way_up() {
    let bare = |address: &str, parent: &str| json!({ "address": address, "parent": parent });
    let missing = missing_in_web(json!([
        { "address": "t1", "labels": { "flockbell.source": "acme-studio" } },
        bare("t2", "t1"),
        bare("t3", "t2"),
        bare("t4", "t5"),
        bare("t5", "t4"),
        bare("t6", "t6"),
        bare("t7", "t99"),
    ]));
    assert_eq!(missing["t3"], json!({ "speclink-herd.project": "/work/acme-web" }));
    for address in ["t4", "t5", "t6", "t7"] {
        assert_eq!(missing[address], all_three(Path::new("/work/acme-web"), address), "{address}");
    }
}

/// 只列出缺少或不同的；別的標籤不管寫什麼都不碰。
#[test]
fn only_the_labels_that_are_wrong_are_listed() {
    let mut labels = all_three(Path::new("/work/acme-web"), "t1");
    labels["herdr.space"] = json!("sp1");
    labels["speclink.change"] = json!("bulk-export");
    let missing = |key: &str, value: &str| {
        let mut labels = labels.clone();
        labels[key] = json!(value);
        missing_in_web(json!([{ "address": "t1", "labels": labels }]))
    };
    assert_eq!(missing("herdr.space", "sp2"), json!({}));
    for (key, wrong) in [
        ("speclink-herd.project", "/work/acme-api"),
        ("speclink-herd.project", "/work/acme-web/"),
        ("flockbell.open", "speclink-herd://agent/t2"),
        ("flockbell.open", ""),
    ] {
        let right = all_three(Path::new("/work/acme-web"), "t1")[key].clone();
        assert_eq!(missing(key, wrong), json!({ "t1": { key: right } }), "{key} {wrong}");
    }
}

/// 清單上有 `acme-web` 與 `acme-api`，並開始補標籤。
fn marking(prepare: impl FnOnce(&FakeCore, &Path)) -> (Setup, PathBuf) {
    let setup = open(FakeCore::start(), |core, root| {
        let web = repo(root, "acme-web");
        listed(root, &[&web, &repo(root, "acme-api")]);
        core.answer("terminal.label", json!({}));
        prepare(core, &web);
    });
    setup.herd.keep_marks();
    let web = setup.root.join("acme-web");
    (setup, web)
}

fn terminal(address: &str, folder: &Path, labels: Value) -> Value {
    json!({ "address": address, "cwd": folder, "created_ms": 1, "labels": labels })
}

/// 每次寫標籤時寫了哪一個、寫了什麼。
fn written(setup: &Setup) -> Vec<(String, Value)> {
    let calls = setup.core.calls("terminal.label");
    calls.into_iter().map(|call| (call["terminal"].as_str().unwrap().to_string(), call["labels"].clone())).collect()
}

fn addresses(setup: &Setup, project: usize) -> Vec<String> {
    setup.state().projects[project].rows.iter().map(|row| row.address.clone()).collect()
}

/// agent 用 `hc run --bg` 開的，與打開 app 之前就在執行的：都補上三個。都對的那一個不寫。
#[test]
fn a_terminal_without_labels_gets_them_and_the_others_are_left_alone() {
    let (setup, web) = marking(|core, web| {
        let mut opened = terminal("t2k1", web, json!({}));
        opened["parent"] = json!("t26r");
        core.set_terminals(json!([terminal("t26r", web, all_three(web, "t26r")), opened]));
    });
    eventually("補上標籤", || !written(&setup).is_empty());
    assert_eq!(written(&setup), [("t2k1".to_string(), all_three(&web, "t2k1"))]);
}

#[test]
fn a_terminal_of_another_app_keeps_its_source() {
    let (setup, web) = marking(|core, web| {
        core.set_terminals(json!([terminal("t1ng", web, json!({ "flockbell.source": "acme-studio" }))]));
    });
    eventually("補上標籤", || !written(&setup).is_empty());
    assert_eq!(written(&setup)[0], ("t1ng".to_string(), json!({ "speclink-herd.project": web })));
}

/// 換到清單上的另一個專案時只改專案的那一個；之後再離開也留在那裡，標籤不動。
#[test]
fn the_label_follows_the_terminal_to_another_project() {
    let (setup, web) = marking(|core, web| core.set_terminals(json!([terminal("t17p", web, all_three(web, "t17p"))])));
    let api = web.with_file_name("acme-api");
    eventually("在 acme-web", || addresses(&setup, 0) == ["t17p"]);
    setup.core.set_terminals(json!([terminal("t17p", &api, all_three(&web, "t17p"))]));
    eventually("改成 acme-api", || !written(&setup).is_empty());
    let moved = ("t17p".to_string(), json!({ "speclink-herd.project": api }));
    assert_eq!(written(&setup), [moved.clone()]);

    let playground = web.with_file_name("playground");
    setup.core.set_terminals(json!([terminal("t17p", &playground, all_three(&api, "t17p"))]));
    eventually("離開了資料夾", || setup.state().projects[1].rows.iter().any(|row| row.away));
    // 移出清單之後不再列出，已經有的標籤留著：放回來時才回得去。
    setup.herd.remove_project(&api).unwrap();
    assert_eq!(addresses(&setup, 0), [""; 0]);
    std::thread::sleep(Duration::from_millis(700));
    assert!(written(&setup).iter().all(|one| *one == moved), "{:?}", written(&setup));
}

#[cfg(unix)]
#[test]
fn nothing_is_written_before_the_projects_are_read() {
    let (silent, never_written) = std::io::pipe().unwrap();
    let (setup, web) = marking(|core, web| {
        // 讀 t2 的資料夾會卡住，t1 的專案也跟著還不知道。
        let stuck = hanging(web.parent().unwrap(), &silent);
        core.set_terminals(json!([terminal("t1", web, json!({})), terminal("t2", &stuck, json!({}))]));
    });
    assert!(setup.herd.state().reading);
    std::thread::sleep(Duration::from_millis(300));
    assert_eq!(written(&setup), []);
    drop(never_written);
    eventually("讀完就補", || !written(&setup).is_empty());
    assert_eq!(written(&setup)[0], ("t1".to_string(), all_three(&web, "t1")));
}

/// 被拒絕時左欄照常，到了間隔才再試一次。
#[test]
fn a_refused_label_is_tried_again_later() {
    let began = Instant::now();
    let (setup, _) = marking(|core, web| {
        core.set_terminals(json!([terminal("t2k1", web, json!({}))]));
        core.refuse("terminal.label");
    });
    eventually("寫過一次", || !written(&setup).is_empty());
    assert_eq!(addresses(&setup, 0), ["t2k1"]);
    eventually("再試一次", || written(&setup).len() == 2);
    assert!(began.elapsed() >= Duration::from_millis(500), "太快再試：{:?}", began.elapsed());
    assert_eq!(written(&setup)[0], written(&setup)[1]);
    assert_eq!(addresses(&setup, 0), ["t2k1"]);
}

/// 核心遲遲不回答時，左欄照常更新。
#[test]
fn writing_a_label_does_not_hold_up_the_sidebar() {
    let (setup, web) = marking(|core, web| {
        core.set_terminals(json!([terminal("t1", web, json!({}))]));
        core.delay("terminal.label", Duration::from_secs(30));
    });
    eventually("正在寫", || !written(&setup).is_empty());
    setup.core.set_terminals(json!([terminal("t1", &web, json!({})), terminal("t2", &web, json!({}))]));
    eventually("列出新的", || addresses(&setup, 0) == ["t1", "t2"]);
    assert_eq!(written(&setup).len(), 1);
}
