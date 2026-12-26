//! Speclink Herd 的邏輯：和 herdr-core（`hc`）的連線、專案清單，以及左欄每一列的內容。
//! 不依賴 Tauri；視窗、選擇器與打開資料夾在 `apps/herd/src-tauri`。

pub mod agents;
pub mod alerts;
pub mod board;
pub mod branches;
pub mod checks;
pub mod close;
pub mod desktop_projects;
pub mod detail;
pub mod enable;
pub mod flockbell;
pub mod guide;
pub mod hc;
mod labels;
pub mod launch;
pub mod lead_skill;
pub mod library;
pub mod link;
pub mod models;
mod programs;
pub mod project_settings;
pub mod projects;
pub mod reopen;
pub mod rows;
mod saved;
mod screen;
pub mod search;
pub mod settings;
pub mod skills;
pub mod stream;
pub mod tools;
pub mod updates;
pub mod work;

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::thread;

use serde::Serialize;

use agents::Finder;
use board::Watching;
use branches::Branch;
use checks::PassedFile;
use flockbell::{Document, OfferedStep};
use hc::Terminal;
use link::{Connection, ConnectionState, Interrupted, SendError, Target, Timing};
use projects::{Added, Found, Notice, Opened, Project, ProjectList, Removed, Unlisted};
use reopen::Last;
use rows::{Agent, RowState};
use search::ParsedSpecs;
use settings::SettingsFile;
use stream::{End, Event, Request, Size, Stream};

/// 前端畫面需要的全部內容，每次有變化就整份送出。
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct State {
    pub connection: Connection,
    pub projects: Vec<Project>,
    pub found: Vec<Found>,
    /// 還在執行、不屬於清單上任何專案的，依編號排列：找不到要看的終端機時，才分得出是不是已經結束。
    pub unlisted: Vec<Unlisted>,
    pub notice: Option<Notice>,
    /// 還沒讀完各專案的檔案：不知道專案裡有哪些 agent，資料夾在不在也還沒看。
    pub reading: bool,
}

pub struct Config {
    /// 保存專案清單的檔案。
    pub projects_file: PathBuf,
    /// 記住今天通過了哪些手動任務的檔案。
    pub checks_file: PathBuf,
    /// Speclink Desktop 寫出最近開啟的專案的檔案。
    pub desktop_file: PathBuf,
    pub home: Option<PathBuf>,
    pub target: Target,
    pub agents: Finder,
    pub settings: SettingsFile,
}

impl Config {
    /// 依目前的環境變數決定連到哪一個核心、到哪裡找 `hc`。
    pub fn from_env(folder: &Path, home: Option<PathBuf>, agents: Finder, settings: SettingsFile) -> Self {
        let target = Target {
            socket: hc::socket_path(|key| std::env::var(key).ok(), home.as_deref()),
            hc_dirs: programs::search_dirs(std::env::var_os("PATH").as_deref(), home.as_deref()),
            timing: Timing::default(),
        };
        let file = |name: &str| folder.join(name);
        Config {
            projects_file: file("projects.json"),
            checks_file: file("checks.json"),
            desktop_file: desktop_projects::file_beside(folder),
            home,
            target,
            agents,
            settings,
        }
    }
}

/// 專案頁的一格裡，終端機目前的畫面。
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct CardLines {
    pub address: String,
    /// 目前畫面最後幾行有文字的；讀不到時是 null。
    pub lines: Option<Vec<String>>,
}

/// app 的整體狀態。複製的是同一份的把手。
#[derive(Clone)]
pub struct Herd(Arc<Inner>);

struct Inner {
    home: Option<PathBuf>,
    target: Target,
    agents: Finder,
    settings: SettingsFile,
    /// 和 `data` 分開鎖：改清單要讀寫檔案，讀目前內容的動作不必等它。
    list: Mutex<ProjectList>,
    data: Mutex<Data>,
    /// 給前端的內容變了，包含第一次有內容可以給。
    known: Condvar,
    views: Mutex<Views>,
    watching: Watching,
    /// 寫給 flockbell 的內容。
    document: Mutex<Document>,
    /// 今天通過的手動任務。
    passed: PassedFile,
    parsed_specs: ParsedSpecs,
    on_change: Box<dyn Fn(&State) + Send + Sync>,
}

