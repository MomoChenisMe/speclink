use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::sync::{Arc, Mutex};
use std::time::Instant;

use serde_json::{json, Value};

use super::*;

const HOUR: u64 = 60 * 60 * 1000;
/// 只有等不到回應的測試會用完它。
const WAIT: Duration = Duration::from_secs(5);

fn running(version: &str) -> CoreStatus {
    CoreStatus { version: version.to_string(), installed_by: None }
}

fn installed_by(name: &str) -> CoreStatus {
    CoreStatus { installed_by: Some(name.to_string()), ..running("0.1.23") }
}

/// 上次檢查到的最新版，和 app 同一代。
fn latest(version: &str) -> CoreUpdate {
    CoreUpdate { checked_at: 1, version: Some(version.to_string()), generation: Some(1), ..CoreUpdate::default() }
}

fn next_generation(version: &str) -> CoreUpdate {
    CoreUpdate { generation: Some(2), ..latest(version) }
}

/// 設計 D3 的決策表，一列一條，連同「取第一個符合的」。
#[test]
fn the_table_decides_what_the_window_shows() {
    let never = CoreUpdate::default();
    let rows = [
        ("沒連上", None, latest("0.1.24"), Kind::NotConnected),
        ("沒連上，也還沒檢查", None, never.clone(), Kind::NotConnected),
        ("還沒有成功的檢查", Some(running("0.1.23")), never, Kind::NotChecked),
        ("和最新版相同", Some(running("0.1.24")), latest("0.1.24"), Kind::UpToDate),
        ("比最新版還新", Some(running("0.1.25")), latest("0.1.24"), Kind::UpToDate),
        ("沒有更新的下一代", Some(running("0.2.0")), next_generation("0.2.0"), Kind::UpToDate),
        ("下一代", Some(running("0.1.23")), next_generation("0.2.0"), Kind::NeedsNewerHerd),
        ("下一代，由套件管理程式安裝", Some(installed_by("homebrew")), next_generation("0.2.0"), Kind::NeedsNewerHerd),
        ("由套件管理程式安裝", Some(installed_by("homebrew")), latest("0.1.24"), Kind::Managed),
        ("由套件管理程式安裝，已經是最新", Some(installed_by("homebrew")), latest("0.1.23"), Kind::UpToDate),
        ("其他", Some(running("0.1.23")), latest("0.1.24"), Kind::Available),
    ];
    for (what, running, known, expected) in rows {
        assert_eq!(decide(running.as_ref(), &known), expected, "{what}");
    }
}

#[test]
fn versions_are_compared_by_their_numbers() {
    let rows = [
        ("0.1.9", "0.1.10", true),
        ("0.9.0", "0.10.0", true),
        ("0.1.24-rc.1", "0.1.24", true),
        ("0.1.23", "0.1.24-rc.1", true),
        ("0.1.24", "0.1.24-rc.1", false),
        // 加號後面是建置資訊，不分新舊。
        ("0.1.24", "0.1.24+build.7", false),
        // 讀不懂的版本比不出新舊，不說有新版。
        ("nightly", "0.1.24", false),
        ("", "0.1.24", false),
        ("0.1.23", "latest", false),
    ];
    for (current, newest, newer) in rows {
        let expected = if newer { Kind::Available } else { Kind::UpToDate };
        assert_eq!(decide(Some(&running(current)), &latest(newest)), expected, "執行中 {current}，最新 {newest}");
    }
}

#[test]
fn skipping_a_version_holds_until_a_newer_one_comes_out() {
    let skipped = |version: &str| CoreUpdate { skipped: Some("0.1.24".to_string()), ..latest(version) };
    assert!(is_skipped(&skipped("0.1.24")));
    assert!(!is_skipped(&skipped("0.1.25")));
    assert!(!is_skipped(&latest("0.1.24")));
    assert!(!is_skipped(&CoreUpdate::default()), "還沒檢查過時，沒有可以略過的版本");
}

#[test]
fn homebrew_has_an_update_command() {
    assert_eq!(update_command("homebrew"), Some("brew upgrade herdr-core"));
}

#[test]
fn mise_has_an_update_command() {
    assert_eq!(update_command("mise"), Some("mise upgrade herdr-core"));
}

