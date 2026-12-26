//! The skills of one tool for a checkout (spec node-sdk「createEngine 提供符合環境的
//! 技能」): where they come from, and what a Server's answer must be.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use speclink_checkout::skills::{skills_for, SkillSet};
use speclink_checkout::{code_of, RemoteSpecs, Specs};
use speclink_core::config::{CustomTool, Invocation};
use speclink_core::init::{managed_skills, ASSET_VERSION};
use speclink_core::skills::{RenderTarget, SpecLocation, Tool};
use speclink_core::workspace::Workspace;
use speclink_remote::client::Client;
use speclink_remote::transport::{Request, Response, Transport};
use speclink_remote::RemoteError;

const CLAUDE: RenderTarget = RenderTarget::Builtin(Tool::Claude);

/// A Server that gives `answer` (status, content) to every request, or no
/// answer at all. It keeps the requests.
#[derive(Clone)]
struct Server {
    answer: Option<(u16, String)>,
    seen: Arc<Mutex<Vec<String>>>,
}

impl Transport for Server {
    fn send(&self, request: &Request) -> Result<Response, RemoteError> {
        let path = request.url.split_once("/projects/demo").expect("a request of the project").1;
        let body = String::from_utf8(request.body.clone().unwrap_or_default()).unwrap();
        self.seen.lock().unwrap().push(format!("{} {path} {body}", request.method));
        let (status, body) = self.answer.clone().ok_or_else(|| RemoteError::unreachable("no route"))?;
        Ok(Response { status, body: body.into_bytes() })
    }
}

impl Server {
    fn new(status: u16, body: impl Into<String>) -> Server {
        Server { answer: Some((status, body.into())), seen: Arc::default() }
    }

    /// The connection after a handshake with these `capabilities`.
    fn specs(&self, capabilities: &str) -> RemoteSpecs {
        let binding = serde_json::from_str(&format!(
            r#"{{"actor":{{"id":"u","name":"U"}},"project":{{"id":"p","key":"demo","name":"Demo"}},"repo":{{"id":"r","key":"backend","name":"Backend"}},"apiVersion":"1","engineVersion":"0.1.0","capabilities":{capabilities}}}"#
        ))
        .unwrap();
        let base = "http://speclink.invalid/api/speclink/v1/projects/demo";
        RemoteSpecs::new(Client::with_transport(base, Some("backend"), Box::new(self.clone())), &binding)
    }
}

const GIVES_SKILLS: &str = r#"{"skills":{"version":"v9.9.9"}}"#;

struct Folder(PathBuf);