/// 開著的終端機畫面，以代號區分；同一個終端機可以有好幾個。
#[derive(Default)]
struct Views {
    last: u32,
    open: HashMap<u32, (String, Arc<Stream>)>,
}

struct Data {
    /// 每次變化加一，用來發現重算期間又變了。
    changes: u64,
    /// 左欄是照第幾次變化讀完檔案算出來的；和 `changes` 不同時，左欄可能是不讀檔先送出的那一份。
    settled: u64,
    /// 清單上的專案。
    listed: Vec<PathBuf>,
    notice: Option<Notice>,
    /// 第一次連線還沒有結果時是 `None`。
    connection: Option<Connection>,
    terminals: Vec<Terminal>,
    /// 各專案的分支，由另一條執行緒讀。
    branches: HashMap<PathBuf, Option<Branch>>,
    /// Speclink Desktop 開過、現在還在的專案，也由另一條執行緒讀。
    opened: Vec<Opened>,
    /// 使用者最後一次在選擇器選到的資料夾。
    picked: Option<PathBuf>,
    /// 使用者最後一次拖進來的檔案與資料夾。
    dropped: Vec<PathBuf>,
    /// 每個專案最後關掉、還打得開的 agent。
    last: HashMap<PathBuf, Last>,
    /// 網址要切換到的 agent，等前端來拿。
    asked: Option<String>,
    /// 各專案的卡片上現在的下一步，由前端給。
    steps: HashMap<PathBuf, Vec<OfferedStep>>,
    /// 給 flockbell 的進度要重算。
    recount: bool,
    /// 各專案還有刀沒轉出的討論，由監看專案的那條執行緒讀；沒有在讀的專案是上一次讀到的。
    with_cuts_left: BTreeMap<PathBuf, BTreeSet<String>>,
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
                unlisted: Vec::new(),
                notice: self.notice.clone(),
                reading: true,
            };
        };
        (state.projects, state.unlisted) = projects::keep_listed(state.projects, state.unlisted, &self.listed);
        state
    }

    /// 重新打開的已經出現在清單上，就不再是「剛關掉的」。
    fn forget_reopened(&mut self) {
        let Data { last, terminals, .. } = self;
        last.retain(|_, last| !terminals.iter().any(|terminal| Some(&terminal.address) == last.reopened.as_ref()));
    }
}

impl Herd {
    /// 讀出專案清單並開始連線。內容有變化時呼叫 `on_change`，它不能再呼叫 `Herd` 的方法。
    pub fn open(config: Config, on_change: impl Fn(&State) + Send + Sync + 'static) -> Self {
        let (list, notice) = ProjectList::open(config.projects_file);
        let data = Data {
            changes: 0,
            settled: 0,
            listed: list.paths(),
            notice,
            connection: None,
            terminals: Vec::new(),
            branches: HashMap::new(),
            opened: Vec::new(),
            picked: None,
            dropped: Vec::new(),
            last: HashMap::new(),
            asked: None,
            steps: HashMap::new(),
            recount: false,
            with_cuts_left: BTreeMap::new(),
            shown: None,
        };
        let herd = Herd(Arc::new(Inner {
            home: config.home,
            target: config.target,
            agents: config.agents,
            settings: config.settings,
            list: Mutex::new(list),
            data: Mutex::new(data),
            known: Condvar::new(),
            views: Mutex::default(),
            watching: Watching::default(),
            document: Mutex::default(),
            passed: PassedFile::open(config.checks_file),
            parsed_specs: Mutex::default(),
            on_change: Box::new(on_change),
        }));
        let follower = herd.clone();
        link::start(herd.0.target.clone(), move |connection, terminals| {
            follower.update(|data| {
                data.connection = Some(connection);
                data.terminals = terminals;
                data.forget_reopened();
            });
            follower.tell_sizes();
        });
        let reader = herd.clone();
        thread::spawn(move || {
            if branches::can_read() {
                reader.follow_branches();
            }
        });
        let reader = herd.clone();
        thread::spawn(move || reader.follow_desktop(&config.desktop_file));
        herd
    }