/// 要改使用者自己的設定，沒有一行指令可以給。
#[test]
fn nix_has_no_update_command() {
    assert_eq!(update_command("nix"), None);
}

#[test]
fn an_unknown_installer_has_no_update_command() {
    assert_eq!(update_command("pacman"), None);
}

/// 假的發佈網站：在這台電腦上回答每一個請求，並記下請求的開頭。
struct FakeSite {
    base: String,
    requests: Arc<Mutex<Vec<Vec<String>>>>,
    answers: Arc<Mutex<Vec<String>>>,
}

impl FakeSite {
    /// `answers` 是依序給的 HTTP 回應，最後一個一直重複；空的是接了連線但一直不回答。
    fn start(answers: Vec<String>) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let site = FakeSite {
            base: format!("http://127.0.0.1:{}", listener.local_addr().unwrap().port()),
            requests: Arc::default(),
            answers: Arc::new(Mutex::new(answers)),
        };
        let (requests, answers) = (site.requests.clone(), site.answers.clone());
        std::thread::spawn(move || {
            let mut unanswered = Vec::new();
            for stream in listener.incoming() {
                let mut stream = stream.unwrap();
                let lines = BufReader::new(stream.try_clone().unwrap()).lines();
                let head = lines.map(|line| line.unwrap()).take_while(|line| !line.is_empty()).collect();
                requests.lock().unwrap().push(head);
                let mut answers = answers.lock().unwrap();
                let answer = if answers.len() > 1 { Some(answers.remove(0)) } else { answers.first().cloned() };
                match answer {
                    Some(answer) => drop(stream.write_all(answer.as_bytes())),
                    None => unanswered.push(stream),
                }
            }
        });
        site
    }

    fn publishing(latest: &Value) -> Self {
        Self::start(vec![page(&latest.to_string())])
    }

    fn url(&self) -> String {
        format!("{}/core/latest.json", self.base)
    }

    fn answer(&self, answer: String) {
        *self.answers.lock().unwrap() = vec![answer];
    }

    fn requests(&self) -> Vec<Vec<String>> {
        self.requests.lock().unwrap().clone()
    }
}

fn page(body: &str) -> String {
    format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len())
}

fn moved(to: &str) -> String {
    format!("HTTP/1.1 302 Found\r\nLocation: {to}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")
}

/// 官方版本檔的樣子，2026-12-24 取自 releases.herdr.dev。
fn release(version: &str) -> Value {
    json!({
        "version": version,
        "generation": 1,
        "notes": "**Faster.** (#429)",
        "targets": { "macos-aarch64": { "url": "https://releases.herdr.dev/core/hc.tar.gz", "sha256": "00" } },
    })
}

#[test]
fn the_official_file_gives_the_version_the_generation_and_the_notes() {
    let site = FakeSite::publishing(&release("0.1.24"));
    let expected = Latest { version: "0.1.24".into(), generation: 1, notes: Some("**Faster.** (#429)".into()) };
    assert_eq!(fetch(&site.url(), WAIT), Ok(expected));
}

/// 沒有說明仍然可以更新。
#[test]
fn a_release_without_notes_is_still_a_release() {
    let site = FakeSite::publishing(&json!({ "version": "0.1.24", "generation": 1 }));
    assert_eq!(fetch(&site.url(), WAIT), Ok(Latest { version: "0.1.24".into(), generation: 1, notes: None }));
}

/// 不說是哪一版的 app、哪一種電腦，也不帶查詢參數。
#[test]
fn the_request_says_nothing_about_the_user() {
    let site = FakeSite::publishing(&release("0.1.24"));
    fetch(&site.url(), WAIT).unwrap();
    let mut head = site.requests().remove(0);
    head[1..].sort_by_key(|line| line.to_lowercase());
    let host = format!("Host: {}", site.base.trim_start_matches("http://"));
    let expected = ["GET /core/latest.json HTTP/1.1", "accept-encoding: gzip", "Accept: */*", &host, "User-Agent: speclink-herd"];
    assert_eq!(head, expected);
}

