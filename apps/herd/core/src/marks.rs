//! 替左欄列出的終端機補標籤：屬於哪個專案、由 Speclink Herd 顯示，以及怎麼回到它。
//! 不論從哪裡開的都補；別的 app 開的只補專案，不搶它的來源。

use std::collections::HashMap;
use std::thread;
use std::time::{Duration, Instant};

use crate::hc::Terminal;
use crate::launch::{listed_as, url_of, Labels, OPEN, PROJECT, SOURCE, SOURCE_NAME};
use crate::link;
use crate::projects::{by_address, lineage, Project};
use crate::{Data, Herd};

/// 最近寫過的標籤與寫的時間，以編號區分。不分有沒有寫成。
type Written = HashMap<String, (Labels, Instant)>;

impl Herd {
    /// 開始補標籤，直到程式結束。
    pub fn keep_marks(&self) {
        let herd = self.clone();
        thread::spawn(move || herd.follow_marks());
    }

    /// 寫標籤要等 hc 回答，所以另開一條執行緒，不放進 `update`：會拖住左欄。
    fn follow_marks(&self) {
        let again = self.0.target.timing.marks;
        let mut written = Written::new();
        loop {
            written.retain(|_, (_, at)| at.elapsed() < again);
            // 剛寫過的還沒生效時不再寫，等到最早的那一個可以再試。
            let left = |(_, at): &(Labels, Instant)| again.saturating_sub(at.elapsed());
            let next = written.values().map(left).min().unwrap_or(again);
            let nothing = |data: &mut Data| due(data, &written, again).is_empty();
            let (data, _) = self.0.known.wait_timeout_while(self.data(), next, nothing).unwrap();
            let due = due(&data, &written, again);
            drop(data);
            for (address, labels) in due {
                // 左欄照常顯示，不必打擾使用者：隔一段時間會再試。
                if let Err(reason) = link::label(&self.0.target, &address, &labels) {
                    eprintln!("speclink-herd: {address} 的標籤沒有寫進去：{reason}");
                }
                written.insert(address, (labels, Instant::now()));
            }
        }
    }
}

/// 現在該寫的。還沒連上或還沒讀完專案的檔案時，左欄是空的，所以沒有要寫的。
fn due(data: &Data, written: &Written, again: Duration) -> Vec<(String, Labels)> {
    let Some(state) = &data.shown else { return Vec::new() };
    let mut due = missing(&state.projects, &data.terminals);
    let just_written = |address: &str, labels: &Labels| {
        written.get(address).is_some_and(|(last, at)| last == labels && at.elapsed() < again)
    };
    due.retain(|(address, labels)| !just_written(address, labels));
    due
}

/// 左欄列出的終端機缺少或不同的標籤，都對的不列。
fn missing(projects: &[Project], terminals: &[Terminal]) -> Vec<(String, Labels)> {
    let all = by_address(terminals);
    let mut missing = Vec::new();
    for project in projects {
        for terminal in project.rows.iter().filter_map(|row| all.get(row.address.as_str())) {
            let mut right = vec![(PROJECT, listed_as(&project.path))];
            // 從它自己往上，第一個寫了來源的是別的 app 時，它是那個 app 的。
            let mut sources = lineage(terminal, &all).filter_map(|one| one.labels.get(SOURCE));
            if sources.find(|source| !source.is_empty()).is_none_or(|source| source == SOURCE_NAME) {
                right.extend([(SOURCE, SOURCE_NAME.to_string()), (OPEN, url_of(&terminal.address))]);
            }
            right.retain(|(key, value)| terminal.labels.get(*key) != Some(value));
            if !right.is_empty() {
                let labels = right.into_iter().map(|(key, value)| (key.to_string(), value)).collect();
                missing.push((terminal.address.clone(), labels));
            }
        }
    }
    missing
}

#[cfg(all(test, unix))]
mod tests;
