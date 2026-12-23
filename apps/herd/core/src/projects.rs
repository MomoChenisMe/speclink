//! 左欄的專案：清單、每個終端機屬於哪一個，以及還沒加入但有終端機在裡面的 git 專案。
//! 歸屬只讀檔案、不執行 git：每次重讀都要對每個終端機判定一次。

use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use speclink_core::util::write_file;

use crate::hc::Terminal;
use crate::rows::{self, Row};

/// 左欄的一組。
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Project {
    pub path: PathBuf,
    /// 資料夾名稱；和別的專案同名時，後面加上層資料夾的名稱。
    pub name: String,
    /// 資料夾不見了。
    pub missing: bool,
    pub rows: Vec<Row>,
}

/// 「加入專案」裡可以勾選的一項。
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Found {
    pub path: PathBuf,
    pub name: String,
    pub terminals: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Added {
    pub outcome: AddOutcome,
    /// 清單上的路徑：選到 worktree 時是它的主資料夾。
    pub path: PathBuf,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum AddOutcome {
    Added,
    AlreadyListed,
}

/// `projects.json` 的格式版本。
const VERSION: u32 = 1;

#[derive(Serialize, Deserialize)]
struct Saved {
    version: u32,
    projects: Vec<Entry>,
}

#[derive(Serialize, Deserialize)]
struct Entry {
    path: PathBuf,
}

/// 畫面上方要告訴使用者的事。
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Notice {
    /// 清單檔讀不出來，以空清單開始；原本的內容在 `backup`。
    ProjectsReset { backup: PathBuf },
}

/// 專案清單，順序就是顯示順序。存在 app 設定資料夾的 `projects.json`。
#[derive(Debug)]
pub struct ProjectList {
    file: PathBuf,
    paths: Vec<PathBuf>,
}

impl ProjectList {
    /// 讀出保存的清單。內容讀不懂時改名成 `projects.json.bak`，以空清單開始。
    pub fn open(file: PathBuf) -> (Self, Option<Notice>) {
        let error = match load(&file) {
            Ok(paths) => return (ProjectList { file, paths }, None),
            Err(error) => error.kind(),
        };
        let notice = (error != ErrorKind::NotFound).then(|| {
            let backup = beside(&file, ".bak");
            // 讀不到不等於壞掉，檔案留在原處；留著的原檔由 `current` 擋住，不會被之後的保存蓋掉。
            let moved = error == ErrorKind::InvalidData && fs::rename(&file, &backup).is_ok();
            Notice::ProjectsReset { backup: if moved { backup } else { file.clone() } }
        });
        (ProjectList { file, paths: Vec::new() }, notice)
    }

    /// 移出清單。只改清單，不碰專案的檔案。
    pub fn remove(&mut self, path: &Path) -> Result<(), String> {
        let mut paths = self.current()?;
        paths.retain(|listed| listed != path);
        self.save(paths)
    }

    /// 改清單之前重讀檔案：開發版與安裝版共用它，另一邊可能剛改過。讀不出來時不往下做，免得蓋掉原本的內容。
    fn current(&self) -> Result<Vec<PathBuf>, String> {
        match load(&self.file) {
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(self.paths.clone()),
            loaded => loaded.map_err(|_| "error.projectsUnreadable".to_string()),
        }
    }

    /// 寫入失敗時，記憶體裡的清單不變。
    fn save(&mut self, paths: Vec<PathBuf>) -> Result<(), String> {
        let projects = paths.iter().map(|path| Entry { path: path.clone() }).collect();
        let content = serde_json::to_string_pretty(&Saved { version: VERSION, projects }).map_err(|e| e.to_string())?;
        write_file(&self.file, &content).map_err(|error| error.to_string())?;
        self.paths = paths;
        Ok(())
    }

    pub fn paths(&self) -> &[PathBuf] {
        &self.paths
    }

    pub fn add(&mut self, folder: &Path) -> Result<Added, String> {
        if !folder.is_absolute() || !folder.is_dir() {
            return Err("error.notFolder".to_string());
        }
        let place = locate(folder);
        // 這個子資料夾只在 worktree 的分支上有時，主資料夾裡沒有對應的位置。
        let path = match place.repo {
            Some(repo) if !place.folder.is_dir() => repo,
            _ => place.folder,
        };
        let mut paths = self.current()?;
        if paths.iter().any(|listed| real(listed) == path) {
            self.paths = paths;
            return Ok(Added { outcome: AddOutcome::AlreadyListed, path });
        }
        paths.push(path.clone());
        self.save(paths)?;
        Ok(Added { outcome: AddOutcome::Added, path })
    }
}

/// 清單檔現在的內容。讀得到但看不懂時，錯誤的種類是 `InvalidData`。
fn load(file: &Path) -> io::Result<Vec<PathBuf>> {
    let saved: Option<Saved> = serde_json::from_slice(&fs::read(file)?).ok();
    let saved = saved.filter(|saved| saved.version == VERSION).ok_or(ErrorKind::InvalidData)?;
    Ok(saved.projects.into_iter().map(|entry| entry.path).collect())
}

/// 還沒讀任何檔案時的各個專案：只有路徑與名稱。
pub fn unread(listed: &[PathBuf]) -> Vec<Project> {
    let project = |path: &PathBuf| Project {
        path: path.clone(),
        name: name_among(listed, path),
        missing: false,
        rows: Vec::new(),
    };
    listed.iter().map(project).collect()
}

/// 拿掉已經不在清單上的專案，不讀檔。它的終端機歸到清單上包住它的專案，取路徑最長的；沒有時才跟著拿掉。
pub fn keep_listed(projects: Vec<Project>, listed: &[PathBuf]) -> Vec<Project> {
    let (mut kept, removed): (Vec<_>, Vec<_>) =
        projects.into_iter().partition(|project| listed.contains(&project.path));
    for inner in removed {
        let around = kept.iter_mut().filter(|project| inner.path.starts_with(&project.path));
        if let Some(outer) = around.max_by_key(|project| project.path.components().count()) {
            outer.rows.extend(inner.rows);
            rows::sort(&mut outer.rows);
        }
    }
    kept
}

/// 左欄的各個專案，以及還可以加入的專案。會讀每個資料夾的檔案，呼叫時不要鎖著狀態。
pub fn arrange(listed: &[PathBuf], terminals: &[Terminal], home: Option<&Path>) -> (Vec<Project>, Vec<Found>) {
    let located = located(terminals);
    (assign(listed, &located), found(listed, &located, home))
}

/// 把終端機分到清單上的各個專案。
fn assign(listed: &[PathBuf], located: &[(&Terminal, Place)]) -> Vec<Project> {
    let roots: Vec<PathBuf> = listed.iter().map(|path| real(path)).collect();
    let mut projects = unread(listed);
    for project in &mut projects {
        project.missing = !project.path.is_dir();
    }
    for (terminal, place) in located {
        // 以完整的路徑片段比較；好幾個都包含時取最長的。
        let owner = (0..roots.len())
            .filter(|&index| place.folder.starts_with(&roots[index]))
            .max_by_key(|&index| roots[index].components().count());
        if let Some(index) = owner {
            projects[index].rows.push(rows::row(terminal));
        }
    }
    for project in &mut projects {
        rows::sort(&mut project.rows);
    }
    projects
}

/// 有終端機在裡面、還沒加入清單的 git 專案，不含家目錄本身。
fn found(listed: &[PathBuf], located: &[(&Terminal, Place)], home: Option<&Path>) -> Vec<Found> {
    let skipped: Vec<PathBuf> = listed.iter().map(PathBuf::as_path).chain(home).map(real).collect();
    let mut counts: BTreeMap<PathBuf, usize> = BTreeMap::new();
    for (_, place) in located {
        if let Some(repo) = place.repo.as_ref().filter(|repo| !skipped.contains(repo)) {
            *counts.entry(repo.clone()).or_default() += 1;
        }
    }
    counts.into_iter().map(|(path, terminals)| Found { name: folder_name(&path), path, terminals }).collect()
}

/// 每個終端機的位置；同一個資料夾只判定一次。
fn located(terminals: &[Terminal]) -> Vec<(&Terminal, Place)> {
    let mut known: HashMap<&str, Place> = HashMap::new();
    terminals
        .iter()
        .map(|terminal| {
            let folder = terminal.folder();
            let place = known.entry(folder).or_insert_with(|| locate(Path::new(folder)));
            (terminal, place.clone())
        })
        .collect()
}

/// 一個資料夾的位置。在 worktree 裡時，兩個欄位都換成主資料夾的。
#[derive(Debug, Clone)]
struct Place {
    folder: PathBuf,
    /// 所在的 git 專案；不在任何 git 專案裡時是 `None`。
    repo: Option<PathBuf>,
}

fn locate(folder: &Path) -> Place {
    let folder = real(folder);
    let Some(top) = folder.ancestors().find(|dir| dir.join(".git").exists()) else {
        return Place { folder, repo: None };
    };
    match main_folder(top) {
        Some(main) => {
            let inside = folder.strip_prefix(top).expect("top 是 folder 的上層");
            let mapped = if inside.as_os_str().is_empty() { main.clone() } else { main.join(inside) };
            Place { folder: mapped, repo: Some(main) }
        }
        None => Place { repo: Some(top.to_path_buf()), folder },
    }
}

/// worktree 的主資料夾；`top` 不是 worktree 時是 `None`。worktree 的 `.git` 是檔案，指到的
/// 資料夾裡有 `commondir`；submodule 的 `.git` 也是檔案，但沒有 `commondir`。
fn main_folder(top: &Path) -> Option<PathBuf> {
    let pointer = fs::read_to_string(top.join(".git")).ok()?;
    let git_dir = top.join(pointer.strip_prefix("gitdir:")?.trim());
    let common = fs::read_to_string(git_dir.join("commondir")).ok()?;
    let common = real(&git_dir.join(common.trim()));
    // bare repo 的 worktree 沒有主資料夾，把它自己當成專案。
    (common.file_name()? == ".git").then(|| common.parent().map(Path::to_path_buf))?
}

/// 解析連結後的真實路徑；資料夾不存在時原樣傳回。
fn real(path: &Path) -> PathBuf {
    let Ok(resolved) = fs::canonicalize(path) else { return path.to_path_buf() };
    // Windows 的結果帶 `\\?\` 前綴，和使用者看到、選到的寫法不同。
    #[cfg(windows)]
    if let Some(plain) = resolved.to_str().and_then(|p| p.strip_prefix(r"\\?\")).filter(|p| !p.starts_with("UNC")) {
        return PathBuf::from(plain);
    }
    resolved
}

/// 同一個資料夾裡、檔名後面多一段的檔案。
fn beside(file: &Path, suffix: &str) -> PathBuf {
    let mut name = file.as_os_str().to_owned();
    name.push(suffix);
    PathBuf::from(name)
}

fn folder_name(path: &Path) -> String {
    path.file_name().unwrap_or(path.as_os_str()).to_string_lossy().into_owned()
}

/// 左欄顯示的名稱。留在這裡組好：只有兩個資料夾名稱與括號，沒有要翻譯的字。
fn name_among(listed: &[PathBuf], path: &Path) -> String {
    let name = folder_name(path);
    let shared = listed.iter().filter(|other| folder_name(other) == name).count() > 1;
    match path.parent().filter(|_| shared) {
        Some(above) => format!("{name}（{}）", folder_name(above)),
        None => name,
    }
}

#[cfg(test)]
mod tests;