#[test]
fn a_file_the_app_cannot_use_says_why() {
    let without = |field: &str| {
        let mut file = release("0.1.24");
        file.as_object_mut().unwrap().remove(field);
        page(&file.to_string())
    };
    let huge = |size: usize| page(&json!({ "version": "0.1.24", "generation": 1, "notes": "x".repeat(size) }).to_string());
    for (what, answer, reason) in [
        ("不是 JSON", page("<html>maintenance</html>"), "error.releaseUnreadable"),
        ("少了版本", without("version"), "error.releaseUnreadable"),
        ("少了第幾代", without("generation"), "error.releaseUnreadable"),
        ("版本讀不懂", page(&release("latest").to_string()), "error.releaseUnreadable"),
        ("過大", huge(256 << 10), "error.releaseUnreadable"),
        ("網站出錯", "HTTP/1.1 503 Down\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".into(), "error.releaseUnavailable"),
    ] {
        let site = FakeSite::start(vec![answer]);
        assert_eq!(fetch(&site.url(), WAIT), Err(reason.to_string()), "{what}");
    }
    let site = FakeSite::start(vec![huge(200 << 10)]);
    assert!(fetch(&site.url(), WAIT).is_ok(), "上限以內照讀");
}

#[test]
fn a_site_that_does_not_answer_is_given_up_on() {
    let site = FakeSite::start(vec![]);
    let began = Instant::now();
    assert_eq!(fetch(&site.url(), Duration::from_millis(200)), Err("error.releaseUnreachable".to_string()));
    assert!(began.elapsed() < WAIT);

    let nobody = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap();
    assert_eq!(fetch(&format!("http://{nobody}/"), WAIT), Err("error.releaseUnreachable".to_string()));
}

#[test]
fn a_redirect_is_followed_only_within_the_same_site() {
    let elsewhere = FakeSite::publishing(&release("9.9.9"));
    // 換了連接埠也算別的網站；換成不加密的網址時，來源同樣不同。
    let site = FakeSite::start(vec![moved(&elsewhere.url())]);
    assert_eq!(fetch(&site.url(), WAIT), Err("error.releaseMoved".to_string()));
    assert_eq!(elsewhere.requests().len(), 0, "沒有連過去");

    let site = FakeSite::start(vec![moved("/core/latest.json")]);
    assert_eq!(fetch(&site.url(), WAIT), Err("error.releaseMoved".to_string()), "一直轉不會沒完沒了");
    assert!(site.requests().len() < 10);
}

#[test]
fn a_redirect_within_the_same_site_reaches_the_file() {
    let site = FakeSite::start(vec![moved("/core/v1/latest.json"), page(&release("0.1.24").to_string())]);
    assert_eq!(fetch(&site.url(), WAIT).unwrap().version, "0.1.24");
    assert_eq!(site.requests()[1][0], "GET /core/v1/latest.json HTTP/1.1");
}

/// 加密的網址不能轉到不加密的。測試的網站沒有憑證，直接比兩個網址。
#[test]
fn only_the_same_encrypted_site_counts_as_the_same_site() {
    let official = Url::parse(LATEST).unwrap();
    for (to, same) in [
        ("https://releases.herdr.dev/core/v2/latest.json", true),
        ("/other.json", true),
        ("http://releases.herdr.dev/core/latest.json", false),
        ("https://herdr.dev/core/latest.json", false),
        ("https://releases.herdr.dev.example.com/latest.json", false),
        ("//example.com/latest.json", false),
        ("file:///etc/passwd", false),
    ] {
        assert_eq!(same_site(&official, to).is_some(), same, "{to}");
    }
}

/// 規格寫明的時限靠這幾個值；其他測試都用縮短的。
#[test]
fn the_app_waits_as_long_as_the_specs_say() {
    let Timing { fetch, tick, update, settle } = Timing::default();
    assert_eq!(LATEST, "https://releases.herdr.dev/core/latest.json");
    assert_eq!([fetch, tick, update, settle].map(|wait| wait.as_secs()), [10, 60 * 60, 10 * 60, 10]);
}

#[test]
fn a_check_is_due_after_a_day_or_when_the_clock_went_back() {
    let now = 1_798_000_000_000;
    for (what, checked_at, due) in [
        ("從來沒有", 0, true),
        ("30 小時前", now - 30 * HOUR, true),
        ("剛好 24 小時前", now - 24 * HOUR, true),
        ("差一點 24 小時", now - 24 * HOUR + 1, false),
        ("2 小時前", now - 2 * HOUR, false),
        ("剛剛", now, false),
        ("在未來：使用者把時鐘往回調過", now + 1, true),
    ] {
        assert_eq!(is_due(checked_at, now), due, "{what}");
    }
}

