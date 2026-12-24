use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

use serde_json::{json, Value};
use speclink_desktop_core::settings::{read_schemas_at, read_settings_at};

use super::*;
use crate::link::fake_core::FakeCore;
use crate::tests::{listed, open, Setup};

const CONFIG: &str = "# 團隊一起維護\nschema: spec-driven\ntdd: true\n\n# 給 agent 的背景\ncontext: 舊的說明\nrules:\n  tasks:\n    - 完成後驗證\n";
const PROJECT_FILE: &str = "# 這個專案用的 agent\ntools:\n  - claude\nspec_dir: speclink\n";

fn write(project: &Path, path: &str, text: &str) {
    let path = project.join(path);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

fn config(project: &Path) -> String {
    fs::read_to_string(project.join("speclink/config.yaml")).unwrap()
}

/// 清單上有規格在本機的 `acme-web`；`prepare` 在打開之前改它的檔案。
fn with_web(prepare: impl FnOnce(&Path)) -> (Setup, PathBuf) {
    let setup = open(FakeCore::start(), |_, root| {
        let web = root.join("acme-web");
        write(&web, ".speclink.yaml", PROJECT_FILE);
        write(&web, "speclink/config.yaml", CONFIG);
        prepare(&web);
        listed(root, &[&web]);
    });
    setup.state();
    let web = setup.root.join("acme-web");
    (setup, web)
}

fn read(setup: &Setup, project: &Path) -> Value {
    serde_json::to_value(setup.herd.project_settings(project).unwrap()).unwrap()
}

#[test]
fn settings_are_what_the_desktop_reads_plus_the_agents_that_can_update_them() {
    let (setup, web) = with_web(|web| {
        write(web, ".agents/skills/speclink-config/SKILL.md", "---\nname: speclink-config\n---\n");
        write(web, ".claude/skills/speclink-apply/SKILL.md", "---\nname: speclink-apply\n---\n");
    });
    let mut settings = read(&setup, &web);
    assert_eq!(settings["configAgents"].take(), json!(["codex"]));
    let mut desktop = serde_json::to_value(read_settings_at(&web).unwrap()).unwrap();
    desktop["configAgents"] = Value::Null;
    assert_eq!(settings, desktop);
    assert_eq!(settings["workflow"]["context"], "舊的說明");
    assert_eq!(setup.herd.schemas(&web).unwrap(), read_schemas_at(&web).unwrap());
}

#[test]
fn saving_one_card_leaves_the_rest_of_the_file_alone() {
    let content = |content: Value| -> Content { serde_json::from_value(content).unwrap() };
    let fields = json!({ "locale": "tw", "specLocale": null, "tdd": true, "audit": true, "worktree": false, "conversation": null });
    type Write<'a> = Box<dyn Fn(&Herd, &Path) -> Result<(), String> + 'a>;
    let cases: [(&str, Write, &[&str], &[&str]); 6] = [
        (
            "專案說明",
            Box::new(|herd, web| herd.write_workflow_content(web, &content(json!({ "context": "新的說明" })))),
            &["context: 新的說明", "    - 完成後驗證"],
            &["舊的說明"],
        ),
        (
            "產出規則",
            Box::new(|herd, web| {
                herd.write_workflow_content(web, &content(json!({ "rules": [["tasks", ["完成後驗證", "寫出測試名稱"]]] })))
            }),
            &["context: 舊的說明", "- 完成後驗證", "- 寫出測試名稱"],
            &[],
        ),
        (
            "審查規則",
            Box::new(|herd, web| {
                let review = json!({ "baseline": "replace", "critical": ["不可以改公開的介面"], "warning": [], "suggestion": [] });
                herd.write_workflow_content(web, &content(json!({ "review": review })))
            }),
            &["context: 舊的說明", "    - 完成後驗證", "baseline: replace", "不可以改公開的介面"],
            &[],
        ),
        (
            "子代理模型",
            Box::new(|herd, web| {
                let models = json!({ "review": { "claude": "opus" }, "verify": {}, "choices": {} });
                herd.write_workflow_content(web, &content(json!({ "subagentModel": models })))
            }),
            &["context: 舊的說明", "    - 完成後驗證", "subagent_model:", "claude: opus"],
            &[],
        ),
        (
            "產出流程",
            Box::new(|herd, web| herd.write_workflow_fields(web, &serde_json::from_value(fields.clone()).unwrap())),
            &["context: 舊的說明", "    - 完成後驗證", "locale: tw", "audit: true"],
            &[],
        ),
        (
            "換流程",
            Box::new(|herd, web| {
                herd.create_schema(web, "short-flow")?;
                herd.write_schema(web, "short-flow")
            }),
            &["context: 舊的說明", "    - 完成後驗證", "schema: short-flow"],
            &["spec-driven"],
        ),
    ];
    for (page, write, has, gone) in cases {
        let (setup, web) = with_web(|_| {});
        write(&setup.herd, &web).unwrap();
        let text = config(&web);
        for line in ["# 團隊一起維護\n", "# 給 agent 的背景\n", "tdd: true\n"].iter().chain(has) {
            assert!(text.contains(line), "{page}: 少了 {line}\n{text}");
        }
        for line in gone {
            assert!(!text.contains(line), "{page}: 還有 {line}\n{text}");
        }
        assert_eq!(fs::read_to_string(web.join(".speclink.yaml")).unwrap(), PROJECT_FILE, "{page}");
    }
}

#[test]
fn choosing_the_agents_installs_their_skills() {
    let (setup, web) = with_web(|_| {});
    setup.herd.write_tools(&web, &["claude".to_string(), "codex".to_string()]).unwrap();
    assert_eq!(read(&setup, &web)["app"]["tools"], json!(["claude", "codex"]));
    assert_eq!(read(&setup, &web)["configAgents"], json!(["claude", "codex"]));
    assert!(fs::read_to_string(web.join(".speclink.yaml")).unwrap().contains("spec_dir: speclink\n"));
    assert_eq!(config(&web), CONFIG);
}

#[test]
fn a_flow_can_be_copied_shown_in_finder_and_deleted() {
    let (setup, web) = with_web(|_| {});
    assert_eq!(setup.herd.fork_schema(&web, "spec-driven"), Ok("spec-driven-custom".to_string()));
    let folder = web.join("speclink/schemas/spec-driven-custom");
    let listed = setup.herd.schemas(&web).unwrap().into_iter().find(|schema| schema.name == "spec-driven-custom").unwrap();
    assert_eq!(listed.path.as_deref(), folder.to_str());
    assert_eq!(setup.herd.schema_folder(&web, &folder), Ok(folder.clone()));
    setup.herd.delete_schema(&web, "spec-driven-custom").unwrap();
    assert!(!folder.exists());
    // 只有讀取時回傳過的資料夾：刪掉的、專案自己的與別的地方的都不行。
    for other in [folder, web.clone(), web.join("speclink/schemas/spec-driven-custom/.."), PathBuf::from("/")] {
        assert_eq!(setup.herd.schema_folder(&web, &other), Err("error.notFolder".to_string()), "{}", other.display());
    }
}

#[test]
fn a_flow_name_is_never_a_path() {
    let (setup, web) = with_web(|web| write(web, "speclink/outside/schema.yaml", "name: outside\n"));
    let before = files(&web);
    for name in ["", ".", "..", "../outside", "../../speclink", "a/b", "/tmp", "My Flow"] {
        let refused = [
            setup.herd.create_schema(&web, name),
            setup.herd.fork_schema(&web, name).map(|_| ()),
            setup.herd.delete_schema(&web, name),
        ];
        assert!(refused.iter().all(Result::is_err), "{name}: {refused:?}");
    }
    assert_eq!(files(&web), before);
}

/// 對一個專案做每一種讀寫。
fn everything(herd: &Herd, project: &Path) -> Vec<Result<(), String>> {
    let context = Content { context: Some("新的說明".to_string()), ..Content::default() };
    vec![
        herd.project_settings(project).map(|_| ()),
        herd.schemas(project).map(|_| ()),
        herd.write_workflow_fields(project, &WorkflowPolicyFields::default()),
        herd.write_workflow_content(project, &context),
        herd.write_tools(project, &["codex".to_string()]),
        herd.write_schema(project, "spec-driven"),
        herd.fork_schema(project, "spec-driven").map(|_| ()),
        herd.create_schema(project, "short-flow"),
        herd.delete_schema(project, "short-flow"),
        herd.schema_folder(project, &project.join("speclink/schemas/short-flow")).map(|_| ()),
    ]
}

/// 資料夾裡每個檔案的路徑與內容。
fn files(folder: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let mut all = Vec::new();
    for entry in fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() { all.extend(files(&path)) } else { all.push((path.clone(), fs::read(path).unwrap())) }
    }
    all.sort();
    all
}

