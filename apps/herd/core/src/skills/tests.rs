use std::fs;
use std::path::PathBuf;

use serde_json::json;

use super::*;

/// 一個專案與一個家目錄。
struct Place {
    root: tempfile::TempDir,
}

impl Place {
    fn new() -> Place {
        let place = Place { root: tempfile::tempdir().unwrap() };
        fs::create_dir_all(place.project()).unwrap();
        fs::create_dir_all(place.home()).unwrap();
        place
    }

    fn project(&self) -> PathBuf {
        self.root.path().join("acme-web")
    }

    fn home(&self) -> PathBuf {
        self.root.path().join("home")
    }

    /// 寫一個檔案；`~/` 開頭的在家目錄，其他的在專案裡。
    fn write(&self, path: &str, content: &str) {
        let file = match path.strip_prefix("~/") {
            Some(path) => self.home().join(path),
            None => self.project().join(path),
        };
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, content).unwrap();
    }

    fn skill(&self, folder: &str) {
        self.write(&format!("{folder}/SKILL.md"), "---\ndescription: 說明\n---\n內容\n");
    }

    /// 記下安裝好的外掛。
    fn installed(&self, plugins: serde_json::Value) {
        let record = json!({ "version": 2, "plugins": plugins });
        self.write("~/.claude/plugins/installed_plugins.json", &record.to_string());
    }

    /// 一個外掛，裡面有一個同名的技能；回傳它的安裝紀錄。
    fn plugin(&self, name: &str) -> serde_json::Value {
        self.skill(&format!("~/.claude/plugins/cache/{name}/1.0.0/skills/{name}"));
        json!({ "scope": "user", "installPath": self.home().join(format!(".claude/plugins/cache/{name}/1.0.0")) })
    }

    fn read(&self, agent: AgentKind) -> Skills {
        read(&self.project(), Some(&self.home()), agent)
    }

    fn names(&self, agent: AgentKind) -> Vec<String> {
        self.read(agent).skills.into_iter().map(|skill| skill.name).collect()
    }
}

#[test]
fn each_agent_reads_its_own_folders() {
    let everywhere = [
        ".claude/skills",
        ".agents/skills",
        ".pi/skills",
        ".codex/skills",
        "~/.claude/skills",
        "~/.agents/skills",
        "~/.codex/skills",
        "~/.pi/agent/skills",
        "~/.pi/skills",
    ];
    let place = Place::new();
    for folder in everywhere {
        place.skill(&format!("{folder}/one"));
    }
    let (project, personal) = (Source::Project, Source::Personal);
    let cases = [
        (AgentKind::Claude, vec![(project, ".claude/skills"), (personal, "~/.claude/skills")]),
        (
            AgentKind::Codex,
            vec![(project, ".agents/skills"), (personal, "~/.agents/skills"), (personal, "~/.codex/skills")],
        ),
        (
            AgentKind::Pi,
            vec![
                (project, ".pi/skills"),
                (project, ".agents/skills"),
                (personal, "~/.pi/agent/skills"),
                (personal, "~/.agents/skills"),
            ],
        ),
        (AgentKind::Antigravity, vec![]),
    ];
    for (agent, folders) in cases {
        let found = place.read(agent);
        let expected: Vec<_> = folders.iter().map(|(source, folder)| (*source, format!("{folder}/one"))).collect();
        let places: Vec<_> = found.skills.iter().map(|skill| (skill.source, skill.path.clone())).collect();
        assert_eq!(places, expected, "{agent:?}");
        assert!(folders.iter().all(|(_, folder)| found.folders.contains(&folder.to_string())), "{:?}", found.folders);
    }
}