#[cfg(unix)]
mod with_a_core {
    use std::fs;
    use std::path::PathBuf;

    use super::*;
    use crate::link::fake_core::{eventually, fake_hc, one_at_a_time, FakeCore};

    struct Setup {
        core: FakeCore,
        site: FakeSite,
        settings: SettingsFile,
        updates: Updates,
        sent: Arc<Mutex<Vec<State>>>,
    }

    impl Setup {
        /// 送給前端的最後一份內容。
        fn shown(&self) -> Option<State> {
            self.sent.lock().unwrap().last().cloned()
        }

        fn connect(&self) {
            self.updates.connection(&connected("0.1.23"));
        }
    }

    fn connected(version: &str) -> Connection {
        Connection { state: ConnectionState::Connected, version: Some(version.to_string()) }
    }

    fn not_running() -> Connection {
        Connection { state: ConnectionState::NotRunning, version: None }
    }

    fn status(version: &str) -> Value {
        json!({ "version": version, "installed_by": null, "pid": 565, "live": 20 })
    }

    /// 只有第一次會檢查；更新結束後很快就不等了。
    const TIMING: Timing =
        Timing { fetch: WAIT, tick: Duration::from_secs(60), update: WAIT, settle: Duration::from_millis(300) };
    /// 一直在看是不是該檢查了。
    const LOOKING: Timing = Timing { tick: Duration::from_millis(20), ..TIMING };

    /// 執行中的是 0.1.23，官方最新是 0.1.24；`before` 是上次檢查的結果。還沒連上。
    fn setup(before: CoreUpdate) -> Setup {
        setup_with(TIMING, before)
    }

    fn setup_with(timing: Timing, before: CoreUpdate) -> Setup {
        let core = FakeCore::start();
        core.answer("server.status", status("0.1.23"));
        let site = FakeSite::publishing(&release("0.1.24"));
        let settings = SettingsFile::open(&core.dir().join("settings"));
        settings.change(|settings| settings.core_update = before).unwrap();
        let sent: Arc<Mutex<Vec<State>>> = Arc::default();
        let log = sent.clone();
        let target = Target {
            socket: Some(core.socket.clone()),
            hc_dirs: vec![core.dir().join("bin")],
            timing: link::Timing { retry: Duration::from_millis(20), ..link::Timing::default() },
        };
        let on_change = move |state: &State| log.lock().unwrap().push(state.clone());
        let updates = Updates::open(target, settings.clone(), &site.url(), timing, on_change);
        Setup { core, site, settings, updates, sent }
    }

    fn checked(hours_ago: u64) -> CoreUpdate {
        CoreUpdate { checked_at: now() - hours_ago * HOUR, notes: Some("舊的說明".into()), ..latest("0.1.23") }
    }

    #[test]
    fn the_state_has_the_shape_the_window_expects() {
        let setup = setup(CoreUpdate::default());
        setup.connect();
        eventually("檢查完", || setup.shown().is_some_and(|state| state.kind == Kind::Available));
        let state = setup.updates.state();
        assert_eq!(setup.shown().as_ref(), Some(&state));
        assert_eq!(
            serde_json::to_value(&state).unwrap(),
            json!({
                "kind": "available", "current": "0.1.23", "latest": "0.1.24", "notes": "**Faster.** (#429)",
                "installedBy": null, "command": null, "checkedAt": state.checked_at, "lastError": null, "skipped": false,
            })
        );
        assert!(now() - state.checked_at < HOUR);
    }

    #[test]
    fn a_managed_install_names_the_installer_and_its_command() {
        let setup = setup(CoreUpdate::default());
        setup.core.answer("server.status", json!({ "version": "0.1.23", "installed_by": "homebrew" }));
        setup.connect();
        eventually("檢查完", || setup.shown().is_some_and(|state| state.kind == Kind::Managed));
        let state = setup.updates.state();
        assert_eq!((state.installed_by.as_deref(), state.command), (Some("homebrew"), Some("brew upgrade herdr-core")));
    }

