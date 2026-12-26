//! 左欄的專案：清單、每個終端機屬於哪一個，以及還沒加入、可以加入的專案。
//! 歸屬只讀檔案、不執行 git：每次重讀都要對每個終端機判定一次。

use std::collections::{BTreeSet, HashMap};
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use speclink_core::workspace::{is_spec_folder, DEFAULT_SPEC_DIR};

use crate::branches::Branch;
use crate::close::children;
use crate::hc::Terminal;
use crate::launch::{project_label, PROJECT};
use crate::rows::{self, Agent, Row, Work};
use crate::saved::Saved;

/// 左欄的一組。
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Project {
    pub path: PathBuf,
    /// 給人看的路徑，寫法見 `short_path`。要知道家目錄，這個檔案裡一律先空著。
    #[serde(rename = "shortPath")]
    pub short_path: String,
    /// 資料夾名稱；和別的專案同名時，後面加上層資料夾的名稱。
    pub name: String,
    /// 資料夾不見了。
    pub missing: bool,
    /// 主資料夾目前的分支；不知道時是 null。在另一條執行緒讀，這個檔案裡一律先當成不知道。
    pub branch: Option<Branch>,
    pub rows: Vec<Row>,
    /// 有剛關掉、可以重新打開的 agent。和分支一樣，這個檔案裡先當成沒有。
    pub reopens: bool,
}

/// 「加入專案」裡可以勾選的一項。
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Found {
    pub path: PathBuf,
    /// 給人看的路徑，和 `Project` 的一樣先空著。
    #[serde(rename = "shortPath")]
    pub short_path: String,
    pub name: String,
    /// 裡面有幾個終端機，包括 agent 的。
    pub terminals: usize,
    /// 其中有幾個是 agent。
    pub agents: usize,
    /// 已經有 Speclink。
    pub speclink: bool,
    /// 在 Speclink Desktop 開過。
    pub desktop: bool,
}

/// 還在執行、不屬於清單上任何專案的終端機。
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Unlisted {
    pub address: String,
    /// 它現在的資料夾。
    #[serde(skip)]
    pub path: PathBuf,
    /// 給人看的路徑，家目錄寫成 `~`。
    pub folder: String,
}

impl Unlisted {
    /// 給人看的路徑由 `Herd::show` 填上。
    fn new(address: String, folder: &str) -> Unlisted {
        Unlisted { address, path: PathBuf::from(folder), folder: String::new() }
    }
}

/// Speclink Desktop 開過、現在還在的一個專案。
#[derive(Debug, Clone, PartialEq)]
pub struct Opened {
    path: PathBuf,
    speclink: bool,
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

/// 移出清單的結果。
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Removed {
    /// 它在清單上原本的位置，放回來時用。
    pub index: usize,
}

/// `projects.json` 的內容。
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
struct Listed {
    projects: Vec<Entry>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Entry {
    path: PathBuf,
    /// 使用者對啟用 Speclink 選過什麼，目前只有 `later`。以文字保存：較新的版本多了一種時仍讀得懂清單。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    speclink: Option<String>,
}

/// 先不用 Speclink。
const LATER: &str = "later";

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
    saved: Saved<Listed>,
    /// 這次執行期間移出的，連同它的設定；只有這些可以放回來。
    removed: Vec<Entry>,
}

impl ProjectList {
    /// 讀出保存的清單。內容讀不懂時改名成 `projects.json.bak`，以空清單開始。
    pub fn open(file: PathBuf) -> (Self, Option<Notice>) {
        let (saved, kept) = Saved::open(file, "error.projectsUnreadable");
        (ProjectList { saved, removed: Vec::new() }, kept.map(|backup| Notice::ProjectsReset { backup }))
    }

