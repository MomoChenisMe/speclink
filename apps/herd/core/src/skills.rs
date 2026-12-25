//! 使用者的技能：一種 agent 在一個專案裡讀得到哪些。只讀每個 `SKILL.md` 開頭的欄位，不寫入任何東西。

use std::collections::HashMap;
use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};

use serde::Serialize;
use serde_json::Value;

use crate::agents::AgentKind;
use crate::enable::skills_folder;
use crate::projects::real;
use crate::Herd;

/// 技能放在哪裡。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Source {
    Project,
    Personal,
    Plugin,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Skill {
    pub name: String,
    pub source: Source,
    pub path: String,
    pub description: String,
    /// 使用者可以自己執行它。
    pub invocable: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Skills {
    pub skills: Vec<Skill>,
    /// 找過的位置，照寫給使用者看的寫法。
    pub folders: Vec<String>,
    /// 讀不懂、沒有列出來的有幾個。
    pub failed: usize,
}

/// 除了專案裡自己的技能資料夾（`skills_folder`），每種 agent 還讀哪些，取自各自的文件。順序就是同名時誰優先。
/// 和 Herdr 面板 `model.js` 的 `SKILL_FOLDERS` 必須相同，由 panelRules.test.ts 比對。
const OTHER_FOLDERS: [(AgentKind, Source, &str); 6] = [
    (AgentKind::Claude, Source::Personal, "~/.claude/skills"),
    (AgentKind::Codex, Source::Personal, "~/.agents/skills"),
    (AgentKind::Codex, Source::Personal, "~/.codex/skills"),
    (AgentKind::Pi, Source::Project, ".agents/skills"),
    (AgentKind::Pi, Source::Personal, "~/.pi/agent/skills"),
    (AgentKind::Pi, Source::Personal, "~/.agents/skills"),
];

/// Claude Code 安裝外掛的地方。
const PLUGINS: &str = "~/.claude/plugins";

/// 開頭的欄位最多讀這麼多；超過的當成讀不懂。
const HEADER_LIMIT: u64 = 64 * 1024;

fn read(project: &Path, home: Option<&Path>, agent: AgentKind) -> Skills {
    let mut found = Skills::default();
    let own = skills_folder(agent).map(|folder| (Source::Project, folder));
    let others = OTHER_FOLDERS.iter().filter(|(kind, ..)| *kind == agent).map(|(_, source, folder)| (*source, *folder));
    for (source, folder) in own.into_iter().chain(others) {
        if let Some(path) = place(project, home, folder) {
            found.folders.push(folder.to_string());
            found.scan(source, &path, folder, "");
        }
    }
    if let (AgentKind::Claude, Some(home)) = (agent, home) {
        found.folders.push(PLUGINS.to_string());
        for (name, folder) in plugins(project, home) {
            found.scan(Source::Plugin, &folder, &folder.to_string_lossy(), &format!("{name}:"));
        }
    }
    found
}

/// `~/` 開頭的在家目錄，其他的在專案裡；不知道家目錄時是 `None`。
fn place(project: &Path, home: Option<&Path>, folder: &str) -> Option<PathBuf> {
    match folder.strip_prefix("~/") {
        Some(folder) => home.map(|home| home.join(folder)),
        None => Some(project.join(folder)),
    }
}

impl Skills {
    /// 加上一個資料夾裡的技能。`shown` 是這個資料夾寫給使用者看的樣子，`prefix` 加在名稱前面。
    fn scan(&mut self, source: Source, folder: &Path, shown: &str, prefix: &str) {
        let entries = fs::read_dir(folder).into_iter().flatten().flatten();
        let mut names: Vec<_> = entries.map(|entry| entry.file_name()).collect();
        names.sort();
        for base in names {
            let file = folder.join(&base).join("SKILL.md");
            if !file.exists() {
                continue;
            }
            let base = base.to_string_lossy();
            match fields(&file) {
                Some(mut fields) => self.skills.push(Skill {
                    name: format!("{prefix}{}", fields.get("name").and_then(|name| plain(name)).unwrap_or(&base)),
                    source,
                    path: format!("{shown}/{base}"),
                    description: fields.remove("description").unwrap_or_default(),
                    invocable: !fields
                        .get("user-invocable")
                        .and_then(|value| plain(value))
                        .is_some_and(|value| value.eq_ignore_ascii_case("false")),
                }),
                None => self.failed += 1,
            }
        }
    }
}

/// `SKILL.md` 開頭兩行 `---` 之間的欄位，縮排的續行接在同一欄後面；讀不懂時是 `None`。
/// 不當成 YAML 解析：說明裡常有沒加引號的冒號，agent 自己讀得懂，不能因此不列。
fn fields(file: &Path) -> Option<HashMap<String, String>> {
    // 管線之類的檔案會一直等不到內容。
    if !file.is_file() {
        return None;
    }
    let mut header = Vec::new();
    File::open(file).ok()?.take(HEADER_LIMIT).read_to_end(&mut header).ok()?;
    let header = String::from_utf8_lossy(&header);
    let mut lines = header.trim_start_matches('\u{feff}').lines();
    if lines.next()?.trim_end() != "---" {
        return None;
    }
    let mut fields = HashMap::new();
    let mut last = String::new();
    for line in lines {
        if line.trim_end() == "---" {
            return Some(fields);
        }
        let named = line.split_once(':').filter(|(key, _)| is_key(key));
        if let Some((key, value)) = named {
            last = key.to_string();
            fields.insert(last.clone(), value.trim().to_string());
        } else if line.starts_with([' ', '\t']) && !line.trim().is_empty() {
            if let Some(value) = fields.get_mut(&last) {
                *value = format!("{value} {}", line.trim());
            }
        }
    }
    None
}

/// 短的欄位的值：去掉成對的引號，或沒有引號時後面的註解。沒有內容時是 `None`。
fn plain(value: &str) -> Option<&str> {
    let quote = value.chars().next().filter(|first| ['"', '\''].contains(first));
    let text = match quote {
        Some(quote) => value[1..].split(quote).next()?,
        None if value.starts_with('#') => "",
        None => value.split(" #").next()?,
    };
    Some(text.trim()).filter(|text| !text.is_empty())
}

fn is_key(key: &str) -> bool {
    !key.is_empty() && key.chars().all(|letter| letter.is_ascii_alphabetic() || letter == '-')
}

/// 啟用中的 Claude Code 外掛：名稱與技能資料夾。快取裡有舊版本，所以照安裝紀錄與啟用設定找，不掃快取。
fn plugins(project: &Path, home: &Path) -> Vec<(String, PathBuf)> {
    let enabled = enabled_plugins(project, home);
    let record = json(&home.join(".claude/plugins/installed_plugins.json"));
    let installed = record["plugins"].as_object().into_iter().flatten();
    let folder = |entries: &Value| {
        let here = |entry: &&Value| {
            entry["scope"] == "user" || entry["projectPath"].as_str().is_some_and(|path| real(Path::new(path)) == real(project))
        };
        let path = PathBuf::from(entries.as_array()?.iter().find(here)?["installPath"].as_str()?);
        path.is_absolute().then(|| path.join("skills"))
    };
    installed
        .filter(|(key, _)| enabled.get(*key).copied().unwrap_or(false))
        .filter_map(|(key, entries)| Some((key.split('@').next()?.to_string(), folder(entries)?)))
        .collect()
}

/// 每個外掛有沒有啟用。後面的設定蓋過前面的：使用者的、專案的、專案裡只在這台電腦的。
fn enabled_plugins(project: &Path, home: &Path) -> HashMap<String, bool> {
    let files = [
        home.join(".claude/settings.json"),
        project.join(".claude/settings.json"),
        project.join(".claude/settings.local.json"),
    ];
    let mut enabled = HashMap::new();
    for settings in files.iter().map(|file| json(file)) {
        for (key, on) in settings["enabledPlugins"].as_object().into_iter().flatten() {
            enabled.insert(key.clone(), !matches!(on, Value::Null | Value::Bool(false)));
        }
    }
    enabled
}

/// 讀不到或讀不懂時是 null。
fn json(file: &Path) -> Value {
    fs::read(file).ok().and_then(|text| serde_json::from_slice(&text).ok()).unwrap_or_default()
}

impl Herd {
    /// 這種 agent 在這個專案能用的技能。
    pub fn skills(&self, project: &Path, agent: AgentKind) -> Result<Skills, String> {
        self.listed_folder(project)?;
        Ok(read(project, self.0.home.as_deref(), agent))
    }
}

#[cfg(test)]
mod tests;