    /// 定時讀 Speclink Desktop 開過的專案。和分支一樣不放進 `update`：那裡面的專案不一定加入了清單，
    /// 在卡住的網路磁碟上時不能拖住左欄。
    fn follow_desktop(&self, file: &Path) {
        loop {
            let opened = projects::opened(&desktop_projects::read(file));
            if self.data().opened != opened {
                self.update(|data| data.opened = opened);
            }
            thread::sleep(self.0.target.timing.refresh);
        }
    }

    /// 定時讀各專案的分支，清單上有還沒讀過的時立刻讀。不放進 `update`：它在每個 hc 事件之後都會跑，
    /// 不能每次都啟動 git，也不能讓卡住的網路磁碟拖住左欄。
    fn follow_branches(&self) {
        loop {
            let every = self.0.target.timing.branches;
            // 只比清單有沒有變不夠：讀的期間移出又放回的，清單一樣，分支卻已經丟掉。
            let all_read = |data: &mut Data| data.listed.iter().all(|project| data.branches.contains_key(project));
            let (data, _) = self.0.known.wait_timeout_while(self.data(), every, all_read).unwrap();
            let listed = data.listed.clone();
            drop(data);
            for project in &listed {
                let branch = branches::read(project);
                let mut data = self.data();
                if !data.listed.contains(project) {
                    continue; // 讀的期間移出清單了
                }
                data.branches.insert(project.clone(), branch);
                self.show_again(&mut data);
            }
        }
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

    /// 記下剛拖進視窗的路徑，取代上一次的。前端只能要求加入或讀取這一批，不能自己指定路徑。
    pub fn dropped(&self, paths: &[PathBuf]) {
        self.data().dropped = paths.to_vec();
    }

    /// 加入專案。只接受 app 找到的專案，或使用者剛在選擇器選到、剛拖進來的資料夾。
    pub fn add_project(&self, path: &Path) -> Result<Added, String> {
        let (found, chosen, listed) = {
            let data = self.data();
            let found = data.shown.as_ref().is_some_and(|state| state.found.iter().any(|found| found.path == path));
            let chosen = data.picked.as_deref() == Some(path) || data.dropped.iter().any(|dropped| dropped == path);
            (found, chosen, data.listed.iter().any(|project| project == path))
        };
        if !found && !chosen {
            return Err("error.notOffered".to_string());
        }
        // 有 agent 在裡面工作的，和已經在清單上的，一定是專案，不管 Finder 怎麼顯示。
        if !found && !listed && projects::is_package(path) {
            return Err("error.notFolder".to_string());
        }
        self.change_list(|list| list.add(path))
    }

    pub fn remove_project(&self, path: &Path) -> Result<Removed, String> {
        self.change_list(|list| list.remove(path)).map(|index| Removed { index })
    }

    /// 把這次執行期間移出的專案放回原本的位置。
    pub fn restore_project(&self, path: &Path, index: usize) -> Result<(), String> {
        self.change_list(|list| list.restore(path, index))
    }

    fn change_list<T>(&self, change: impl FnOnce(&mut ProjectList) -> Result<T, String>) -> Result<T, String> {
        let mut list = self.0.list.lock().unwrap();
        let done = change(&mut list)?;
        self.update(move |data| {
            data.listed = list.paths();
            // 移出的專案再加回來時，不先顯示以前的分支。
            let Data { listed, branches, .. } = data;
            branches.retain(|project, _| listed.contains(project));
            drop(list); // 重算可能要等很久，不讓下一次改清單跟著等
        });
        Ok(done)
    }

    /// 清單上、而且還在的專案資料夾。
    fn listed_folder(&self, path: &Path) -> Result<(), String> {
        let listed = self.data().listed.iter().any(|listed| listed == path);
        if listed && path.is_dir() { Ok(()) } else { Err("error.notFolder".to_string()) }
    }

    /// 可以在 Finder 打開的資料夾：只限清單上的專案，與終端機目前的工作資料夾。
    pub fn folder_to_open(&self, path: &Path) -> Result<PathBuf, String> {
        let data = self.data();
        let project = data.listed.iter().any(|listed| listed == path);
        let known = project || data.terminals.iter().any(|terminal| Path::new(terminal.folder()) == path);
        drop(data); // 資料夾可能在斷線的網路磁碟上，不鎖著看
        if known && path.is_dir() { Ok(path.to_path_buf()) } else { Err("error.notFolder".to_string()) }
    }

    /// 終端機目前畫面最後幾行有文字的，不含 agent 自己的輸入框。
    pub fn last_lines(&self, address: &str) -> Result<Vec<String>, String> {
        let row = rows::row(&self.listed_or_gone(address)?);
        let agent = match row.agent {
            // 在等使用者時，最下面就是它問的問題。
            Agent::Known(agent) if row.state != Some(RowState::Blocked) => Some(agent),
            _ => None,
        };
        Ok(screen::last_lines(&link::screen(&self.0.target, address)?, agent))
    }

    /// 專案頁每一格的最後幾行，依序讀。
    pub fn cards(&self, addresses: &[String]) -> Vec<CardLines> {
        let card = |address: &String| CardLines { address: address.clone(), lines: self.last_lines(address).ok() };
        addresses.iter().map(card).collect()
    }

    /// 把一句話交給 agent。
    pub fn send(&self, address: &str, text: &str) -> Result<(), SendError> {
        self.listed_or_gone(address)?;
        link::send(&self.0.target, address, text, None)
    }

    /// 打開一個終端機的畫面，回傳畫面的代號。接不上時也有代號，原因從 `on_event` 說。
    pub fn open_terminal(&self, request: &Request, on_event: impl Fn(Event) + Send + Sync + 'static) -> u32 {
        let view = {
            let mut views = self.views();
            views.last += 1;
            views.last
        };
        let on_event = Arc::new(on_event);
        let listener = on_event.clone();
        let opened = match self.listed(&request.address) {
            Some(_) => stream::open(&self.0.target, request, move |event| listener(event)),
            // 還沒連上核心時，清單是空的不代表終端機結束。
            None if self.connected() => Err(End::Ended),
            None => Err(End::Lost),
        };
        match opened {
            Ok(stream) => {
                self.views().open.insert(view, (request.address.clone(), Arc::new(stream)));
            }
            Err(end) => on_event(Event::End(end)),
        }
        view
    }

    /// 開著的畫面。
    pub fn terminal(&self, view: u32) -> Result<Arc<Stream>, String> {
        let views = self.views();
        views.open.get(&view).map(|(_, stream)| stream.clone()).ok_or_else(|| "error.terminalGone".to_string())
    }

    /// 只關畫面，不影響終端機裡的程式。
    pub fn close_terminal(&self, view: u32) {
        self.views().open.remove(&view);
    }

    /// 請 agent 停下來，等到看得出有沒有停。
    pub fn interrupt(&self, address: &str) -> Result<Interrupted, String> {
        self.listed_or_gone(address)?;
        link::interrupt(&self.0.target, address)
    }

    /// 把貼上的圖片存到終端機旁邊，回傳檔案的路徑。
    pub fn put_image(&self, address: &str, bytes: &[u8]) -> Result<String, String> {
        self.listed_or_gone(address)?;
        link::put_image(&self.0.target, address, bytes)
    }

    /// 把剛拖進來的圖片存到終端機旁邊，回傳存好的檔案路徑。
    pub fn drop_image(&self, address: &str, path: &Path) -> Result<String, String> {
        if !self.data().dropped.iter().any(|dropped| dropped == path) {
            return Err("error.notOffered".to_string());
        }
        self.put_image(address, &read_image(path)?)
    }

    /// 使用者看到了這個 agent 做完的結果。還沒做完，或這一輪已經記過時不做事。
    pub fn mark_seen(&self, address: &str) -> Result<(), String> {
        let terminal = self.listed_or_gone(address)?;
        let done = terminal.status.is_some_and(|status| status.state == "done");
        let marked = terminal.labels.get("flockbell.seen") == Some(&terminal.turn.to_string());
        if done && !marked { link::mark_seen(&self.0.target, address, terminal.turn) } else { Ok(()) }
    }

    fn connected(&self) -> bool {
        self.data().connection.as_ref().is_some_and(|connection| connection.state == ConnectionState::Connected)
    }

    /// 左欄列在這個專案下的終端機。
    fn terminals_of(&self, project: &Path) -> Vec<Terminal> {
        let data = self.data();
        let shown = data.shown.iter().flat_map(|state| &state.projects).find(|shown| shown.path == project);
        let listed = |terminal: &&Terminal| shown?.rows.iter().find(|row| row.address == terminal.address);
        data.terminals.iter().filter(|terminal| listed(terminal).is_some()).cloned().collect()
    }

    fn listed(&self, address: &str) -> Option<Terminal> {
        self.data().terminals.iter().find(|terminal| terminal.address == address).cloned()
    }

    fn listed_or_gone(&self, address: &str) -> Result<Terminal, String> {
        self.listed(address).ok_or_else(|| "error.terminalGone".to_string())
    }

    fn views(&self) -> MutexGuard<'_, Views> {
        self.0.views.lock().unwrap()
    }