impl Folder {
    fn new(tag: &str) -> Folder {
        let root = std::env::temp_dir().join(format!("speclink-checkout-skills-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        Folder(root)
    }

    fn config(self, text: &str) -> Folder {
        std::fs::create_dir_all(self.0.join("docs")).unwrap();
        std::fs::write(self.0.join("docs").join("config.yaml"), text).unwrap();
        self
    }

    fn ws(&self) -> Workspace {
        Workspace { root: self.0.clone(), spec_dir_name: "docs".into() }
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn names_and_texts(set: &SkillSet) -> Vec<(String, String)> {
    set.skills.iter().map(|skill| (format!("speclink-{}", skill.name), skill.content.clone())).collect()
}

fn own(worktree_on: bool, location: SpecLocation) -> Vec<(String, String)> {
    let mut skills = managed_skills(CLAUDE, worktree_on, "docs", location);
    skills.sort();
    skills
}

fn text(name: &str) -> String {
    format!("---\nname: speclink-{name}\ndescription: \"Use {name} \\\"now\\\": it helps\"\n---\n\nfrom the server\n")
}

/// An answer for claude with these skills; `None` is one with no text.
fn answer(skills: &[(&str, Option<&str>)]) -> String {
    let skills: Vec<serde_json::Value> =
        skills.iter().map(|(name, content)| serde_json::json!({ "name": name, "digest": "sha256:0", "content": content })).collect();
    serde_json::json!({ "version": "v9.9.9", "targets": [{ "tool": "claude", "skills": skills }] }).to_string()
}

fn files(root: &Path) -> usize {
    std::fs::read_dir(root).unwrap().count()
}

#[test]
fn a_local_project_has_the_programs_own_skills_by_its_worktree_policy() {
    for (tag, config, worktree_on) in [("off", "schema: spec-driven\n", false), ("on", "worktree: true\n", true)] {
        let folder = Folder::new(tag).config(config);
        let set = skills_for(&folder.ws(), &Specs::Local, CLAUDE).unwrap();
        assert_eq!((set.version.as_str(), set.from_server), (ASSET_VERSION, false));
        assert_eq!(names_and_texts(&set), own(worktree_on, SpecLocation::InCheckout));
        for skill in &set.skills {
            assert!(skill.content.contains("description:") && skill.description.starts_with("Use when"), "{}", skill.name);
        }
    }
}

#[test]
fn a_server_that_gives_skills_is_asked_for_the_one_tool() {
    let folder = Folder::new("server");
    let server = Server::new(200, answer(&[("propose", Some(&text("propose"))), ("apply", Some(&text("apply")))]));
    let set = skills_for(&folder.ws(), &Specs::Remote(&server.specs(GIVES_SKILLS)), CLAUDE).unwrap();
    assert_eq!((set.version.as_str(), set.from_server), ("v9.9.9", true));
    let given: Vec<_> = set.skills.iter().map(|s| (s.name.as_str(), s.description.as_str(), s.content.clone())).collect();
    assert_eq!(given, [("apply", "Use apply \"now\": it helps", text("apply")), ("propose", "Use propose \"now\": it helps", text("propose"))]);
    assert_eq!(*server.seen.lock().unwrap(), [r#"POST /skills {"targets":[{"tool":"claude"}],"contents":true}"#]);
    assert_eq!(files(&folder.0), 0, "it writes nothing");
}

#[test]
fn a_tool_of_the_callers_own_goes_with_how_it_calls_speclink() {
    let folder = Folder::new("custom");
    let server = Server::new(200, r#"{"version":"v9.9.9","targets":[{"tool":"my-agent","skills":[]}]}"#);
    let tool = CustomTool {
        name: "my-agent".into(),
        skills_dir: "skills".into(),
        instructions_file: None,
        invocation: Invocation::ToolCall,
    };
    let set = skills_for(&folder.ws(), &Specs::Remote(&server.specs(GIVES_SKILLS)), RenderTarget::Custom(&tool)).unwrap();
    assert!(set.from_server && set.skills.is_empty(), "a tool the Server has no skill for is no failure");
    assert_eq!(
        *server.seen.lock().unwrap(),
        [r#"POST /skills {"targets":[{"tool":"my-agent","custom":{"invocation":"tool-call"}}],"contents":true}"#]
    );
}

#[test]
fn a_server_from_before_the_skills_is_not_asked() {
    // The folder has an old spec folder: its worktree policy is not the Server's.
    let folder = Folder::new("old").config("worktree: true\n");
    let server = Server::new(200, "");
    let set = skills_for(&folder.ws(), &Specs::Remote(&server.specs("{}")), CLAUDE).unwrap();
    assert_eq!((set.version.as_str(), set.from_server), (ASSET_VERSION, false));
    assert_eq!(names_and_texts(&set), own(false, SpecLocation::Elsewhere));
    assert_eq!(*server.seen.lock().unwrap(), Vec::<String>::new());
}

#[test]
fn an_answer_that_is_not_the_tools_skills_gives_none_of_them() {
    let good = text("apply");
    let ok = ("apply", Some(good.as_str()));
    let other_tool = answer(&[ok]).replace("claude", "codex");
    let no_description = good.replace("description", "about");
    let not_text = good.replace("\"Use apply \\\"now\\\": it helps\"", "[1]");
    for (body, words) in [
        (answer(&[ok, ("propose", None)]), "'propose'"),
        (answer(&[ok, ("propose", Some(&no_description))]), "'propose'"),
        (answer(&[ok, ("propose", Some(&not_text))]), "'propose'"),
        (answer(&[ok, ("propose", Some("just text"))]), "'propose'"),
        (answer(&[ok, ("../../escape", Some(&good))]), "../../escape"),
        (answer(&[ok, ok]), "'apply'"),
        (other_tool, "'claude'"),
        (r#"{"version":"v9.9.9","targets":[]}"#.to_string(), "'claude'"),
        ("<html>".to_string(), "unexpected server response"),
    ] {
        let server = Server::new(200, body.clone());
        let folder = Folder::new("bad");
        let e = skills_for(&folder.ws(), &Specs::Remote(&server.specs(GIVES_SKILLS)), CLAUDE).err().expect(&body);
        assert_eq!(code_of(&e), "error", "{body}: {}", e.message);
        assert!(e.message.starts_with("could not get the skills from the server: "), "{}", e.message);
        assert!(e.message.contains(words), "{words}: {}", e.message);
    }
}

#[test]
fn a_request_that_fails_has_the_code_of_the_servers_failure() {
    let refused = |status: u16, reason: &str| {
        Server::new(status, format!(r#"{{"status":{status},"reason":"{reason}","message":"the server's words"}}"#))
    };
    let offline = Server { answer: None, seen: Arc::default() };
    for (server, code) in [
        (offline, "unavailable"),
        (refused(401, "permission_denied"), "permission_denied"),
        (refused(403, "permission_denied"), "permission_denied"),
        (refused(503, "unavailable"), "unavailable"),
    ] {
        let folder = Folder::new("fails");
        let e = skills_for(&folder.ws(), &Specs::Remote(&server.specs(GIVES_SKILLS)), CLAUDE).err().expect(code);
        assert_eq!(code_of(&e), code, "{}", e.message);
        assert!(e.message.starts_with("could not get the skills from the server: "), "{}", e.message);
    }
}
