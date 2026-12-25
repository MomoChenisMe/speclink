use std::path::PathBuf;
use std::sync::mpsc::Receiver;
use std::sync::{Arc, Mutex};

use speclink_herd_core::link::{Connection, ConnectionState};
use speclink_herd_core::projects::Project;
use speclink_herd_core::rows::{Name, NameKind, Step, Work};

use super::*;

const MESSAGES: &str = include_str!("../../../src/i18n/messages.ts");
const SOON: Duration = Duration::from_millis(20);
const LONG: Duration = Duration::from_secs(5);

/// 左欄上的文字。
fn message(key: &str) -> &'static str {
    let start = MESSAGES.split_once(&format!("\"{key}\": \"")).unwrap_or_else(|| panic!("沒有 {key}")).1;
    start.split_once('"').unwrap().0
}

fn row(address: &str, state: RowState, waiting: Option<Waiting>) -> Row {
    Row {
        address: address.to_string(),
        agent: Agent::Known(AgentKind::Claude),
        program: "claude".to_string(),
        name: Name { kind: NameKind::Speclink, text: "bulk-export".to_string() },
        step: Some(Step::Text { text: "密碼是 1234".to_string() }),
        state: Some(state),
        waiting,
        seen: false,
        folder: "/work/acme-web".to_string(),
        created: 1,
        children: 0,
        in_worktree: false,
        work: Work { change: None, discussion: None, skill: None, focus: None },
    }
}

fn state(rows: &[Row]) -> State {
    let project = Project {
        path: PathBuf::from("/work/acme-web"),
        name: "acme-web".to_string(),
        missing: false,
        branch: None,
        reopens: false,
        rows: rows.to_vec(),
    };
    State {
        connection: Connection { state: ConnectionState::Connected, version: None },
        projects: vec![project],
        found: Vec::new(),
        notice: None,
        reading: false,
    }
}

fn working() -> State {
    state(&[row("t17p", RowState::Working, None)])
}

fn asking() -> State {
    state(&[row("t17p", RowState::Blocked, Some(Waiting::Permission))])
}

#[test]
fn the_text_matches_the_left_column() {
    let cases = [
        (RowState::Blocked, None, "state.waiting"),
        (RowState::Blocked, Some(Waiting::Permission), "state.waiting.permission"),
        (RowState::Blocked, Some(Waiting::Question), "state.waiting.question"),
        (RowState::Blocked, Some(Waiting::Auth), "state.waiting.auth"),
        (RowState::Done, None, "state.done"),
        (RowState::Error, None, "state.error"),
    ];
    for (now, waiting, key) in cases {
        let alert = Alert { project: "acme-web".to_string(), row: row("t17p", now, waiting) };
        // 整段相等，所以也不含 agent 說的話。
        assert_eq!(text(&alert), ("bulk-export".to_string(), format!("acme-web · {}", message(key))));
    }
}

#[test]
fn a_row_without_a_name_is_called_by_its_agent() {
    let agents = AgentKind::ALL.map(|kind| (Agent::Known(kind), kind.id()));
    for (agent, id) in agents.into_iter().chain([(Agent::Other, "other"), (Agent::Terminal, "terminal")]) {
        let mut row = row("t17p", RowState::Done, None);
        (row.agent, row.name.text) = (agent, String::new());
        let alert = Alert { project: "acme-web".to_string(), row };
        assert_eq!(text(&alert).0, message(&format!("agent.{id}")));
    }
}

#[cfg(target_os = "macos")]
#[test]
fn a_notification_remembers_its_agent() {
    assert_eq!(platform::agent_of(&platform::identifier("t17p")), "t17p");
}

#[derive(Debug, PartialEq)]
enum Call {
    Flockbell,
    Running(bool),
    Show(String),
    Badge(usize),
}

/// 假的系統：記下每一次呼叫。
struct Fake {
    calls: Sender<Call>,
    notify: Arc<Mutex<Notify>>,
    flockbell: Arc<Mutex<bool>>,
}

