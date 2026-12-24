use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

use super::*;

fn folder() -> tempfile::TempDir {
    tempfile::tempdir().unwrap()
}

fn tools(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| name.to_string()).collect()
}

/// 資料夾裡的每個檔案與內容；空的資料夾也列出來。
fn everything(root: &Path) -> BTreeMap<PathBuf, Option<Vec<u8>>> {
    fn walk(root: &Path, dir: &Path, found: &mut BTreeMap<PathBuf, Option<Vec<u8>>>) {
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            let content = path.is_file().then(|| fs::read(&path).unwrap());
            if content.is_none() {
                walk(root, &path, found);
            }
            found.insert(path.strip_prefix(root).unwrap().to_path_buf(), content);
        }
    }
    let mut found = BTreeMap::new();
    walk(root, root, &mut found);
    found
}

#[test]
fn a_project_is_in_one_of_five_states() {
    let put = |files: &[(&str, &str)]| {
        let folder = folder();
        for (path, content) in files {
            let path = folder.path().join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, content).unwrap();
        }
        folder
    };
    let cases = [
        (put(&[("README.md", "")]), SpeclinkState::None),
        (put(&[(".speclink.yaml", ""), ("speclink/config.yaml", "")]), SpeclinkState::Ready),
        (put(&[("speclink/config.yaml", "")]), SpeclinkState::NeedsAdopt { renames: false }),
        (put(&[("openspec/config.yaml", "")]), SpeclinkState::NeedsAdopt { renames: true }),
        (put(&[(".speclink.yaml", "remote:\n  url: https://specs.example.com\n")]), SpeclinkState::Remote),
        // 同名但不是規格資料夾的，例如引擎自己的原始碼。
        (put(&[("speclink/README.md", "")]), SpeclinkState::None),
    ];
    for (project, expected) in cases {
        let before = everything(project.path());
        assert_eq!(state(project.path()), expected, "{:?}", before.keys());
        assert_eq!(everything(project.path()), before, "只看不寫");
    }
    // 讀不懂的設定檔，與寫了 remote 卻沒有網址的。
    for broken in ["tools: [", "remote:\n"] {
        let project = put(&[(".speclink.yaml", broken)]);
        assert!(matches!(state(project.path()), SpeclinkState::Broken { reason } if !reason.is_empty()), "{broken}");
    }
}

#[test]
fn speclink_in_a_folder_above_does_not_count() {
    for above in ["tools: []", "tools: ["] {
        let folder = folder();
        fs::write(folder.path().join(".speclink.yaml"), above).unwrap();
        let project = folder.path().join("docs-site");
        fs::create_dir(&project).unwrap();
        assert_eq!(state(&project), SpeclinkState::None, "{above}");
    }
}

#[test]
fn enabling_writes_exactly_what_the_engine_writes() {
    let (ours, engine) = (folder(), folder());
    for project in [&ours, &engine] {
        fs::write(project.path().join(".gitignore"), "node_modules/\n").unwrap();
    }
    enable(ours.path(), &tools(&["claude", "codex"])).unwrap();
    let selected = speclink_core::init::parse_tool_names(&["claude", "codex"]).unwrap();
    speclink_core::init::init(engine.path(), &selected, false, "speclink").unwrap();
    let written = everything(ours.path());
    assert_eq!(written, everything(engine.path()));
    assert!(written.contains_key(Path::new(".claude/skills/speclink-discuss/SKILL.md")));
    assert_eq!(state(ours.path()), SpeclinkState::Ready);
}

#[test]
fn a_project_with_specs_but_no_settings_is_completed() {
    let project = folder();
    fs::create_dir_all(project.path().join("openspec/specs")).unwrap();
    fs::write(project.path().join("openspec/config.yaml"), "locale: tw\n").unwrap();
    enable(project.path(), &tools(&["claude"])).unwrap();
    assert_eq!(state(project.path()), SpeclinkState::Ready);
    assert_eq!(fs::read_to_string(project.path().join("speclink/config.yaml")).unwrap(), "locale: tw\n");
}

#[test]
fn nothing_is_written_when_it_cannot_be_enabled() {
    let project = folder();
    let refused = enable(project.path(), &tools(&["claude", "antigravity"]));
    assert!(refused.unwrap_err().contains("antigravity"));
    assert!(everything(project.path()).is_empty());

    // 已經有的不再寫一次。
    enable(project.path(), &tools(&["claude"])).unwrap();
    let before = everything(project.path());
    assert_eq!(enable(project.path(), &tools(&["codex"])), Err("error.alreadyEnabled".to_string()));
    assert_eq!(everything(project.path()), before);
}

#[cfg(unix)]
#[test]
fn a_folder_that_cannot_be_written_says_why() {
    use std::os::unix::fs::PermissionsExt;
    let project = folder();
    fs::set_permissions(project.path(), fs::Permissions::from_mode(0o555)).unwrap();
    let refused = enable(project.path(), &tools(&["claude"]));
    fs::set_permissions(project.path(), fs::Permissions::from_mode(0o755)).unwrap();
    assert!(refused.unwrap_err().contains("denied"));
    enable(project.path(), &tools(&["claude"])).unwrap();
}

#[cfg(unix)]
mod with_a_core {
    use serde_json::{json, Value};

    use super::*;
    use crate::launch::tests::with_a_core::{install, ready};

    fn saved(root: &Path) -> Value {
        serde_json::from_slice(&fs::read(root.join("settings/projects.json")).unwrap()).unwrap()
    }

    #[test]
    fn the_page_is_told_everything_it_shows() {
        let setup = ready(|_| json!([]));
        let web = setup.root.join("acme-web");
        let shown = setup.herd.speclink(&web, false).unwrap();
        assert_eq!(
            serde_json::to_value(shown).unwrap(),
            json!({
                "state": "none",
                "later": false,
                "command": false,
                "tools": [
                    { "id": "claude", "folder": ".claude/skills" },
                    { "id": "codex", "folder": ".agents/skills" },
                    { "id": "pi", "folder": ".pi/skills" },
                ],
            })
        );
        assert_eq!(setup.herd.speclink(&setup.root, false), Err("error.notFolder".to_string()));
    }

    #[test]
    fn it_is_enabled_only_once_the_command_is_there() {
        let setup = ready(|_| json!([]));
        let web = setup.root.join("acme-web");
        let before = everything(&web);
        assert_eq!(setup.herd.enable_speclink(&web, &tools(&["claude"])), Err("error.speclinkMissing".to_string()));
        assert_eq!(everything(&web), before);
        install(&setup.root, "speclink");
        assert!(setup.herd.speclink(&web, true).unwrap().command);
        setup.herd.enable_speclink(&web, &tools(&["claude"])).unwrap();
        assert_eq!(setup.herd.speclink(&web, false).unwrap().state, SpeclinkState::Ready);
        // 只替清單上的專案寫。
        let other = setup.root.join("other");
        fs::create_dir(&other).unwrap();
        assert_eq!(setup.herd.enable_speclink(&other, &tools(&["claude"])), Err("error.notFolder".to_string()));
        assert!(everything(&other).is_empty());
    }

    #[test]
    fn not_now_is_remembered_beside_the_project() {
        let setup = ready(|_| json!([]));
        let web = setup.root.join("acme-web");
        setup.herd.speclink_later(&web).unwrap();
        assert!(setup.herd.speclink(&web, false).unwrap().later);
        assert_eq!(saved(&setup.root), json!({ "version": 1, "projects": [{ "path": web, "speclink": "later" }] }));
        assert!(everything(&web).keys().all(|path| path == Path::new(".git")), "專案裡沒有多出檔案");
    }
}