    /// 把清單上的大小告訴開著的畫面。
    fn tell_sizes(&self) {
        let open: Vec<_> = self.views().open.values().cloned().collect();
        for (address, stream) in open {
            if let Some(terminal) = self.listed(&address) {
                stream.listed_size(Size { cols: terminal.cols, rows: terminal.rows });
            }
        }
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
            let (opened, notice) = (data.opened.clone(), data.notice.clone());
            drop(data);
            // 專案可能在斷線的網路磁碟上，讀檔會卡住：不鎖著讀，其他動作才不會跟著等。
            let (projects, found, unlisted) = projects::arrange(&listed, &terminals, &opened, self.0.home.as_deref());
            data = self.data();
            // 這段期間又有變化時，用新的內容重算。
            if data.changes == changes {
                data.settled = changes;
                self.show(&mut data, State { connection, projects, found, unlisted, notice, reading: false });
                // 和先送出的那一份相同時也要通知：補標籤等的是讀完，不是內容變了。
                self.0.known.notify_all();
                return;
            }
        }
    }

    /// 專案與終端機都沒變，只有另外填上的內容變了。
    fn show_again(&self, data: &mut Data) {
        if let Some(state) = data.shown.clone() {
            self.show(data, state);
        }
    }

    /// 填上各專案給人看的路徑、分支、有沒有剛關掉的，與每個 agent 算在做哪一個，和上次不同才送出。鎖著送，前端收到的順序才和變化的順序相同。
    fn show(&self, data: &mut Data, mut state: State) {
        for found in &mut state.found {
            found.short_path = projects::short_path(&found.path, self.0.home.as_deref());
        }
        for one in &mut state.unlisted {
            one.folder = projects::short_path(&one.path, self.0.home.as_deref());
        }
        let none = BTreeSet::new();
        for project in &mut state.projects {
            project.short_path = projects::short_path(&project.path, self.0.home.as_deref());
            project.branch = data.branches.get(&project.path).cloned().flatten();
            project.reopens = data.last.contains_key(&project.path);
            let with_cuts_left = data.with_cuts_left.get(&project.path).unwrap_or(&none);
            project.rows.iter_mut().for_each(|row| row.attribute(with_cuts_left));
        }
        if data.shown.as_ref() != Some(&state) {
            (self.0.on_change)(&state);
            data.shown = Some(state);
            self.0.known.notify_all();
        }
    }
}