    #[test]
    fn opening_the_app_thirty_hours_later_checks_once() {
        let setup = setup(checked(30));
        std::thread::sleep(Duration::from_millis(100));
        assert_eq!(setup.site.requests().len(), 0, "連上之前不檢查");
        setup.connect();
        eventually("檢查完", || setup.updates.state().latest.as_deref() == Some("0.1.24"));
        assert!(now() - setup.updates.state().checked_at < HOUR, "上次檢查時間更新");
        // 斷線再接回不會再查。
        setup.updates.connection(&not_running());
        setup.connect();
        std::thread::sleep(Duration::from_millis(100));
        assert_eq!(setup.site.requests().len(), 1);
    }

    #[test]
    fn opening_the_app_two_hours_later_reuses_the_last_result() {
        let setup = setup(checked(2));
        setup.connect();
        eventually("連上", || setup.updates.state().kind == Kind::UpToDate);
        std::thread::sleep(Duration::from_millis(100));
        assert_eq!(setup.site.requests().len(), 0);
        assert_eq!(setup.updates.state().notes.as_deref(), Some("舊的說明"));
    }

    /// 電腦睡過頭，或 app 開了好幾天。
    #[test]
    fn an_app_left_open_checks_again_when_a_day_has_passed() {
        let setup = setup_with(LOOKING, checked(2));
        setup.connect();
        eventually("連上", || setup.updates.state().kind == Kind::UpToDate);
        setup.settings.change(|settings| settings.core_update.checked_at -= 22 * HOUR).unwrap();
        eventually("又查了一次", || setup.updates.state().kind == Kind::Available);
        std::thread::sleep(Duration::from_millis(100));
        assert_eq!(setup.site.requests().len(), 1);
    }

    #[test]
    fn a_failed_check_keeps_the_last_result_and_says_why() {
        let before = CoreUpdate { skipped: Some("0.1.22".into()), ..checked(30) };
        let setup = setup(before.clone());
        setup.site.answer(page("maintenance"));
        setup.connect();
        eventually("檢查失敗", || setup.updates.state().last_error.is_some());
        let state = setup.updates.state();
        assert_eq!(state.last_error.as_deref(), Some("error.releaseUnreadable"));
        assert_eq!((state.kind, state.checked_at), (Kind::UpToDate, before.checked_at));
        assert_eq!(setup.settings.read().core_update, before);

        // 之後成功就不再提上次的失敗。
        setup.site.answer(page(&release("0.1.24").to_string()));
        let state = setup.updates.check();
        assert_eq!((state.kind, state.last_error), (Kind::Available, None));
        assert_eq!(setup.settings.read().core_update.skipped.as_deref(), Some("0.1.22"), "略過的版本留著");
    }

    #[test]
    fn losing_the_connection_and_updating_hc_elsewhere_are_noticed() {
        let setup = setup(CoreUpdate { version: Some("0.1.24".into()), ..checked(2) });
        assert_eq!(setup.updates.state().kind, Kind::NotConnected);
        setup.connect();
        eventually("連上", || setup.updates.state().kind == Kind::Available);
        setup.updates.connection(&not_running());
        eventually("斷線", || setup.updates.state().kind == Kind::NotConnected);
        setup.connect();
        eventually("接回", || setup.updates.state().kind == Kind::Available);
        // 使用者自己在終端機裡更新，快到看不出斷過線。
        setup.core.answer("server.status", status("0.1.24"));
        setup.updates.connection(&connected("0.1.24"));
        eventually("換了版本", || setup.shown().is_some_and(|state| state.kind == Kind::UpToDate));
    }

    /// 核心正在重新啟動或太忙，第一次問不到。
    #[test]
    fn a_core_that_does_not_answer_at_first_is_asked_again() {
        let setup = setup(checked(30));
        setup.core.stop();
        setup.connect();
        std::thread::sleep(Duration::from_millis(100));
        assert_eq!(setup.updates.state().kind, Kind::NotConnected);
        setup.core.listen();
        eventually("問到了，也檢查了", || setup.updates.state().kind == Kind::Available);
    }