#[test]
fn only_projects_on_the_list_with_local_specs_have_settings() {
    let setup = open(FakeCore::start(), |_, root| {
        let project = |name: &str, settings: &str| {
            let project = root.join(name);
            write(&project, ".speclink.yaml", settings);
            write(&project, "speclink/config.yaml", CONFIG);
            project
        };
        project("not-listed", "tools:\n  - claude\n");
        let docs = root.join("docs-site");
        fs::create_dir(&docs).unwrap();
        let old = root.join("not-enabled");
        write(&old, "speclink/config.yaml", CONFIG);
        fs::create_dir_all(old.join("speclink/changes")).unwrap();
        let team = project("team-specs", "remote:\n  url: https://specs.example.com\n");
        let lost = project("no-address", "remote:\n");
        listed(root, &[&docs, &old, &team, &lost]);
    });
    setup.state();
    let cases = [
        ("not-listed", "error.notFolder"),
        ("docs-site", "error.noSpecs"),
        ("not-enabled", "error.noSpecs"),
        ("team-specs", "error.noSpecs"),
        ("no-address", "remote"),
    ];
    for (name, reason) in cases {
        let project = setup.root.join(name);
        let before = files(&project);
        for (index, result) in everything(&setup.herd, &project).into_iter().enumerate() {
            let error = result.expect_err(&format!("{name} {index}"));
            assert!(error.contains(reason), "{name} {index}: {error}");
        }
        assert_eq!(files(&project), before, "{name}");
    }
}