    /// 移出清單，回傳它原本的位置。只改清單，不碰專案的檔案。
    pub fn remove(&mut self, path: &Path) -> Result<usize, String> {
        let find = |listed: &Listed| {
            let index = listed.projects.iter().position(|project| project.path == path)?;
            Some((index, listed.projects[index].clone()))
        };
        // 另一個 app 可能先移出了它，那時用這裡記得的。
        let known = find(self.saved.content());
        let (index, entry) = self.saved.change(|listed| {
            let found = find(listed).or(known).ok_or("error.notFolder")?;
            listed.projects.retain(|project| project.path != path);
            Ok(found)
        })?;
        self.removed.retain(|removed| removed.path != path);
        self.removed.push(entry);
        Ok(index)
    }

    /// 把移出的專案放回 `index`，清單變短時放到最後。已經在清單上時不重複加入；資料夾不見了也放得回來。
    pub fn restore(&mut self, path: &Path, index: usize) -> Result<(), String> {
        let entry = self.removed.iter().find(|removed| removed.path == path).ok_or("error.notOffered")?.clone();
        self.saved.change(|listed| {
            if !listed.projects.iter().any(|project| real(&project.path) == real(path)) {
                listed.projects.insert(index.min(listed.projects.len()), entry);
            }
            Ok(())
        })
    }

    /// 使用者選過先不用 Speclink。
    pub fn later(&self, path: &Path) -> bool {
        let project = self.saved.content().projects.iter().find(|project| project.path == path);
        project.is_some_and(|project| project.speclink.as_deref() == Some(LATER))
    }

    /// 記下先不用 Speclink。
    pub fn put_off(&mut self, path: &Path) -> Result<(), String> {
        self.saved.change(|listed| {
            let project = listed.projects.iter_mut().find(|project| project.path == path);
            project.ok_or("error.notFolder")?.speclink = Some(LATER.to_string());
            Ok(())
        })
    }

    pub fn paths(&self) -> Vec<PathBuf> {
        self.saved.content().projects.iter().map(|project| project.path.clone()).collect()
    }