    #[test]
    fn a_core_that_is_busy_during_a_check_does_not_look_disconnected() {
        let setup = setup(checked(2));
        setup.connect();
        eventually("連上", || setup.updates.state().kind == Kind::UpToDate);
        setup.core.stop();
        let state = setup.updates.check();
        assert_eq!((state.kind, state.current.as_deref()), (Kind::Available, Some("0.1.23")));
    }

    #[test]
    fn a_failed_check_is_tried_again_at_the_next_look() {
        let setup = setup_with(LOOKING, checked(30));
        *setup.site.answers.lock().unwrap() = vec![page("maintenance"), page(&release("0.1.24").to_string())];
        setup.connect();
        eventually("這次成功了", || setup.updates.state().kind == Kind::Available);
        assert_eq!(setup.updates.state().last_error, None);
        std::thread::sleep(Duration::from_millis(100));
        assert_eq!(setup.site.requests().len(), 2, "成功之後不再查");
    }

    /// 開發版與安裝版共用設定檔。
    #[test]
    fn a_version_found_by_the_other_app_is_shown_too() {
        let setup = setup_with(LOOKING, checked(2));
        setup.connect();
        eventually("連上", || setup.shown().is_some_and(|state| state.kind == Kind::UpToDate));
        let other = SettingsFile::open(&setup.core.dir().join("settings"));
        other.change(|settings| settings.core_update = CoreUpdate { checked_at: now(), ..latest("0.1.24") }).unwrap();
        eventually("看得到", || setup.shown().is_some_and(|state| state.kind == Kind::Available));
        assert_eq!(setup.site.requests().len(), 0);

        // 畫面上還是 0.1.24 時，那一邊又查到 0.1.25：略過的是看到的那一版，不是沒看過的。
        other.change(|settings| settings.core_update.version = Some("0.1.25".into())).unwrap();
        setup.updates.skip("0.1.24").unwrap();
        let state = setup.updates.state();
        assert_eq!((state.latest.as_deref(), state.skipped), (Some("0.1.25"), false));
    }

    #[test]
    fn a_skipped_version_stays_visible_and_the_next_one_is_not_skipped() {
        let setup = setup(CoreUpdate::default());
        setup.connect();
        eventually("檢查完", || setup.updates.state().kind == Kind::Available);
        setup.updates.skip("0.1.24").unwrap();
        let state = setup.shown().unwrap();
        assert_eq!((state.kind, state.latest.as_deref(), state.skipped), (Kind::Available, Some("0.1.24"), true));
        setup.site.answer(page(&release("0.1.25").to_string()));
        let state = setup.updates.check();
        assert_eq!((state.latest.as_deref(), state.skipped), (Some("0.1.25"), false));
    }

    /// 連上，而且有 0.1.24 可以更新。`hc` 被執行時做 `body` 的事，第二個值是它收到的參數。
    fn ready_to_update(timing: Timing, body: &str) -> (Setup, PathBuf) {
        let setup = setup_with(timing, CoreUpdate { version: Some("0.1.24".into()), ..checked(2) });
        let (_, log) = fake_hc(&setup.core, body);
        setup.connect();
        eventually("可以更新", || setup.updates.state().kind == Kind::Available);
        (setup, log)
    }

    /// 在另一條執行緒按下「更新」，等到開始為止。
    fn press_update(setup: &Setup) -> std::thread::JoinHandle<Result<String, String>> {
        let updates = setup.updates.clone();
        let pressed = std::thread::spawn(move || updates.update());
        // 看送出過的，不看現在的：很快就不等的那幾條，可能已經換成下一種情況。
        eventually("開始更新", || setup.sent.lock().unwrap().iter().any(|state| state.kind == Kind::Updating));
        pressed
    }

    /// 腳本等到測試放行才往下走。
    fn until(go: &str) -> String {
        format!("while [ ! -e \"$(dirname \"$0\")/{go}\" ]; do sleep 0.01; done")
    }

    fn let_go(setup: &Setup, go: &str) {
        fs::write(setup.core.dir().join("bin").join(go), "").unwrap();
    }

    fn arguments(log: &PathBuf) -> String {
        fs::read_to_string(log).unwrap_or_default()
    }