/// 讀出可能是圖片的檔案，是不是圖片由內容決定。資料夾、管道與裝置不讀：讀了可能一直等不到結束。
fn read_image(path: &Path) -> Result<Vec<u8>, String> {
    let text = |error: std::io::Error| error.to_string();
    let file = fs::metadata(path).map_err(text)?;
    if !file.is_file() {
        return Err("error.notImage".to_string());
    }
    let limit = link::MAX_IMAGE as u64;
    if file.len() > limit {
        return Err("error.imageTooLarge".to_string());
    }
    let mut bytes = Vec::new();
    // 檔案可能還在變大，最多只讀到剛好看得出超過上限。
    File::open(path).and_then(|file| file.take(limit + 1).read_to_end(&mut bytes)).map_err(text)?;
    Ok(bytes)
}

/// 可以用瀏覽器打開的網址。終端機的文字不可信，其他種類的連結一律不開。
pub fn web_address(url: &str) -> Result<&str, String> {
    let starts_with = |scheme: &str| {
        url.len() > scheme.len() && url.get(..scheme.len()).is_some_and(|start| start.eq_ignore_ascii_case(scheme))
    };
    let web = ["http://", "https://"].into_iter().any(starts_with);
    if web && !url.contains(|c: char| c.is_whitespace() || c.is_control()) {
        Ok(url)
    } else {
        Err("error.notWebAddress".to_string())
    }
}

#[cfg(all(test, unix))]
mod tests;