    pub fn add(&mut self, folder: &Path) -> Result<Added, String> {
        let path = project_at(folder).ok_or("error.notFolder")?;
        self.saved.change(|listed| {
            if listed.projects.iter().any(|project| real(&project.path) == path) {
                return Ok(Added { outcome: AddOutcome::AlreadyListed, path });
            }
            listed.projects.push(Entry { path: path.clone(), speclink: None });
            Ok(Added { outcome: AddOutcome::Added, path })
        })
    }
}

/// 給人看的路徑：家目錄寫成 `~`。Windows 沒有這個寫法，照原樣。
pub(crate) fn short_path(path: &Path, home: Option<&Path>) -> String {
    let inside = home.filter(|_| !cfg!(windows)).and_then(|home| path.strip_prefix(home).ok());
    let short: PathBuf = match inside {
        Some(rest) => Path::new("~").iter().chain(rest).collect(),
        None => path.to_path_buf(),
    };
    short.display().to_string()
}

/// 還沒讀任何檔案時的各個專案：只有路徑與名稱。
pub fn unread(listed: &[PathBuf]) -> Vec<Project> {
    let project = |path: &PathBuf| Project {
        path: path.clone(),
        short_path: String::new(),
        name: name_among(listed, path),
        missing: false,
        branch: None,
        rows: Vec::new(),
        reopens: false,
    };
    listed.iter().map(project).collect()
}

/// 拿掉已經不在清單上的專案，不讀檔。它的終端機歸到清單上包住它的專案，取路徑最長的；沒有時才不屬於任何專案。
/// 離開資料夾的那些不在被拿掉的資料夾裡，外層的專案也包不住，一律不屬於任何專案。
pub fn keep_listed(
    projects: Vec<Project>,
    mut unlisted: Vec<Unlisted>,
    listed: &[PathBuf],
) -> (Vec<Project>, Vec<Unlisted>) {
    let (mut kept, removed): (Vec<_>, Vec<_>) =
        projects.into_iter().partition(|project| listed.contains(&project.path));
    for inner in removed {
        let around = kept.iter_mut().filter(|project| inner.path.starts_with(&project.path));
        let mut left = inner.rows;
        if let Some(outer) = around.max_by_key(|project| project.path.components().count()) {
            let (away, inside) = left.into_iter().partition(|row| row.away);
            left = away;
            outer.rows.extend::<Vec<_>>(inside);
            rows::sort(&mut outer.rows);
        }
        unlisted.extend(left.into_iter().map(|row| Unlisted::new(row.address, &row.folder)));
    }
    sort_unlisted(&mut unlisted);
    (kept, unlisted)
}

/// 依編號排列，`t9` 在 `t10` 之前。
fn sort_unlisted(unlisted: &mut [Unlisted]) {
    unlisted.sort_by(|a, b| (a.address.len(), &a.address).cmp(&(b.address.len(), &b.address)));
}

/// 左欄的各個專案、還可以加入的專案，以及不屬於任何專案的終端機。會讀每個資料夾的檔案，呼叫時不要鎖著狀態。
pub fn arrange(
    listed: &[PathBuf],
    terminals: &[Terminal],
    opened: &[Opened],
    home: Option<&Path>,
) -> (Vec<Project>, Vec<Found>, Vec<Unlisted>) {
    let located = located(terminals);
    let (projects, unlisted) = assign(listed, &located);
    (projects, found(listed, &located, opened, home), unlisted)
}

/// 終端機屬於清單上的哪一個專案。
#[derive(Clone, Copy)]
struct Owner {
    index: usize,
    /// 它現在的資料夾不在這個專案裡。
    away: bool,
}

/// 這個位置屬於第幾個專案：以完整的路徑片段比較，好幾個都包含時取最長的。`roots` 是各專案的真實路徑。
fn innermost(roots: &[PathBuf], folder: &Path) -> Option<usize> {
    let around = (0..roots.len()).filter(|&index| folder.starts_with(&roots[index]));
    around.max_by_key(|&index| roots[index].components().count())
}

/// 每個終端機屬於哪個專案：先看資料夾，再看標籤，最後跟著開它的那一個。
fn owners(listed: &[PathBuf], located: &[(&Terminal, Place)]) -> Vec<Option<Owner>> {
    let roots: Vec<PathBuf> = listed.iter().map(|path| real(path)).collect();
    let inside = |place: &Place| innermost(&roots, &place.folder);
    let by_folder: HashMap<&str, usize> =
        located.iter().filter_map(|(terminal, place)| Some((terminal.address.as_str(), inside(place)?))).collect();
    // 終端機裡的程式也能改標籤：只和清單上的字串比對，不拿去讀檔案。
    let labels: Vec<String> = listed.iter().map(|path| project_label(path)).collect();
    let all = by_address(located.iter().map(|(terminal, _)| *terminal));
    // 這一個自己說得出屬於哪裡時是 `Some`，不必再往上找。標籤上的專案不在清單上時也算說了：都不是。
    // 往上找的話會跟著開它的那一個跑掉，移出清單的專案放回來之後就回不去。
    let says = |one: &Terminal| {
        let folder = by_folder.get(one.address.as_str()).map(|&index| Some(index));
        let label = one.labels.get(PROJECT).filter(|label| !label.is_empty());
        let label = label.map(|label| labels.iter().position(|path| path == label));
        // 問不到現在的資料夾時，看的是開啟時的那一個，它可能早就離開了：標籤說的才算，也才不會被改成那裡。
        if one.current_folder().is_some() { folder.or(label) } else { label.or(folder) }
    };
    let owner = |terminal: &Terminal| {
        let index = lineage(terminal, &all).find_map(says)??;
        Some(Owner { index, away: by_folder.get(terminal.address.as_str()) != Some(&index) })
    };
    located.iter().map(|(terminal, _)| owner(terminal)).collect()
}

/// 以編號找終端機。
pub(crate) fn by_address<'a>(terminals: impl IntoIterator<Item = &'a Terminal>) -> HashMap<&'a str, &'a Terminal> {
    terminals.into_iter().map(|terminal| (terminal.address.as_str(), terminal)).collect()
}