impl System for Fake {
    fn notify(&self) -> Notify {
        *self.notify.lock().unwrap()
    }
    fn flockbell(&self) -> bool {
        let _ = self.calls.send(Call::Flockbell);
        *self.flockbell.lock().unwrap()
    }
    fn flockbell_changed(&self, running: bool) {
        let _ = self.calls.send(Call::Running(running));
    }
    fn show(&self, alert: &Alert) {
        let _ = self.calls.send(Call::Show(alert.row.address.clone()));
    }
    fn badge(&self, count: usize) {
        let _ = self.calls.send(Call::Badge(count));
    }
}

struct Setup {
    queue: Queue,
    calls: Receiver<Call>,
    notify: Arc<Mutex<Notify>>,
    flockbell: Arc<Mutex<bool>>,
}

impl Setup {
    fn new(recheck: Duration) -> Self {
        let (sender, calls) = channel();
        let notify = Arc::new(Mutex::new(Notify { waiting: true, done: true }));
        let flockbell = Arc::new(Mutex::new(false));
        let fake = Fake { calls: sender, notify: notify.clone(), flockbell: flockbell.clone() };
        Setup { queue: Queue::open(fake, recheck), calls, notify, flockbell }
    }

    /// 接下來看得到的動作，不含查 flockbell。
    fn next(&self) -> Call {
        loop {
            match self.calls.recv_timeout(LONG).expect("沒有等到動作") {
                Call::Flockbell => {}
                call => return call,
            }
        }
    }

    /// 等佇列做完，回傳這段期間所有的動作。
    fn rest(self) -> Vec<Call> {
        drop(self.queue);
        self.calls.iter().collect()
    }
}

#[test]
fn it_checks_flockbell_then_notifies_then_sets_the_badge() {
    let setup = Setup::new(LONG);
    setup.queue.state(&working());
    setup.queue.state(&asking());
    let expected = [Call::Flockbell, Call::Flockbell, Call::Show("t17p".to_string()), Call::Badge(1)];
    assert_eq!(setup.rest(), expected);
}

#[test]
fn the_agent_being_watched_says_nothing_but_still_counts() {
    let setup = Setup::new(LONG);
    setup.queue.state(&working());
    setup.queue.watching(Some("t17p".to_string()));
    setup.queue.state(&asking());
    // 之後離開也不補發。
    setup.queue.watching(None);
    let calls = setup.rest();
    assert!(calls.contains(&Call::Badge(1)), "{calls:?}");
    assert!(!calls.contains(&Call::Show("t17p".to_string())), "{calls:?}");
}

#[test]
fn turning_a_kind_off_clears_the_badge_at_once() {
    let setup = Setup::new(LONG);
    setup.queue.state(&asking());
    assert_eq!(setup.next(), Call::Badge(1));
    setup.notify.lock().unwrap().waiting = false;
    setup.queue.recount();
    assert_eq!(setup.next(), Call::Badge(0));
}

#[test]
fn the_badge_follows_flockbell_without_a_new_state() {
    let setup = Setup::new(SOON);
    setup.queue.state(&asking());
    assert_eq!(setup.next(), Call::Badge(1));
    for (running, badge) in [(true, 0), (false, 1)] {
        *setup.flockbell.lock().unwrap() = running;
        assert_eq!([setup.next(), setup.next()], [Call::Running(running), Call::Badge(badge)]);
    }
}

/// 設定頁要說明目前由誰通知，還沒連上 herdr-core 時也是。
#[test]
fn the_window_is_told_once_when_flockbell_starts_or_quits() {
    let setup = Setup::new(SOON);
    assert!(!setup.queue.flockbell());
    for running in [true, false] {
        *setup.flockbell.lock().unwrap() = running;
        assert_eq!(setup.next(), Call::Running(running));
        assert_eq!(setup.queue.flockbell(), running);
    }
    let checks = setup.calls.iter().take(3).collect::<Vec<_>>();
    assert_eq!(checks, [Call::Flockbell, Call::Flockbell, Call::Flockbell], "沒有變化時不再說");
}
