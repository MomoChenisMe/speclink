use std::path::PathBuf;

use super::*;
use crate::agents::AgentKind;
use crate::link::Connection;
use crate::projects::Project;
use crate::rows::{Agent, Name, NameKind, Waiting, Work};
use RowState::{Blocked, Done, Error, Idle, Working};

fn row(address: &str, state: Option<RowState>) -> Row {
    Row {
        address: address.to_string(),
        agent: Agent::Known(AgentKind::Claude),
        program: "claude".to_string(),
        name: Name { kind: NameKind::Speclink, text: "bulk-export".to_string() },
        step: None,
        state,
        waiting: None,
        seen: false,
        folder: "/work/acme-web".to_string(),
        created: 1,
        children: 0,
        in_worktree: false,
        work: Work { change: None, discussion: None, skill: None, focus: None },
    }
}

fn project(name: &str, rows: &[Row]) -> Project {
    Project {
        path: PathBuf::from("/work").join(name),
        name: name.to_string(),
        missing: false,
        branch: None,
        reopens: false,
        rows: rows.to_vec(),
    }
}

fn state(projects: &[Project]) -> State {
    State {
        connection: Connection { state: ConnectionState::Connected, version: Some("0.1.23".to_string()) },
        projects: projects.to_vec(),
        found: Vec::new(),
        notice: None,
        reading: false,
    }
}

/// `acme-web` 裡有這些 agent。
fn web(agents: &[(&str, RowState)]) -> State {
    let rows: Vec<_> = agents.iter().map(|(address, state)| row(address, Some(*state))).collect();
    state(&[project("acme-web", &rows)])
}

fn stopped() -> State {
    let mut state = web(&[]);
    state.connection.state = ConnectionState::NotRunning;
    state
}

const BOTH: Notify = Notify { waiting: true, done: true };
const AWAY: Now = Now { watching: None, notify: BOTH, flockbell: false };

/// 依序經過這些狀態之後，最後一個要通知的編號與狀態。前面的都不看。
fn after(states: &[State]) -> Vec<(String, RowState)> {
    let mut alerts = Alerts::default();
    let last = states.iter().map(|state| alerts.next(state, AWAY)).last().unwrap();
    told(last)
}

fn told(alerts: Vec<Alert>) -> Vec<(String, RowState)> {
    alerts.into_iter().map(|alert| (alert.row.address, alert.row.state.unwrap())).collect()
}

fn one(address: &str, state: RowState) -> Vec<(String, RowState)> {
    vec![(address.to_string(), state)]
}

#[test]
fn an_agent_that_starts_waiting_is_told_with_its_project_and_reason() {
    for waiting in [Some(Waiting::Permission), Some(Waiting::Question), Some(Waiting::Auth), None] {
        let mut alerts = Alerts::default();
        assert_eq!(alerts.next(&web(&[("t1", Working)]), AWAY), []);
        let asking = Row { waiting, ..row("t1", Some(Blocked)) };
        let now = state(&[project("acme-web", std::slice::from_ref(&asking))]);
        let told = Alert { project: "acme-web".to_string(), row: asking };
        assert_eq!(alerts.next(&now, AWAY), [told]);
        assert_eq!(alerts.next(&now, AWAY), [], "同一次等待只說一次");
    }
}

#[test]
fn it_is_told_again_when_the_agent_asks_again() {
    let (working, blocked) = (web(&[("t1", Working)]), web(&[("t1", Blocked)]));
    assert_eq!(after(&[working.clone(), blocked.clone(), working, blocked]), one("t1", Blocked));
}

#[test]
fn an_agent_that_finishes_or_fails_is_told() {
    for (before, now, expected) in [
        (Working, Done, one("t1", Done)),
        (Blocked, Done, one("t1", Done)),
        (Working, Error, one("t1", Error)),
        (Done, Error, one("t1", Error)),
        // 其他的變化不必打斷使用者。
        (Working, Idle, vec![]),
        (Idle, Working, vec![]),
        (Done, Idle, vec![]),
    ] {
        assert_eq!(after(&[web(&[("t1", before)]), web(&[("t1", now)])]), expected, "{before:?} → {now:?}");
    }
}