#[test]
fn a_skill_says_its_name_description_and_whether_it_can_be_run() {
    let place = Place::new();
    let write = |name: &str, content: &str| place.write(&format!(".claude/skills/{name}/SKILL.md"), content);
    write("a-folder", "---\nname: release-notes\ndescription: 寫更新日誌\nmodel: opus\n---\nname: 內容裡的不算\n");
    write("b-unnamed", "---\ndescription: >-\n  第一行\n  第二行\n---\n");
    write("c-hidden", "---\nuser-invocable: false\n---\n");
    write("d-windows", "\u{feff}---\r\nname: windows\r\ndescription: 換行不同\r\n---\r\n");
    let skill = |name: &str, folder: &str, description: &str, invocable| Skill {
        name: name.to_string(),
        source: Source::Project,
        path: format!(".claude/skills/{folder}"),
        description: description.to_string(),
        invocable,
    };
    assert_eq!(
        place.read(AgentKind::Claude).skills,
        [
            skill("release-notes", "a-folder", "寫更新日誌", true),
            skill("b-unnamed", "b-unnamed", ">- 第一行 第二行", true),
            skill("c-hidden", "c-hidden", "", false),
            skill("windows", "d-windows", "換行不同", true),
        ]
    );
}

#[test]
fn quotes_comments_and_empty_values_are_read_like_the_agent_does() {
    let place = Place::new();
    let read = |header: &str| {
        place.write(".claude/skills/a-folder/SKILL.md", &format!("---\n{header}\n---\n"));
        let skill = place.read(AgentKind::Claude).skills.remove(0);
        (skill.name, skill.invocable)
    };
    for (header, name) in [
        (r#"name: "deploy""#, "deploy"),
        ("name: 'deploy'", "deploy"),
        (r##"name: "deploy" # 正式環境"##, "deploy"),
        ("name: deploy # 正式環境", "deploy"),
        ("name: deploy#2", "deploy#2"),
        ("name:", "a-folder"),
        ("name: # 還沒取", "a-folder"),
        (r#"name: """#, "a-folder"),
    ] {
        assert_eq!(read(header), (name.to_string(), true), "{header}");
    }
    for (value, invocable) in [
        ("false", false),
        (r#""false""#, false),
        ("False", false),
        ("false # 只給 agent 用", false),
        ("true", true),
        ("", true),
    ] {
        assert_eq!(read(&format!("user-invocable: {value}")).1, invocable, "{value}");
    }
}

#[test]
fn a_plugin_counts_when_it_is_installed_and_enabled() {
    let place = Place::new();
    let mine = place.plugin("mine");
    let mut elsewhere = place.plugin("elsewhere");
    elsewhere["scope"] = json!("project");
    elsewhere["projectPath"] = json!(place.root.path().join("acme-api"));
    let mut here = place.plugin("here");
    here["scope"] = json!("project");
    here["projectPath"] = json!(place.project());
    place.installed(json!({
        "mine@market": [mine],
        "elsewhere@market": [elsewhere],
        "here@market": [here],
        "off@market": [place.plugin("off")],
        "never-enabled@market": [place.plugin("never-enabled")],
        "gone@market": [{ "scope": "user", "installPath": place.home().join("gone") }],
        "relative@market": [{ "scope": "user", "installPath": "relative" }],
    }));
    let enabled = |names: &[(&str, bool)]| {
        let plugins: serde_json::Map<_, _> = names.iter().map(|(name, on)| (format!("{name}@market"), json!(on))).collect();
        json!({ "enabledPlugins": plugins }).to_string()
    };
    place.write("~/.claude/settings.json", &enabled(&[("mine", true), ("elsewhere", true), ("off", true), ("gone", true), ("relative", true)]));
    place.write(".claude/settings.json", &enabled(&[("here", true), ("mine", false)]));
    // 本機的設定蓋過專案的，專案的蓋過使用者的。
    place.write(".claude/settings.local.json", &enabled(&[("mine", true), ("off", false)]));

    let found = place.read(AgentKind::Claude);
    let mut names: Vec<_> = found.skills.iter().map(|skill| (skill.source, skill.name.as_str())).collect();
    names.sort_by_key(|(_, name)| *name);
    assert_eq!(names, [(Source::Plugin, "here:here"), (Source::Plugin, "mine:mine")]);
    assert_eq!(found.failed, 0);
    // 外掛是 Claude Code 的。
    assert!(place.names(AgentKind::Codex).is_empty());
}

#[test]
fn a_broken_plugin_record_hides_only_the_plugins() {
    let place = Place::new();
    place.skill(".claude/skills/one");
    place.write("~/.claude/settings.json", r#"{ "enabledPlugins": { "a@market": true } }"#);
    for record in ["{", "[]", r#"{ "plugins": { "a@market": "no" } }"#, r#"{ "plugins": { "a@market": [{ "scope": "user" }] } }"#] {
        place.write("~/.claude/plugins/installed_plugins.json", record);
        assert_eq!(place.names(AgentKind::Claude), ["one"], "{record}");
    }
}

#[test]
fn a_file_that_makes_no_sense_is_left_out_and_counted() {
    let place = Place::new();
    place.skill(".claude/skills/good");
    let write = |name: &str, content: &str| place.write(&format!(".claude/skills/{name}/SKILL.md"), content);
    write("empty", "");
    write("no-header", "# 標題\n");
    write("never-ends", "---\nname: never-ends\n");
    write("too-long", &format!("---\nname: too-long\ndescription: {}\n---\n", "長".repeat(100_000)));
    fs::create_dir_all(place.project().join(".claude/skills/a-folder/SKILL.md")).unwrap();
    // 沒有 SKILL.md 的資料夾與散落的檔案不是技能。
    place.write(".claude/skills/notes/README.md", "");
    place.write(".claude/skills/README.md", "");
    let found = place.read(AgentKind::Claude);
    assert_eq!(found.skills.iter().map(|skill| skill.name.as_str()).collect::<Vec<_>>(), ["good"]);
    assert_eq!(found.failed, 5);
}

#[cfg(unix)]
#[test]
fn links_are_followed_and_broken_ones_are_ignored() {
    use std::os::unix::fs::symlink;
    let place = Place::new();
    place.skill("~/shared/one");
    let folder = place.home().join(".claude/skills");
    fs::create_dir_all(&folder).unwrap();
    symlink(place.home().join("shared/one"), folder.join("linked")).unwrap();
    symlink(place.home().join("gone"), folder.join("broken")).unwrap();
    symlink(&folder, folder.join("itself")).unwrap();
    let found = place.read(AgentKind::Claude);
    assert_eq!((found.skills.len(), found.failed), (1, 0));
    assert_eq!((found.skills[0].name.as_str(), found.skills[0].path.as_str()), ("linked", "~/.claude/skills/linked"));
}

#[test]
fn missing_folders_mean_no_skills_and_still_say_where_we_looked() {
    let place = Place::new();
    let looked = |agent| place.read(agent);
    let claude = looked(AgentKind::Claude);
    assert_eq!((claude.skills.len(), claude.failed), (0, 0));
    assert_eq!(claude.folders, [".claude/skills", "~/.claude/skills", "~/.claude/plugins"]);
    assert_eq!(looked(AgentKind::Codex).folders, [".agents/skills", "~/.agents/skills", "~/.codex/skills"]);
    // 不知道家目錄時只看專案。
    assert_eq!(read(&place.project(), None, AgentKind::Codex).folders, [".agents/skills"]);
}

#[cfg(unix)]
#[test]
fn only_projects_on_the_list_can_be_read() {
    use crate::link::fake_core::FakeCore;
    use crate::tests::{listed, open, repo};
    let setup = open(FakeCore::start(), |_, root| {
        for name in ["acme-web", "acme-api"] {
            let file = repo(root, name).join(".claude/skills/one/SKILL.md");
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(file, "---\n---\n").unwrap();
        }
        listed(root, &[&root.join("acme-web")]);
    });
    let read = |name: &str| setup.herd.skills(&setup.root.join(name), AgentKind::Claude);
    assert_eq!(read("acme-web").unwrap().skills.len(), 1);
    assert_eq!(read("acme-api"), Err("error.notFolder".to_string()));
    assert_eq!(read("acme-web/.claude"), Err("error.notFolder".to_string()));
}

#[test]
fn the_window_gets_the_shape_it_expects() {
    let place = Place::new();
    place.skill(".agents/skills/one");
    assert_eq!(
        serde_json::to_value(place.read(AgentKind::Codex)).unwrap(),
        json!({
            "skills": [{ "name": "one", "source": "project", "path": ".agents/skills/one", "description": "說明", "invocable": true }],
            "folders": [".agents/skills", "~/.agents/skills", "~/.codex/skills"],
            "failed": 0,
        })
    );
}
