//! 寫進各 agent 個人規則檔的「Herdr 用法」段落：內容、從檔案看出狀態，以及寫入、換新與移除
//! 之後的新內容。這裡都是純函式，讀寫檔案在 `files`。

pub mod files;

use std::ops::Range;

use serde::Serialize;
use speclink_core::init::skill_digest;
use speclink_core::util::{compare_lines, fence_marker, LineSide};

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
    /// 使用者改過這一段，不論是哪一版寫的。
    pub edited: bool,
    /// 標記壞掉的原因，是介面字典的鍵。
    pub reason: Option<&'static str>,
}

const START: &str = "<!-- SPECLINK-HERD:START";
const END: &str = "<!-- SPECLINK-HERD:END -->";

/// 有些編輯器會加在檔案開頭的記號，畫面上看不到。
const BOM: char = '\u{feff}';

pub fn read(file: &str, edition: &Edition) -> Reading {
    let segment = match find(file) {
        Ok(Some(segment)) => segment,
        Ok(None) => return Reading { state: State::Absent, version: None, edited: false, reason: None },
        Err(reason) => return Reading { state: State::Broken, version: None, edited: false, reason: Some(reason) },
    };
    let edited = segment.hash != hash(segment.text);
    let state = if segment.version > edition.version {
        State::Newer
    } else if edited {
        State::Edited
    } else if segment.version < edition.version {
        State::Outdated
    } else {
        State::Current
    };
    Reading { state, version: Some(segment.version), edited, reason: None }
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
    if before.trim_start_matches(BOM).is_empty() {
        after = after.strip_prefix("\r\n").or(after.strip_prefix('\n')).unwrap_or(after);
    }
    // 先看是不是寫入時加上的 `\n\n`：使用者的檔案以單獨的 `\r` 結尾時，它和後面的 `\n` 看起來像
    // 一個 `\r\n`，但那個 `\r` 不是加上去的。
    before = before.strip_suffix("\n\n").unwrap_or_else(|| without_last_newline(without_last_newline(before)));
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
    let line = |(side, text): (LineSide, &str)| {
        let kind = match side {
            LineSide::Both => LineKind::Same,
            LineSide::Old => LineKind::Old,
            LineSide::New => LineKind::New,
        };
        Line { kind, text: text.to_string() }
    };
    compare_lines(&old, &new).into_iter().map(line).collect()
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

/// 找出段落。只認在一行開頭的標記：使用者的規則可能只是提到它，或在程式碼區塊裡貼了一段範例。
fn find(file: &str) -> Result<Option<Segment<'_>>, &'static str> {
    // 每個標記的位置、那一行從標記開始的文字，以及它前面有幾個圍欄。
    let (mut fences, mut markers) = (Vec::new(), Vec::new());
    let mut line_start = 0;
    for line in file.split_inclusive('\n') {
        let content = line.trim_start_matches(|c: char| c.is_whitespace() || c == BOM);
        if content.starts_with(START) || content.starts_with(END) {
            markers.push((line_start + line.len() - content.len(), content, fences.len()));
        } else {
            fences.extend(fence(content));
        }
        line_start += line.len();
    }
    markers.retain(|&(_, _, passed)| !quoted(&fences[..passed], &fences[passed..]));
    let (starts, ends): (Vec<_>, Vec<_>) = markers.into_iter().partition(|(_, content, _)| content.starts_with(START));
    let (start, marker, end) = match (&starts[..], &ends[..]) {
        ([], []) => return Ok(None),
        ([(start, marker, _)], [(end, ..)]) if start < end => (*start, *marker, *end),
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

/// 程式碼區塊的圍欄。
struct Fence<'a> {
    marks: &'a str,
    /// 只會是開頭：後面寫了語言，或是清單項目的第一行。
    opens: bool,
}

/// 這一行是圍欄的話，讀出它。
fn fence(line: &str) -> Option<Fence<'_>> {
    let mut content = line;
    while let Some(rest) = list_item(content) {
        content = rest;
    }
    let mark = char::from(fence_marker(content)?);
    let info = content.trim_start_matches(mark);
    // 同一行裡又有反引號的是行內的程式碼。
    let fence = Fence { marks: &content[..content.len() - info.len()], opens: content != line || !info.trim().is_empty() };
    (mark == '~' || !info.contains('`')).then_some(fence)
}

/// 清單項目（`- `、`1. `）去掉前面的符號。
fn list_item(line: &str) -> Option<&str> {
    let (mark, rest) = line.split_once([' ', '\t'])?;
    let number = mark.strip_suffix(['.', ')']).is_some_and(|number| number.parse::<u32>().is_ok());
    (number || ["-", "*", "+"].contains(&mark)).then(|| rest.trim_start())
}

/// 前後是這些圍欄的標記，是不是在程式碼區塊裡。
///
/// 前面還有一個區塊開著時，可能是範例，也可能是使用者忘了收尾，後面的圍欄才看得出來：以兩種讀法各讀
/// 一次，在區塊裡的那一種比較正常才算範例。沒收尾、在區塊裡又打開一個都比「以比較長的圍欄收尾」嚴重，
/// 先比前者。分不出來時當成真的，免得認不出自己寫的段落。
fn quoted(before: &[Fence], after: &[Fence]) -> bool {
    let (Some(open), ..) = follow(before, None) else { return false };
    let odd = |open| {
        let (left_open, opened_inside, longer) = follow(after, open);
        (opened_inside + usize::from(left_open.is_some()), longer)
    };
    odd(Some(open)) < odd(None)
}

/// 依序讀這些圍欄，`open` 是一開始就開著的區塊。回傳最後還開著的、有幾次在區塊裡又打開一個，以及有幾次
/// 以比較長的圍欄收尾（可以這樣寫，但通常會一樣長）。
fn follow<'a>(fences: &[Fence<'a>], mut open: Option<&'a str>) -> (Option<&'a str>, usize, usize) {
    let (mut opened_inside, mut longer) = (0, 0);
    for fence in fences {
        match open {
            None => open = Some(fence.marks),
            // 種類不同或比較短的，只是區塊裡的文字。
            Some(marks) if !fence.marks.starts_with(marks) => {}
            Some(_) if fence.opens => opened_inside += 1,
            Some(marks) => {
                longer += usize::from(fence.marks != marks);
                open = None;
            }
        }
    }
    (open, opened_inside, longer)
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