#[test]
fn a_config_with_a_syntax_error_says_why_and_only_blocks_its_own_file() {
    let broken = "context: \"少了一個引號\nrules: {}\n";
    let (setup, web) = with_web(|web| write(web, "speclink/config.yaml", broken));
    let settings = read(&setup, &web);
    assert!(settings["workflow"]["parseError"].is_string(), "{settings}");
    assert_eq!(settings["app"], json!({ "tools": ["claude"], "customTools": [], "parseError": null }));
    let context = Content { context: Some("新的說明".to_string()), ..Content::default() };
    assert!(setup.herd.write_workflow_content(&web, &context).is_err());
    assert!(setup.herd.write_workflow_fields(&web, &WorkflowPolicyFields::default()).is_err());
    assert!(setup.herd.write_schema(&web, "spec-driven").is_err());
    assert_eq!(config(&web), broken);
    setup.herd.write_tools(&web, &["codex".to_string()]).unwrap();
    assert_eq!(read(&setup, &web)["app"]["tools"], json!(["codex"]));
}

#[test]
fn a_project_file_with_a_syntax_error_still_shows_the_other_pages() {
    let broken = "tools: [claude\n";
    let (setup, web) = with_web(|web| write(web, ".speclink.yaml", broken));
    let settings = read(&setup, &web);
    assert!(settings["app"]["parseError"].is_string(), "{settings}");
    assert_eq!(settings["workflow"]["context"], "舊的說明");
    assert!(setup.herd.write_tools(&web, &["codex".to_string()]).is_err());
    assert_eq!(fs::read_to_string(web.join(".speclink.yaml")).unwrap(), broken);
}

#[test]
fn a_file_that_cannot_be_written_stays_as_it_was() {
    let (setup, web) = with_web(|_| {});
    let (folder, file) = (web.join("speclink"), web.join("speclink/config.yaml"));
    let allow = |mode| {
        fs::set_permissions(&file, fs::Permissions::from_mode(mode)).unwrap();
        fs::set_permissions(&folder, fs::Permissions::from_mode(mode | 0o111)).unwrap();
    };
    allow(0o444);
    let context = Content { context: Some("新的說明".to_string()), ..Content::default() };
    let written = setup.herd.write_workflow_content(&web, &context);
    allow(0o644);
    let error = written.unwrap_err();
    assert!(error.contains("speclink/config.yaml"), "{error}");
    assert_eq!(config(&web), CONFIG);
}

#[test]
fn a_misspelled_card_is_refused_instead_of_saving_nothing() {
    assert!(serde_json::from_value::<Content>(json!({ "contxt": "新的說明" })).is_err());
}