/// 它自己，接著是開它的、再往上。`parent` 是外部資料，可能指成一圈，所以最多走過每一個一次。
pub(crate) fn lineage<'a>(
    terminal: &'a Terminal,
    all: &'a HashMap<&'a str, &'a Terminal>,
) -> impl Iterator<Item = &'a Terminal> {
    let opener = |one: &&Terminal| all.get(one.parent.as_deref()?).copied();
    std::iter::successors(Some(terminal), opener).take(all.len())
}

/// 把終端機分到清單上的各個專案；第二個值是剩下的。
fn assign(listed: &[PathBuf], located: &[(&Terminal, Place)]) -> (Vec<Project>, Vec<Unlisted>) {
    let (mut projects, mut unlisted) = (unread(listed), Vec::new());
    for project in &mut projects {
        project.missing = !project.path.is_dir();
    }
    let all: Vec<&Terminal> = located.iter().map(|(terminal, _)| *terminal).collect();
    for ((terminal, place), owner) in located.iter().zip(owners(listed, located)) {
        let Some(Owner { index, away }) = owner else {
            unlisted.push(Unlisted::new(terminal.address.clone(), terminal.folder()));
            continue;
        };
        let row = rows::row(terminal);
        // 標籤說的是它現在那個資料夾裡的變更，不是這個專案的，即使同名。
        let work = if away { Work::default() } else { row.work };
        projects[index].rows.push(Row {
            children: children(&all, &terminal.address),
            in_worktree: place.in_worktree,
            away,
            labelled: work.clone(),
            work,
            ..row
        });
    }
    for project in &mut projects {
        rows::sort(&mut project.rows);
    }
    sort_unlisted(&mut unlisted);
    (projects, unlisted)
}

/// 還沒加入清單的專案，不含家目錄本身：有終端機在裡面的在前，其他的照 `opened` 的順序。
fn found(listed: &[PathBuf], located: &[(&Terminal, Place)], opened: &[Opened], home: Option<&Path>) -> Vec<Found> {
    let skipped: Vec<PathBuf> = listed.iter().map(PathBuf::as_path).chain(home).map(real).collect();
    let repos: BTreeSet<&PathBuf> = located.iter().filter_map(|(_, place)| place.repo.as_ref()).collect();
    let others = opened.iter().map(|one| &one.path).filter(|path| !repos.contains(path));
    let item = |path: &PathBuf| {
        let inside = located.iter().filter(|(_, place)| place.folder.starts_with(path));
        let desktop = opened.iter().find(|one| one.path == *path);
        Found {
            short_path: String::new(),
            name: folder_name(path),
            terminals: inside.clone().count(),
            agents: inside.filter(|(terminal, _)| rows::row(terminal).agent != Agent::Terminal).count(),
            speclink: desktop.map_or_else(|| has_speclink(path), |one| one.speclink),
            desktop: desktop.is_some(),
            path: path.clone(),
        }
    };
    let (mut busy, idle): (Vec<_>, Vec<_>) = repos
        .iter()
        .copied()
        .chain(others)
        .filter(|path| !skipped.contains(path))
        .map(item)
        .partition(|one| one.terminals > 0);
    busy.sort_by(|a, b| a.path.cmp(&b.path));
    busy.extend(idle);
    busy
}

/// Speclink Desktop 開過的資料夾裡，現在還在的專案；`folders` 最近的在前。會讀檔。
pub fn opened(folders: &[PathBuf]) -> Vec<Opened> {
    let mut opened: Vec<Opened> = Vec::new();
    for path in folders.iter().filter_map(|folder| project_at(folder)) {
        if !opened.iter().any(|one| one.path == path) {
            opened.push(Opened { speclink: has_speclink(&path), path });
        }
    }
    opened
}

/// 把這個資料夾當成專案時的路徑：在 worktree 裡時是主資料夾的。不是資料夾時是 `None`。
fn project_at(folder: &Path) -> Option<PathBuf> {
    if !folder.is_absolute() || !folder.is_dir() {
        return None;
    }
    let place = locate(folder);
    // 這個子資料夾只在 worktree 的分支上有時，主資料夾裡沒有對應的位置。
    Some(match place.repo {
        Some(repo) if !place.folder.is_dir() => repo,
        _ => place.folder,
    })
}