    #[test]
    fn updating_runs_hc_once_and_ends_when_the_window_is_connected_again() {
        let _alone = one_at_a_time();
        // 左欄多久才接回由測試決定，所以等久一點。
        let (setup, log) = ready_to_update(Timing { settle: WAIT, ..TIMING }, &until("go"));
        let pressed = press_update(&setup);
        assert_eq!(setup.updates.update(), Err("error.updateRunning".to_string()), "重複按");

        // 核心換成新的，中間斷線一次。
        setup.updates.connection(&not_running());
        setup.core.answer("server.status", status("0.1.24"));
        let_go(&setup, "go");
        std::thread::sleep(Duration::from_millis(100));
        assert_eq!(setup.updates.state().kind, Kind::Updating, "左欄還沒接回");
        setup.updates.connection(&connected("0.1.24"));
        assert_eq!(pressed.join().unwrap(), Ok("0.1.24".to_string()));
        let state = setup.shown().unwrap();
        assert_eq!((state.kind, state.current.as_deref()), (Kind::UpToDate, Some("0.1.24")));
        assert_eq!(arguments(&log), "update --json\n", "只執行一次，沒有 --force");
    }

    #[test]
    fn a_failed_update_says_why_and_can_be_tried_again() {
        let _alone = one_at_a_time();
        let failing = r#"echo '{"error":{"kind":"unavailable","message":"download interrupted"}}' >&2; exit 5"#;
        let (setup, log) = ready_to_update(TIMING, failing);
        for _ in 0..2 {
            assert_eq!(setup.updates.update(), Err("download interrupted".to_string()));
            let state = setup.shown().unwrap();
            assert_eq!((state.kind, state.current.as_deref()), (Kind::Available, Some("0.1.23")));
        }
        assert_eq!(arguments(&log), "update --json\n".repeat(2));
    }

    #[test]
    fn the_running_version_decides_not_the_exit_code() {
        let _alone = one_at_a_time();
        let (setup, _) = ready_to_update(TIMING, "exit 0");
        assert_eq!(setup.updates.update(), Err("error.updateNoChange".to_string()));
        assert_eq!(setup.updates.state().kind, Kind::Available);

        let (setup, _) = ready_to_update(TIMING, &format!("{}; exit 1", until("go")));
        let pressed = press_update(&setup);
        setup.core.answer("server.status", status("0.1.24"));
        setup.updates.connection(&connected("0.1.24"));
        let_go(&setup, "go");
        assert_eq!(pressed.join().unwrap(), Ok("0.1.24".to_string()));
        assert_eq!(setup.updates.state().kind, Kind::UpToDate);
    }

    /// 上次檢查之後官方又出了一版，`hc update` 裝的是它。
    #[test]
    fn the_result_names_the_version_that_was_installed() {
        let _alone = one_at_a_time();
        let (setup, _) = ready_to_update(TIMING, &until("go"));
        let pressed = press_update(&setup);
        setup.site.answer(page(&release("0.1.25").to_string()));
        setup.core.answer("server.status", status("0.1.25"));
        setup.updates.connection(&connected("0.1.25"));
        let_go(&setup, "go");
        assert_eq!(pressed.join().unwrap(), Ok("0.1.25".to_string()));
        eventually("官方最新版也跟上", || setup.updates.state().latest.as_deref() == Some("0.1.25"));
        assert_eq!(setup.updates.state().kind, Kind::UpToDate);
    }

    /// 還不知道換了沒有，不能說還是原本的版本。
    #[test]
    fn a_core_that_does_not_come_back_is_not_called_unchanged() {
        let _alone = one_at_a_time();
        for (body, reason) in [("exit 0", "error.updateNotBack"), ("echo 'no space left' >&2; exit 1", "no space left")] {
            let (setup, _) = ready_to_update(TIMING, &format!("{}; {body}", until("go")));
            let pressed = press_update(&setup);
            setup.updates.connection(&not_running());
            setup.core.stop();
            let_go(&setup, "go");
            assert_eq!(pressed.join().unwrap(), Err(reason.to_string()));
            assert_eq!(setup.updates.state().kind, Kind::NotConnected);

            // 之後才回來的，顯示實際的版本。
            setup.core.answer("server.status", status("0.1.24"));
            setup.core.listen();
            setup.updates.connection(&connected("0.1.24"));
            eventually("回來了", || setup.shown().is_some_and(|state| state.kind == Kind::UpToDate));
        }
    }

