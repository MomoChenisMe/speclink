//! 寫進各 agent 個人規則檔的「Herdr 用法」段落：內容、從檔案看出狀態，以及寫入、換新與移除
//! 之後的新內容。這裡都是純函式，讀寫檔案在 `files`。

pub mod files;

use std::ops::Range;

use serde::Serialize;
use speclink_core::init::skill_digest;

/// 一版內容。
#[derive(Debug, Clone, Copy)]
pub struct Edition {
    pub version: u32,
    pub text: &'static str,
}

/// app 帶的這一版。內容改了，版本號就要加一。
pub const EDITION: Edition = Edition { version: 1, text: include_str!("../assets/herdr-guide.zh-TW.md") };

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum State {
    /// 沒有這一段。
    Absent,
    Current,
    /// 比 app 帶的舊，使用者沒有改過。
    Outdated,
    /// 比 app 帶的新。
    Newer,
    /// 使用者改過。
    Edited,
    /// 標記壞掉，看不出段落的範圍或版本。
    Broken,
}

/// 從檔案內容看出的狀態。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Reading {
    pub state: State,
    /// 段落的版本；沒有段落或標記壞掉時是 `None`。
    pub version: Option<u32>,
    /// 標記壞掉的原因，是介面字典的鍵。
    pub reason: Option<&'static str>,
}

const START: &str = "<!-- SPECLINK-HERD:START";
const END: &str = "<!-- SPECLINK-HERD:END -->";

pub fn read(file: &str, edition: &Edition) -> Reading {
    let segment = match find(file) {
        Ok(Some(segment)) => segment,
        Ok(None) => return Reading { state: State::Absent, version: None, reason: None },
        Err(reason) => return Reading { state: State::Broken, version: None, reason: Some(reason) },
    };
    let state = if segment.version > edition.version {
        State::Newer
    } else if segment.hash != hash(segment.text) {
        State::Edited
    } else if segment.version < edition.version {
        State::Outdated
    } else {
        State::Current
    };
    Reading { state, version: Some(segment.version), reason: None }
}

/// 寫入或換成這一版之後的內容。標記壞掉時回傳原因。
pub fn put(file: &str, edition: &Edition) -> Result<String, &'static str> {
    let text = edition.text.trim();
    let segment = format!("{START} v{} {} -->\n{text}\n{END}", edition.version, hash(text));
    put_back(file, &segment.replace("\r\n", "\n").replace('\n', newline(file)))
}

/// 換回先前以 `segment` 留下的原文。
pub fn put_back(file: &str, segment: &str) -> Result<String, &'static str> {
    if let Some(Segment { range, .. }) = find(file)? {
        return Ok([&file[..range.start], segment, &file[range.end..]].concat());
    }
    let newline = newline(file);
    if file.is_empty() {
        return Ok([segment, newline].concat());
    }
    // 接在最後一個換行之前：原本結尾有沒有換行都不變，移除時才回得到原樣。
    let body = without_last_newline(file);
    Ok([body, newline, newline, segment, &file[body.len()..]].concat())
}

/// 移除段落與寫入時加上的空行；沒有段落時不變。
pub fn remove(file: &str) -> Result<String, &'static str> {
    let Some(Segment { range, .. }) = find(file)? else { return Ok(file.to_string()) };
    let (mut before, mut after) = (&file[..range.start], &file[range.end..]);
    if before.is_empty() {
        after = after.strip_prefix("\r\n").or(after.strip_prefix('\n')).unwrap_or(after);
    }
    for _ in 0..2 {
        before = without_last_newline(before);
    }
    Ok([before, after].concat())
}

/// 段落的原文，包含標記；沒有段落或標記壞掉時是 `None`。
pub fn segment(file: &str) -> Option<&str> {
    find(file).ok()?.map(|segment| &file[segment.range])
}

/// 兩個標記中間的文字；沒有段落或標記壞掉時是 `None`。
pub fn text(file: &str) -> Option<&str> {
    find(file).ok()?.map(|segment| segment.text.trim())
}

