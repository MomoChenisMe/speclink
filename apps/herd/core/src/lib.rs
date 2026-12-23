//! Speclink Herd 的邏輯：和 herdr-core（`hc`）的連線、專案清單，以及左欄每一列的內容。
//! 不依賴 Tauri；視窗、選擇器與打開資料夾在 `apps/herd/src-tauri`。

pub mod hc;
pub mod link;
pub mod projects;
pub mod rows;

use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};

use serde::Serialize;

use hc::Terminal;
use link::{Connection, Target, Timing};
use projects::{Added, Found, Notice, Project, ProjectList};

/// 前端畫面需要的全部內容，每次有變化就整份送出。
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct State {
    pub connection: Connection,
    pub projects: Vec<Project>,
    pub found: Vec<Found>,
    pub notice: Option<Notice>,
}

pub struct Config {
    /// 保存專案清單的檔案。
    pub projects_file: PathBuf,
    pub home: Option<PathBuf>,
    pub target: Target,
}

impl Config {
    /// 依目前的環境變數決定連到哪一個核心、到哪裡找 `hc`。
    pub fn from_env(settings: &Path, home: Option<PathBuf>) -> Self {
        let target = Target {
            socket: hc::socket_path(|key| std::env::var(key).ok(), home.as_deref()),
            hc_dirs: link::hc_dirs(std::env::var_os("PATH").as_deref(), home.as_deref()),
            timing: Timing::default(),
        };
        Config { projects_file: settings.join("projects.json"), home, target }
    }
}

/// app 的整體狀態。複製的是同一份的把手。
#[derive(Clone)]
pub struct Herd(Arc<Inner>);

struct Inner {
    home: Option<PathBuf>,
    target: Target,
    data: Mutex<Data>,
    /// 第一次連線有結果了。
    known: Condvar,
    on_change: Box<dyn Fn(&State) + Send + Sync>,
}

struct Data {
    list: ProjectList,
    notice: Option<Notice>,
    /// 第一次連線還沒有結果時是 `None`。
    connection: Option<Connection>,
    terminals: Vec<Terminal>,
    /// 使用者最後一次在選擇器選到的資料夾。
    picked: Option<PathBuf>,
    /// 最後一次送給前端的內容。
    shown: Option<State>,
}

impl Herd {
    /// 讀出專案清單並開始連線。內容有變化時呼叫 `on_change`，它不能再呼叫 `Herd` 的方法。
    pub fn open(config: Config, on_change: impl Fn(&State) + Send + Sync + 'static) -> Self {
        let (list, notice) = ProjectList::open(config.projects_file);
        let data = Data { list, notice, connection: None, terminals: Vec::new(), picked: None, shown: None };
        let herd = Herd(Arc::new(Inner {
            home: config.home,
            target: config.target,
            data: Mutex::new(data),
            known: Condvar::new(),
            on_change: Box::new(on_change),
        }));
        let follower = herd.clone();
        link::start(herd.0.target.clone(), move |connection, terminals| {
            let mut data = follower.data();
            data.connection = Some(connection);
            data.terminals = terminals;
            follower.refresh(&mut data);
            follower.0.known.notify_all();
        });
        herd
    }

    /// 目前的內容。剛打開、還不知道連不連得上時，等到有結果才回傳。
    pub fn state(&self) -> State {
        let mut data = self.data();
        loop {
            if let Some(state) = &data.shown {
                return state.clone();
            }
            data = self.0.known.wait(data).unwrap();
        }
    }

    /// 記下選擇器的結果，讓那個資料夾可以加入清單。
    pub fn picked(&self, folder: Option<&Path>) {
        self.data().picked = folder.map(Path::to_path_buf);
    }

    /// 加入專案。只接受 app 找到的專案，或使用者剛在選擇器選到的資料夾。
    pub fn add_project(&self, path: &Path) -> Result<Added, String> {
        let mut data = self.data();
        let found = data.shown.as_ref().is_some_and(|state| state.found.iter().any(|found| found.path == path));
        if !found && data.picked.as_deref() != Some(path) {
            return Err("error.notOffered".to_string());
        }
        let added = data.list.add(path)?;
        self.refresh(&mut data);
        Ok(added)
    }

    pub fn remove_project(&self, path: &Path) -> Result<(), String> {
        let mut data = self.data();
        data.list.remove(path)?;
        self.refresh(&mut data);
        Ok(())
    }

    /// 可以在 Finder 打開的資料夾：只限清單上的專案。
    pub fn folder_to_open(&self, path: &Path) -> Result<PathBuf, String> {
        let listed = self.data().list.paths().iter().any(|listed| listed == path);
        if listed && path.is_dir() { Ok(path.to_path_buf()) } else { Err("error.notFolder".to_string()) }
    }

    /// 終端機目前畫面的最後幾行。
    pub fn last_lines(&self, address: &str) -> Result<String, String> {
        if !self.data().terminals.iter().any(|terminal| terminal.address == address) {
            return Err("error.terminalGone".to_string());
        }
        link::last_lines(&self.0.target, address)
    }

    /// 啟動已停止的核心；連上之後由背景的連線更新內容。
    pub fn start_core(&self) -> Result<(), String> {
        link::start_core(&self.0.target)
    }

    fn data(&self) -> MutexGuard<'_, Data> {
        self.0.data.lock().unwrap()
    }

    /// 重算整份內容，和上次不同才送出。鎖著送，前端收到的順序才和變化的順序相同。
    fn refresh(&self, data: &mut Data) {
        let Some(connection) = data.connection.clone() else { return };
        let listed = data.list.paths();
        let state = State {
            connection,
            projects: projects::assign(listed, &data.terminals),
            found: projects::found(listed, &data.terminals, self.0.home.as_deref()),
            notice: data.notice.clone(),
        };
        if data.shown.as_ref() != Some(&state) {
            (self.0.on_change)(&state);
            data.shown = Some(state);
        }
    }
}

#[cfg(all(test, unix))]
mod tests;