    const IMPATIENT: Timing = Timing { update: Duration::from_millis(100), ..TIMING };

    #[test]
    fn an_update_that_takes_too_long_is_left_running() {
        let _alone = one_at_a_time();
        let body = format!("{}; touch \"$(dirname \"$0\")/finished\"", until("go"));
        let (setup, log) = ready_to_update(IMPATIENT, &body);
        let pressed = press_update(&setup);
        eventually("不再擋住畫面", || setup.shown().is_some_and(|state| state.kind == Kind::Overdue));
        assert_eq!(setup.updates.update(), Err("error.updateRunning".to_string()), "前一個還沒結束");

        setup.core.answer("server.status", status("0.1.24"));
        let_go(&setup, "go");
        assert_eq!(pressed.join().unwrap(), Ok("0.1.24".to_string()), "仍然等得到結果");
        assert!(setup.core.dir().join("bin/finished").exists(), "它自己做完");
        assert_eq!(setup.shown().unwrap().kind, Kind::UpToDate);
        assert_eq!(arguments(&log), "update --json\n");
    }

    #[test]
    fn an_update_that_fails_after_taking_too_long_still_says_why() {
        let _alone = one_at_a_time();
        let (setup, _) = ready_to_update(IMPATIENT, &format!("{}; echo 'download interrupted' >&2; exit 5", until("go")));
        let pressed = press_update(&setup);
        eventually("不再擋住畫面", || setup.shown().is_some_and(|state| state.kind == Kind::Overdue));
        let_go(&setup, "go");
        assert_eq!(pressed.join().unwrap(), Err("download interrupted".to_string()));
        assert_eq!(setup.shown().unwrap().kind, Kind::Available, "可以再試一次");
    }

    /// app 先結束時，更新仍會做完：不在同一個程序群組，也不寫進會跟著關掉的管線。
    #[test]
    fn the_update_does_not_depend_on_the_app() {
        let _alone = one_at_a_time();
        let body = r#"facts="$(dirname "$0")/facts"
ps -o pgid= -p $$ | grep -qw $$ && echo own-group > "$facts"
for out in 1 2; do [ -p /dev/fd/$out ] && echo pipe >> "$facts"; done
exit 1"#;
        let (setup, _) = ready_to_update(TIMING, body);
        setup.updates.update().unwrap_err();
        assert_eq!(fs::read_to_string(setup.core.dir().join("bin/facts")).unwrap(), "own-group\n");
    }

    #[test]
    fn hc_is_not_run_unless_the_window_offers_the_update() {
        let _alone = one_at_a_time();
        let newest = CoreUpdate { version: Some("0.1.24".into()), ..checked(2) };
        let homebrew = json!({ "version": "0.1.23", "installed_by": "homebrew" });
        for (kind, known, status) in [
            (Kind::NotConnected, newest.clone(), None),
            (Kind::NotChecked, CoreUpdate::default(), Some(status("0.1.23"))),
            (Kind::UpToDate, checked(2), Some(status("0.1.23"))),
            (Kind::NeedsNewerHerd, CoreUpdate { generation: Some(2), ..newest.clone() }, Some(status("0.1.23"))),
            (Kind::Managed, newest, Some(homebrew)),
        ] {
            let setup = setup(known);
            setup.site.answer(page("maintenance")); // 還沒檢查過的，檢查也不會成功
            let (_, log) = fake_hc(&setup.core, "");
            if let Some(status) = status {
                setup.core.answer("server.status", status);
                setup.connect();
            }
            eventually("看得出情況", || setup.updates.state().kind == kind);
            assert_eq!(setup.updates.update(), Err("error.updateUnavailable".to_string()), "{kind:?}");
            assert!(!log.exists(), "{kind:?}");
        }
    }

    #[test]
    fn without_hc_nothing_starts() {
        let setup = setup(CoreUpdate { version: Some("0.1.24".into()), ..checked(2) });
        setup.connect();
        eventually("可以更新", || setup.updates.state().kind == Kind::Available);
        assert_eq!(setup.updates.update(), Err("error.hcMissing".to_string()));
        assert_eq!(setup.updates.state().kind, Kind::Available);
    }
}