#[test]
fn a_result_already_seen_elsewhere_is_not_told() {
    let seen = Row { seen: true, ..row("t1", Some(Done)) };
    let seen = state(&[project("acme-web", &[seen])]);
    assert_eq!(after(&[web(&[("t1", Working)]), seen.clone()]), []);
    // 看過的標記之後才消失也不算剛做完：下一輪開始時，編號比狀態早變。
    assert_eq!(after(&[web(&[("t1", Working)]), seen, web(&[("t1", Done)])]), []);
}

#[test]
fn several_agents_are_told_from_top_to_bottom() {
    let before = state(&[
        project("acme-web", &[row("t1", Some(Working)), row("t2", Some(Working))]),
        project("acme-api", &[row("t3", Some(Working))]),
    ]);
    let now = state(&[
        project("acme-web", &[row("t1", Some(Done)), row("t2", Some(Working))]),
        project("acme-api", &[row("t3", Some(Blocked))]),
    ]);
    assert_eq!(after(&[before, now]), [("t1".to_string(), Done), ("t3".to_string(), Blocked)]);
}

/// 沒說過的不補說，回到別的視窗之後再問才說。
#[test]
fn the_agent_the_user_is_looking_at_is_not_told() {
    let mut alerts = Alerts::default();
    let looking = |address| Now { watching: Some(address), ..AWAY };
    let (working, blocked) = (web(&[("t1", Working)]), web(&[("t1", Blocked)]));
    alerts.next(&working, looking("t1"));
    assert_eq!(alerts.next(&blocked, looking("t1")), []);
    assert_eq!(alerts.next(&blocked, AWAY), []);
    alerts.next(&working, AWAY);
    assert_eq!(told(alerts.next(&blocked, looking("t2"))), one("t1", Blocked), "正在看的是另一個");
}

#[test]
fn what_was_there_when_the_app_opened_is_not_told() {
    let agents = [("t1", Blocked), ("t2", Done), ("t3", Error)];
    assert_eq!(after(&[web(&agents)]), []);
    assert_eq!(after(&[web(&agents), web(&agents)]), []);
}

#[test]
fn agents_of_a_project_that_was_just_added_are_not_told() {
    let api = project("acme-api", &[row("t2", Some(Blocked))]);
    let first = web(&[("t1", Working)]);
    let mut added = first.clone();
    added.projects.push(api);
    assert_eq!(after(&[first.clone(), added.clone()]), []);
    // 移出後再加回來，又是剛加入的。
    assert_eq!(after(&[first.clone(), added.clone(), first, added]), []);
}

#[test]
fn a_new_agent_in_a_known_project_is_told_when_it_asks_right_away() {
    assert_eq!(after(&[web(&[]), web(&[("t1", Blocked)])]), one("t1", Blocked));
    let quiet = state(&[project("acme-web", &[row("t1", None)])]);
    assert_eq!(after(&[web(&[]), quiet, web(&[("t1", Blocked)])]), one("t1", Blocked));
}

/// 移出裡層的專案，或 agent 換了資料夾時，它改列在另一個專案底下。
#[test]
fn an_agent_that_moves_to_another_project_is_not_new() {
    let split = |web: &[Row], api: &[Row]| state(&[project("acme-web", web), project("acme-api", api)]);
    let agent = [row("t1", Some(Blocked))];
    assert_eq!(after(&[split(&agent, &[]), split(&[], &agent)]), []);
}

/// 把裡層的資料夾加成專案時，agent 改列在它底下，剛好也開始等使用者。
#[test]
fn a_change_is_told_even_when_the_agent_moves_to_a_project_that_was_just_added() {
    let outer = project("acme-web", &[row("t1", Some(Working))]);
    let inner = project("acme-web/api", &[row("t1", Some(Blocked)), row("t2", Some(Blocked))]);
    // 加入之前沒列過的 `t2` 早就在等，不說。
    let added = state(&[project("acme-web", &[]), inner]);
    assert_eq!(after(&[state(&[outer]), added]), one("t1", Blocked));
}

