//! Speclink Herd 的邏輯：和 herdr-core（`hc`）的連線、專案清單，以及左欄每一列的內容。
//! 不依賴 Tauri；視窗、選擇器與打開資料夾在 `apps/herd/src-tauri`。

pub mod agents;
pub mod guide;
pub mod hc;
pub mod link;
mod programs;
pub mod projects;
pub mod rows;
mod saved;
pub mod settings;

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
    /// 還沒讀完各專案的檔案：不知道專案裡有哪些 agent，資料夾在不在也還沒看。
    pub reading: bool,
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
            hc_dirs: programs::search_dirs(std::env::var_os("PATH").as_deref(), home.as_deref()),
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
    /// 和 `data` 分開鎖：改清單要讀寫檔案，讀目前內容的動作不必等它。
    list: Mutex<ProjectList>,
    data: Mutex<Data>,
    /// 有內容可以給前端了。
    known: Condvar,
    on_change: Box<dyn Fn(&State) + Send + Sync>,
}

struct Data {
    /// 每次變化加一，用來發現重算期間又變了。
    changes: u64,
    /// 清單上的專案。
    listed: Vec<PathBuf>,
    notice: Option<Notice>,
    /// 第一次連線還沒有結果時是 `None`。
    connection: Option<Connection>,
    terminals: Vec<Terminal>,
    /// 使用者最後一次在選擇器選到的資料夾。
    picked: Option<PathBuf>,
    /// 最後一次送給前端的內容。
    shown: Option<State>,
}

impl Data {
    /// 不讀檔就知道的內容：第一次先列出清單上的專案，之後先拿掉已經移出的專案。
    fn without_reading(&self, connection: &Connection) -> State {
        let Some(mut state) = self.shown.clone() else {
            return State {
                connection: connection.clone(),
                projects: projects::unread(&self.listed),
                found: Vec::new(),
                notice: self.notice.clone(),
                reading: true,
            };
        };
        state.projects = projects::keep_listed(state.projects, &self.listed);
        state
    }
}

impl Herd {
    /// 讀出專案清單並開始連線。內容有變化時呼叫 `on_change`，它不能再呼叫 `Herd` 的方法。
    pub fn open(config: Config, on_change: impl Fn(&State) + Send + Sync + 'static) -> Self {
        let (list, notice) = ProjectList::open(config.projects_file);
        let data = Data {
            changes: 0,
            listed: list.paths(),
            notice,
            connection: None,
            terminals: Vec::new(),
            picked: None,
            shown: None,
        };
        let herd = Herd(Arc::new(Inner {
            home: config.home,
            target: config.target,
            list: Mutex::new(list),
            data: Mutex::new(data),
            known: Condvar::new(),
            on_change: Box::new(on_change),
        }));
        let follower = herd.clone();
        link::start(herd.0.target.clone(), move |connection, terminals| {
            follower.update(|data| {
                data.connection = Some(connection);
                data.terminals = terminals;
            });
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
        let offered = {
            let data = self.data();
            let found = data.shown.as_ref().is_some_and(|state| state.found.iter().any(|found| found.path == path));
            found || data.picked.as_deref() == Some(path)
        };
        if !offered {
            return Err("error.notOffered".to_string());
        }
        self.change_list(|list| list.add(path))
    }

    pub fn remove_project(&self, path: &Path) -> Result<(), String> {
        self.change_list(|list| list.remove(path))
    }

    fn change_list<T>(&self, change: impl FnOnce(&mut ProjectList) -> Result<T, String>) -> Result<T, String> {
        let mut list = self.0.list.lock().unwrap();
        let done = change(&mut list)?;
        self.update(move |data| {
            data.listed = list.paths();
            drop(list); // 重算可能要等很久，不讓下一次改清單跟著等
        });
        Ok(done)
    }

    /// 可以在 Finder 打開的資料夾：只限清單上的專案。
    pub fn folder_to_open(&self, path: &Path) -> Result<PathBuf, String> {
        let listed = self.data().listed.iter().any(|listed| listed == path);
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

    /// 套用一次變化，先送出不讀檔就知道的內容，再重算整份。
    fn update(&self, change: impl FnOnce(&mut Data)) {
        let mut data = self.data();
        change(&mut data);
        data.changes += 1;
        loop {
            let Some(connection) = data.connection.clone() else { return };
            let known = data.without_reading(&connection);
            self.show(&mut data, known);
            let (changes, listed, terminals) = (data.changes, data.listed.clone(), data.terminals.clone());
            let notice = data.notice.clone();
            drop(data);
            // 專案可能在斷線的網路磁碟上，讀檔會卡住：不鎖著讀，其他動作才不會跟著等。
            let (projects, found) = projects::arrange(&listed, &terminals, self.0.home.as_deref());
            data = self.data();
            // 這段期間又有變化時，用新的內容重算。
            if data.changes == changes {
                self.show(&mut data, State { connection, projects, found, notice, reading: false });
                return;
            }
        }
    }

    /// 和上次不同才送出。鎖著送，前端收到的順序才和變化的順序相同。
    fn show(&self, data: &mut Data, state: State) {
        if data.shown.as_ref() != Some(&state) {
            (self.0.on_change)(&state);
            data.shown = Some(state);
            self.0.known.notify_all();
        }
    }
}

#[cfg(all(test, unix))]
mod tests;