/// 差異裡的一行。
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Line {
    pub kind: LineKind,
    pub text: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum LineKind {
    Same,
    Old,
    New,
}

/// 逐行比較。改掉的地方先列舊的那幾行，再列新的那幾行。
pub fn compare(old: &str, new: &str) -> Vec<Line> {
    let (old, new): (Vec<&str>, Vec<&str>) = (old.lines().collect(), new.lines().collect());
    // common[i][j]：從舊的第 i 行、新的第 j 行往後，最多有幾行相同。
    let mut common = vec![vec![0; new.len() + 1]; old.len() + 1];
    for i in (0..old.len()).rev() {
        for j in (0..new.len()).rev() {
            common[i][j] = if old[i] == new[j] { common[i + 1][j + 1] + 1 } else { common[i + 1][j].max(common[i][j + 1]) };
        }
    }
    let (mut i, mut j, mut lines) = (0, 0, Vec::new());
    while i < old.len() || j < new.len() {
        let (kind, text) = if i < old.len() && j < new.len() && old[i] == new[j] {
            (i, j) = (i + 1, j + 1);
            (LineKind::Same, old[i - 1])
        } else if i < old.len() && (j == new.len() || common[i + 1][j] >= common[i][j + 1]) {
            i += 1;
            (LineKind::Old, old[i - 1])
        } else {
            j += 1;
            (LineKind::New, new[j - 1])
        };
        lines.push(Line { kind, text: text.to_string() });
    }
    lines
}

/// 檔案裡的段落。
struct Segment<'a> {
    /// 從開頭的標記到結尾的標記。
    range: Range<usize>,
    version: u32,
    /// 寫入時記在標記裡的雜湊。
    hash: &'a str,
    /// 兩個標記中間的文字。
    text: &'a str,
}

/// 找出段落。只認在一行開頭的標記：使用者的規則可能只是提到它。
fn find(file: &str) -> Result<Option<Segment<'_>>, &'static str> {
    let (mut starts, mut ends) = (Vec::new(), Vec::new());
    let mut line_start = 0;
    for line in file.split_inclusive('\n') {
        let marker = line.trim_start();
        let at = line_start + line.len() - marker.len();
        if marker.starts_with(START) {
            starts.push((at, marker));
        } else if marker.starts_with(END) {
            ends.push(at);
        }
        line_start += line.len();
    }
    let (start, marker, end) = match (&starts[..], &ends[..]) {
        ([], []) => return Ok(None),
        ([(start, marker)], [end]) if start < end => (*start, *marker, *end),
        ([_], [] | [_]) => return Err("guide.noEnd"),
        ([], [_]) => return Err("guide.noStart"),
        _ => return Err("guide.repeated"),
    };
    let fields = marker[START.len()..].split_once("-->").map(|(fields, _)| fields).ok_or("guide.noVersion")?;
    let mut words = fields.split_whitespace();
    let version = words.next().and_then(|word| word.strip_prefix('v')?.parse().ok());
    let (Some(version), Some(hash)) = (version, words.next()) else { return Err("guide.noVersion") };
    let text = &file[start + START.len() + fields.len() + "-->".len()..end];
    Ok(Some(Segment { range: start..end + END.len(), version, hash, text }))
}

/// 記在標記裡的短雜湊；換行方式與頭尾的空白不算在內。
fn hash(text: &str) -> String {
    let digest = skill_digest(text.trim());
    digest.trim_start_matches("sha256:")[..8].to_string()
}

/// 檔案的換行方式，看第一個換行。
fn newline(file: &str) -> &'static str {
    match file.find('\n') {
        Some(at) if file[..at].ends_with('\r') => "\r\n",
        _ => "\n",
    }
}

fn without_last_newline(text: &str) -> &str {
    text.strip_suffix("\r\n").or(text.strip_suffix('\n')).unwrap_or(text)
}

#[cfg(test)]
mod tests;