/// 它在清單以外就開始等了，加入那個專案時不算剛開始。
#[test]
fn an_agent_that_left_the_list_is_not_told_when_its_new_folder_is_added() {
    let web = |rows: &[Row]| project("acme-web", rows);
    let added = state(&[web(&[]), project("acme-api", &[row("t1", Some(Blocked))])]);
    assert_eq!(after(&[state(&[web(&[row("t1", Some(Working))])]), state(&[web(&[])]), added]), []);
}

/// 有一次問不到它的資料夾時，它會暫時不在清單上。
#[test]
fn an_agent_that_leaves_the_list_for_a_moment_is_not_told_again() {
    let waiting = web(&[("t1", Blocked)]);
    assert_eq!(after(&[waiting.clone(), web(&[]), waiting.clone()]), []);
    assert_eq!(after(&[web(&[("t1", Working)]), web(&[]), waiting]), one("t1", Blocked), "不在的期間變的仍然要說");
}

#[test]
fn agents_that_are_still_the_same_after_a_reconnect_are_not_told() {
    let before = web(&[("t1", Blocked), ("t2", Working)]);
    assert_eq!(after(&[before.clone(), stopped(), before.clone()]), []);
    let changed = web(&[("t1", Blocked), ("t2", Done)]);
    assert_eq!(after(&[before, stopped(), changed]), one("t2", Done), "斷線期間變的仍然要說");
}

#[test]
fn a_state_whose_projects_are_not_read_yet_is_skipped() {
    let mut reading = web(&[]);
    reading.reading = true;
    let waiting = web(&[("t1", Blocked)]);
    assert_eq!(after(&[reading.clone(), waiting.clone()]), [], "打開時就在等的");
    assert_eq!(after(&[waiting.clone(), reading, waiting]), []);
}

#[test]
fn each_switch_only_stops_its_own_kind() {
    let before = web(&[("t1", Working), ("t2", Working), ("t3", Working)]);
    let now = web(&[("t1", Blocked), ("t2", Done), ("t3", Error)]);
    let with = |notify| {
        let mut alerts = Alerts::default();
        let now_is = Now { notify, ..AWAY };
        alerts.next(&before, now_is);
        let first = told(alerts.next(&now, now_is));
        assert_eq!(alerts.next(&now, AWAY), [], "打開之後不補發");
        first
    };
    let [waiting, done, error] = [("t1", Blocked), ("t2", Done), ("t3", Error)].map(|(a, s)| (a.to_string(), s));
    assert_eq!(with(BOTH), [waiting.clone(), done.clone(), error.clone()]);
    assert_eq!(with(Notify { waiting: true, done: false }), [waiting]);
    assert_eq!(with(Notify { waiting: false, done: true }), [done, error]);
}

#[test]
fn flockbell_does_the_telling_while_it_is_running() {
    let mut alerts = Alerts::default();
    let flockbell = Now { flockbell: true, ..AWAY };
    let (working, blocked) = (web(&[("t1", Working)]), web(&[("t1", Blocked)]));
    alerts.next(&working, flockbell);
    assert_eq!(alerts.next(&blocked, flockbell), []);
    assert_eq!(alerts.next(&blocked, AWAY), [], "它結束之後不補發");
    alerts.next(&working, AWAY);
    assert_eq!(told(alerts.next(&blocked, AWAY)), one("t1", Blocked));
}

#[test]
fn the_number_counts_every_waiting_agent_of_the_listed_projects() {
    let two = state(&[
        project("acme-web", &[row("t1", Some(Blocked)), row("t2", Some(Done))]),
        project("acme-api", &[row("t3", Some(Blocked)), row("t4", None)]),
    ]);
    // 正在看著的也算：它還在等。
    assert_eq!(waiting(&two, Now { watching: Some("t1"), ..AWAY }), 2);
    assert_eq!(waiting(&two, Now { notify: Notify { waiting: true, done: false }, ..AWAY }), 2);
    assert_eq!(waiting(&two, Now { notify: Notify { waiting: false, done: true }, ..AWAY }), 0);
    assert_eq!(waiting(&two, Now { flockbell: true, ..AWAY }), 0);
    assert_eq!(waiting(&web(&[("t1", Working)]), AWAY), 0);
    let mut gone = two;
    gone.connection.state = ConnectionState::NotRunning;
    assert_eq!(waiting(&gone, AWAY), 0);
}