fn has_speclink(project: &Path) -> bool {
    project.join(".speclink.yaml").is_file() || is_spec_folder(&project.join(DEFAULT_SPEC_DIR))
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

/// 一個資料夾的位置。在 worktree 裡時，兩個路徑都換成主資料夾的。
#[derive(Debug, Clone)]
struct Place {
    folder: PathBuf,
    /// 所在的 git 專案；不在任何 git 專案裡時是 `None`。
    repo: Option<PathBuf>,
    in_worktree: bool,
}

fn locate(folder: &Path) -> Place {
    let folder = real(folder);
    let Some(top) = folder.ancestors().find(|dir| dir.join(".git").exists()) else {
        return Place { folder, repo: None, in_worktree: false };
    };
    match main_folder(top) {
        Some(main) => {
            let inside = folder.strip_prefix(top).expect("top 是 folder 的上層");
            let mapped = if inside.as_os_str().is_empty() { main.clone() } else { main.join(inside) };
            Place { folder: mapped, repo: Some(main), in_worktree: true }
        }
        None => Place { repo: Some(top.to_path_buf()), folder, in_worktree: false },
    }
}

/// 這個資料夾屬於清單上的 `project`；在 worktree 裡時看它在主資料夾裡的位置。
/// 和 [`owners`] 用同一個判斷：在裡層的另一個專案裡時，屬於裡層的那一個。
pub(crate) fn is_in(listed: &[PathBuf], project: &Path, folder: &Path) -> bool {
    let roots: Vec<PathBuf> = listed.iter().map(|path| real(path)).collect();
    innermost(&roots, &locate(folder).folder).is_some_and(|index| listed[index] == project)
}

/// `folder` 所在的那一份 `project`：在它的 worktree 裡時是 worktree 裡對應的資料夾，其他時候是專案本身。
pub(crate) fn copy_of(project: &Path, folder: &Path) -> PathBuf {
    let depth = locate(folder).folder.strip_prefix(project).ok().map(|inside| inside.components().count());
    depth.and_then(|depth| real(folder).ancestors().nth(depth).map(Path::to_path_buf)).unwrap_or_else(|| project.into())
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
pub(crate) fn real(path: &Path) -> PathBuf {
    let Ok(resolved) = fs::canonicalize(path) else { return path.to_path_buf() };
    // Windows 的結果帶 `\\?\` 前綴，和使用者看到、選到的寫法不同。
    #[cfg(windows)]
    if let Some(plain) = resolved.to_str().and_then(|p| p.strip_prefix(r"\\?\")).filter(|p| !p.starts_with("UNC")) {
        return PathBuf::from(plain);
    }
    resolved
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

/// Finder 把這個資料夾顯示成一個檔案，例如 `.app`；裝了 Xcode 時也有 `.xcodeproj`。
#[cfg(target_os = "macos")]
pub fn is_package(folder: &Path) -> bool {
    use objc2::rc::autoreleasepool;
    use objc2_foundation::{NSNumber, NSString, NSURLIsPackageKey, NSURL};

    let Some(folder) = folder.to_str() else { return false };
    autoreleasepool(|_| {
        let mut value = None;
        // SAFETY: 這個鍵的值依 Apple 的文件是 NSNumber；取出時仍再檢查一次型別。
        let read = unsafe {
            NSURL::fileURLWithPath(&NSString::from_str(folder)).getResourceValue_forKey_error(&mut value, NSURLIsPackageKey)
        };
        read.is_ok() && value.and_then(|value| value.downcast::<NSNumber>().ok()).is_some_and(|value| value.boolValue())
    })
}

#[cfg(not(target_os = "macos"))]
pub fn is_package(_: &Path) -> bool {
    false
}

#[cfg(test)]
mod tests;
