//! 討論結論的分刀解析（plan-unpromoted-cuts design D1）：Decision 欄位裡以粗體刀編號
//! 開頭的頂層列點為一把刀。`plan`、server 的討論詳情回應與桌面詳情頁都讀這一份
//! （discussion-cuts-from-engine），前端不另做判定。純函式，不做 I/O。

use super::{DECISION_LABEL, DEFERRED_LABEL, REJECTED_LABEL};
use regex::Regex;
use serde::Serialize;
use std::sync::LazyLock;

/// 結論裡規劃的一把刀。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cut {
    /// 刀編號的原文（`cut 2`、`第 2 刀`、`刀二`）。
    pub id: String,
    /// 範圍句；沒有時為空字串。
    pub title: String,
    /// 變更名，依出現順序去重。
    pub names: Vec<String>,
    /// 變更名寫在粗體內（``**cut N `change-name`**``）。false 時名稱取自粗體之後，
    /// 可能混有識別字或檔名，無從判定是否已轉出。
    pub names_in_bold: bool,
    /// 首行其餘的說明（刀卡的第一條細線列）：範圍句取自粗體時為粗體之後的全部文字
    /// （去掉開頭冒號、外圍整組括號），否則為第一個「——」之後的文字；沒有時為空字串。
    pub note: String,
    /// 列點首行去掉 `- ` 與頭尾空白的原文——前端以它把刀對回結論裡的那一條列點。
    pub line: String,
}

/// 一份記錄裡的一把刀，連同它在該記錄 `promoted_to` 下的轉出狀態
/// （[`super::record_cuts`]）。欄名沿用 `plan` 的 `unpromotedCuts`。
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RecordCut {
    pub cut: String,
    pub title: String,
    pub note: String,
    pub line: String,
    pub changes: Vec<String>,
    pub changes_in_bold: bool,
    /// [`Cut::unpromoted`]。
    pub unpromoted: Vec<String>,
}

impl Cut {
    /// 還不在 `promoted_to` 的變更名，依 `names` 的順序。全部已轉出時為空；變更名不在粗體內時
    /// 也為空——無從判定，不算尚未轉出（與前端 `cutPromotion` 的 unknown 同義）。
    pub fn unpromoted(&self, promoted_to: &[String]) -> Vec<String> {
        if !self.names_in_bold {
            return Vec::new();
        }
        self.names.iter().filter(|n| !promoted_to.contains(n)).cloned().collect()
    }

    /// 這把刀在 `promoted_to` 下的 [`RecordCut`]。
    pub fn record(self, promoted_to: &[String]) -> RecordCut {
        RecordCut {
            unpromoted: self.unpromoted(promoted_to),
            cut: self.id,
            title: self.title,
            note: self.note,
            line: self.line,
            changes: self.names,
            changes_in_bold: self.names_in_bold,
        }
    }
}

/// Decision 欄位到這些標籤行為止。
const NEXT_LABELS: [&str; 5] = [
    "**Rationale**:",
    REJECTED_LABEL,
    DEFERRED_LABEL,
    "**Capture to**:",
    "**Next**:",
];

/// 粗體開頭的刀編號：`cut <編號>`（編號以數字起頭：`cut 3a`；`cutover` 不算）、
/// `第 N 刀`、`刀…`。與 discussionModel.ts 的 `CUT_ID_RE` 同形；`\d` 寫成 `[0-9]`，
/// 因為 Rust 的 `\d` 含全形數字而 JS 的不含。
static CUT_ID: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)^(?:cut\s*[0-9][^\s，,：:（(]*|第\s*[^\s刀]+?\s*刀|刀[^\s，,：:（(]*)").unwrap()
});

/// 反引號片段（含內容為空的）。
static TICKS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"`[^`]*`").unwrap());

/// 反引號片段的內容。
static TICK_CONTENT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"`([^`]+)`").unwrap());

/// 解析結論（[`super::conclusion_text`] 的回傳值）的 Decision 欄位裡的刀，依結論內的順序。
/// 沒有 Decision 欄位或沒有刀時回空。
pub fn parse_cuts(conclusion: &str) -> Vec<Cut> {
    let mut lines = conclusion.lines();
    let Some(first) = lines.find_map(|l| l.strip_prefix(DECISION_LABEL)) else {
        return Vec::new();
    };
    // 標籤行的其餘文字也屬於欄位（與前端 splitLabeledFields 的 `:\s?` 同形）。
    let first = first.strip_prefix(' ').unwrap_or(first);
    // 開著的圍欄符號串；圍欄行與圍欄內的行都不是列點。
    let mut open: Option<&str> = None;
    std::iter::once(first)
        .chain(lines.take_while(|l| !NEXT_LABELS.iter().any(|label| l.starts_with(label))))
        .filter(|line| {
            let fence = fence_of(line);
            match (open, fence) {
                (None, Some((marks, _))) => open = Some(marks),
                (Some(o), Some((marks, info)))
                    if marks.starts_with(&o[..1]) && marks.len() >= o.len() && info.trim().is_empty() =>
                {
                    open = None
                }
                (None, None) => return true,
                _ => {}
            }
            false
        })
        .filter_map(|line| line.strip_prefix("- "))
        .filter_map(cut_of)
        .collect()
}

/// 圍欄行的符號串（3 個以上 ` 或 ~，容忍前導空白）與其後的 info 字串；不是圍欄行時為 None。
/// 與前端 specSections.ts 的 `FENCE_RE` 同形：收尾行要與開頭同字元、長度不短於開頭、
/// 其後沒有 info 字串。
fn fence_of(line: &str) -> Option<(&str, &str)> {
    let t = line.trim_start();
    let mark = t.chars().next().filter(|c| *c == '`' || *c == '~')?;
    let n = t.len() - t.trim_start_matches(mark).len();
    (n >= 3).then(|| t.split_at(n))
}

/// 頂層列點首行（去掉 `- `）為一把刀時回刀。
fn cut_of(item: &str) -> Option<Cut> {
    let line = item.trim();
    let rest = line.strip_prefix("**")?;
    let close = rest.find("**")?;
    let (bold, after) = (&rest[..close], &rest[close + 2..]);
    let plain = TICKS
        .replace_all(bold, " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    let id = CUT_ID.find(&plain)?.as_str();
    let scope = plain[id.len()..]
        .trim_start_matches(|c: char| c.is_whitespace() || ":：、—–-".contains(c))
        .trim();
    let tail = after.trim_start();
    let tail = tail.strip_prefix([':', '：']).unwrap_or(tail).trim();
    // 範圍句取自粗體時粗體之後全部是說明；否則以第一個「——」切範圍句與說明。
    let (title, note) = if !scope.is_empty() {
        (scope, unwrap_parens(tail))
    } else {
        match tail.find("——") {
            Some(i) => (tail[..i].trim(), tail[i + "——".len()..].trim()),
            None => (tail, ""),
        }
    };
    let in_bold = tick_names(bold);
    let names_in_bold = !in_bold.is_empty();
    Some(Cut {
        id: id.to_string(),
        title: title.to_string(),
        names: if names_in_bold { in_bold } else { tick_names(after) },
        names_in_bold,
        note: note.to_string(),
        line: line.to_string(),
    })
}

/// 外圍恰為一整組括號（`（…）`／`(…)`，可巢狀；全形與半形視為同一種）時拿掉，否則原樣。
fn unwrap_parens(text: &str) -> &str {
    let Some(first) = text.chars().next().filter(|c| "（(".contains(*c)) else {
        return text;
    };
    let mut depth = 0usize;
    for (i, c) in text.char_indices() {
        if "（(".contains(c) {
            depth += 1;
        } else if "）)".contains(c) {
            depth -= 1;
            if depth == 0 {
                let end = i + c.len_utf8();
                return if end == text.len() { text[first.len_utf8()..i].trim() } else { text };
            }
        }
    }
    text
}

/// 反引號片段裡的名稱，依出現順序去重；內容含空白的不算（`speclink plan` 這類指令不是變更名）。
fn tick_names(text: &str) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for m in TICK_CONTENT.captures_iter(text) {
        if let Some(name) = tick_name(&m[1]) {
            if !names.iter().any(|n| n == name) {
                names.push(name.to_string());
            }
        }
    }
    names
}

/// 反引號片段的內容是變更名時回名稱：去掉頭尾空白後不是空的、也不含空白。
fn tick_name(content: &str) -> Option<&str> {
    let name = content.trim();
    (!name.is_empty() && !name.contains(char::is_whitespace)).then_some(name)
}

/// [`set_cut_names`] 為什麼不改寫。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SetCutError {
    /// 沒有結論，或結論裡沒有刀。
    NoCuts,
    /// 沒有編號相符的刀；帶出結論裡現有的刀編號，依結論內的順序。
    NotFound(Vec<String>),
    /// 兩把以上的刀編號相符。
    Duplicate,
    /// 那一刀的列點在結論原文裡出現不只一次（例如抄進 HTML 註解、圍欄或 Rationale 之後）：
    /// 分不出哪一行是那一刀。
    RepeatedLine,
    /// 那一刀的列點不是結論原文裡一行 `- ` 起頭的列點（刀寫在標籤行上，或行內夾了 HTML 註解），
    /// 或改寫後解析不回同一把刀：不猜，不改。
    Unlocatable,
}

/// [`set_cut_names`] 的結果：那一刀在呼叫之後的樣子、呼叫之前粗體內的變更名稱（沒有時為空），
/// 與改寫後的整份記錄；名單與粗體內現有的名稱（含順序）相同時 `text` 為 `None`，刀就是原本那一把。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CutRewrite {
    pub cut: Cut,
    pub previous_names: Vec<String>,
    pub text: Option<String>,
}

/// 刀編號的比對形：去掉全部空白、英文字母轉小寫（`Cut 3`、`cut3` 都是 `cut3`）。
fn cut_key(id: &str) -> String {
    id.chars().filter(|c| !c.is_whitespace()).collect::<String>().to_ascii_lowercase()
}

/// 把記錄結論裡編號為 `cut` 的那一刀，粗體內的變更名稱換成 `names`（呼叫端已去重、
/// 已通過變更名稱檢查）。刀的判定就是 [`parse_cuts`]；改寫以它回報的列點原文（[`Cut::line`]）
/// 在 Conclusion 區段原文裡定位，只換掉那一行粗體內的變更名稱片段，其他位元組原樣保留
/// （換行符號跟著原文）。純函式，不做 I/O。
pub fn set_cut_names(record: &str, cut: &str, names: &[String]) -> Result<CutRewrite, SetCutError> {
    let cuts = super::conclusion_body(record).map(|c| parse_cuts(&c)).unwrap_or_default();
    if cuts.is_empty() {
        return Err(SetCutError::NoCuts);
    }
    let key = cut_key(cut);
    let mut hits = cuts.iter().filter(|c| cut_key(&c.id) == key);
    let found = match (hits.next(), hits.next()) {
        (Some(found), None) => found.clone(),
        (Some(_), Some(_)) => return Err(SetCutError::Duplicate),
        (None, _) => return Err(SetCutError::NotFound(cuts.into_iter().map(|c| c.id).collect())),
    };
    let previous_names = if found.names_in_bold { found.names.clone() } else { Vec::new() };
    if found.names_in_bold && found.names == names {
        return Ok(CutRewrite { cut: found, previous_names, text: None });
    }
    let (start, end) = super::section_body_range(record, "Conclusion").expect("a conclusion with cuts has its section");
    let mut offset = start;
    let mut at = None;
    for raw in record[start..end].split_inclusive('\n') {
        if raw.strip_prefix("- ").is_some_and(|rest| rest.trim() == found.line) {
            if at.is_some() {
                return Err(SetCutError::RepeatedLine);
            }
            at = Some(offset);
        }
        offset += raw.len();
    }
    let at = at.ok_or(SetCutError::Unlocatable)?;
    // 那一行去掉 `- ` 與前導空白之後就是 `Cut::line`：以 `**` 起頭、粗體有收尾，
    // 所以行內第一個 `**` 是粗體的開頭，下一個是收尾。
    let open = at + record[at..].find("**").expect("a cut line starts with its bold") + 2;
    let close = open + record[open..].find("**").expect("a cut's bold is closed");
    let list = names.iter().map(|n| format!("`{n}`")).collect::<Vec<_>>().join(" ");
    // 不變量（D2）：再解析時是同一把刀，名單換成新的且在粗體內。
    let same_cut = |c: &Cut| {
        c.id == found.id && c.title == found.title && c.note == found.note && c.names == names && c.names_in_bold
    };
    // `dropped`：要一併移除的標點段（名稱之間第幾段只有標點的文字）。回改寫後的刀與整份記錄；
    // 不變量不成立時為 None。
    let attempt = |dropped: &[usize]| {
        let (mut bold, runs) = without_names(&record[open..close], dropped);
        if !bold.is_empty() {
            bold.push(' ');
        }
        let text = format!("{}{bold}{list}{}", &record[..open], &record[close..]);
        let after: Vec<Cut> = super::conclusion_body(&text).map(|c| parse_cuts(&c)).unwrap_or_default();
        let cut = (after.len() == cuts.len()).then(|| after.into_iter().find(same_cut)).flatten()?;
        Some((cut, text, runs))
    };
    // 名稱之間的每一段標點各自判定：移除它之後 id、title、note 不變才移除，否則留著。
    let mut dropped: Vec<usize> = Vec::new();
    let (mut cut, mut text, runs) = attempt(&dropped).ok_or(SetCutError::Unlocatable)?;
    for run in 0..runs {
        dropped.push(run);
        match attempt(&dropped) {
            Some((c, t, _)) => (cut, text) = (c, t),
            None => {
                dropped.pop();
            }
        }
    }
    Ok(CutRewrite { cut, previous_names, text: Some(text) })
}

/// 粗體去掉變更名稱片段之後的文字：每個拿掉的片段處，兩側的空白併成一個（片段在頭尾時不留），
/// 尾端不留空白；其他文字（含空白的反引號片段）原樣。兩個被拿掉的片段之間不含任何文字或數字字元的
/// 文字（`、`、`, `）是一段標點，依出現順序從 0 編號：編號在 `dropped` 裡的也一併拿掉。
/// 回傳文字與標點段的數量。
fn without_names(bold: &str, dropped: &[usize]) -> (String, usize) {
    let mut out = String::new();
    let mut last = 0;
    let mut name_removed = false;
    let mut runs = 0;
    for m in TICK_CONTENT.captures_iter(bold) {
        if tick_name(&m[1]).is_none() {
            continue;
        }
        let whole = m.get(0).unwrap();
        let between = &bold[last..whole.start()];
        let punctuation_run = name_removed && !between.chars().any(char::is_alphanumeric);
        if !(punctuation_run && dropped.contains(&runs)) {
            push_kept_text(&mut out, between, name_removed);
        }
        runs += usize::from(punctuation_run);
        name_removed = true;
        last = whole.end();
    }
    push_kept_text(&mut out, &bold[last..], name_removed);
    out.truncate(out.trim_end().len());
    (out, runs)
}

/// 把粗體裡留下來的一段文字 `kept` 接到 `out`。這一段前面剛拿掉一個名稱時
/// （`after_removed_name`），拿掉處兩側的空白併成一個；`out` 還是空的就不留空白。
fn push_kept_text(out: &mut String, kept: &str, after_removed_name: bool) {
    if !after_removed_name {
        out.push_str(kept);
        return;
    }
    let kept = kept.trim_start();
    out.truncate(out.trim_end().len());
    if !out.is_empty() && !kept.is_empty() {
        out.push(' ');
    }
    out.push_str(kept);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 一段只含 Decision 欄位的結論：定論句之後一條頂層列點。
    fn decision_with(item: &str) -> String {
        format!("**Decision**: 定案。\n\n- {item}\n")
    }

    fn only_cut(item: &str) -> Cut {
        let cuts = parse_cuts(&decision_with(item));
        assert_eq!(cuts.len(), 1, "{item:?} → {cuts:?}");
        cuts.into_iter().next().unwrap()
    }

    // --- spec「分刀解析」Example 的八列 ---

    #[test]
    fn example_rows_that_are_cuts_with_names_in_bold() {
        // (列點首行, cut, changes, title)
        let rows: &[(&str, &str, &[&str], &str)] = &[
            (
                "**cut 2 `plan-unpromoted-cuts`**: 引擎解析討論結論的分刀列",
                "cut 2",
                &["plan-unpromoted-cuts"],
                "引擎解析討論結論的分刀列",
            ),
            ("**Cut 3a `add-x`**: 範圍——補充說明", "Cut 3a", &["add-x"], "範圍"),
            ("**第 2 刀 `add-y`**", "第 2 刀", &["add-y"], ""),
            ("**刀二 收尾 `add-z`**", "刀二", &["add-z"], "收尾"),
            ("**cut 1 `speclink plan` `add-w`**: 說明", "cut 1", &["add-w"], "說明"),
        ];
        for (item, id, names, title) in rows {
            let cut = only_cut(item);
            assert_eq!(cut.id, *id, "{item}");
            assert_eq!(cut.names, *names, "{item}");
            assert_eq!(cut.title, *title, "{item}");
            assert!(cut.names_in_bold, "{item}");
        }
    }

    #[test]
    fn example_rows_that_are_not_cuts() {
        for item in ["**cutover `add-v`**: 說明", "`add-u` 不以粗體開頭"] {
            assert_eq!(parse_cuts(&decision_with(item)), [], "{item}");
        }
    }

    #[test]
    fn example_row_cut_without_names_in_bold_is_flagged() {
        // 是刀，但粗體內沒有變更名：名稱改取粗體之後，names_in_bold 為 false（plan 不列出）。
        let cut = only_cut("**cut 2 外殼**（`add-x`）");
        assert_eq!(cut.id, "cut 2");
        assert_eq!(cut.title, "外殼");
        assert_eq!(cut.names, ["add-x"]);
        assert!(!cut.names_in_bold);
    }

    // --- Decision 欄位邊界 ---

    #[test]
    fn a_cut_item_after_the_rationale_label_is_not_a_cut() {
        let conclusion = "**Decision**: 定案。\n\n- **cut 1 `add-a`**: 第一刀\n\n\
                          **Rationale**: 理由。\n\n- **cut 2 `add-b`**: 不在 Decision 內\n";
        let cuts = parse_cuts(conclusion);
        assert_eq!(cuts.iter().map(|c| c.id.as_str()).collect::<Vec<_>>(), ["cut 1"]);
    }

    #[test]
    fn a_nested_item_is_not_a_cut() {
        let conclusion = "**Decision**: 定案。\n\n- **cut 1 `add-a`**: 第一刀\n  - **cut 2 `add-b`**: 巢狀\n";
        let cuts = parse_cuts(conclusion);
        assert_eq!(cuts.iter().map(|c| c.id.as_str()).collect::<Vec<_>>(), ["cut 1"]);
    }

    #[test]
    fn a_conclusion_without_a_decision_label_has_no_cuts() {
        let conclusion = "**Rationale**: 理由。\n\n- **cut 1 `add-a`**: 第一刀\n";
        assert_eq!(parse_cuts(conclusion), []);
    }

    #[test]
    fn cuts_keep_their_order_in_the_conclusion() {
        let conclusion = "**Decision**: 定案。\n\n- **cut 1 `add-a`**: 一\n- 一般細節\n- **cut 2 `add-b`**: 二\n";
        let cuts = parse_cuts(conclusion);
        assert_eq!(cuts.iter().map(|c| c.id.as_str()).collect::<Vec<_>>(), ["cut 1", "cut 2"]);
    }

    // --- sharp-edges 稽核（tasks 5.1）：手改討論檔的五種形狀 ---

    #[test]
    fn crlf_line_endings_parse_like_lf() {
        // 判定：無缺口——`str::lines` 去掉行尾 `\r`，標籤、列點與圍欄判定都不受影響。
        let lf = "**Decision**: 定案。\n\n- **cut 1 `add-a`**: 一\n\n**Rationale**: 理由。\n\n- **cut 2 `add-b`**: 二\n";
        let cuts = parse_cuts(&lf.replace('\n', "\r\n"));
        assert_eq!(cuts, parse_cuts(lf));
        assert_eq!(cuts[0].title, "一");
    }

    #[test]
    fn an_unpaired_bold_is_not_a_cut() {
        // 判定：無缺口——找不到收尾 `**` 就不是刀（與前端 indexOf 同形）。
        assert_eq!(parse_cuts(&decision_with("**cut 1 `add-a`: 說明")), []);
    }

    #[test]
    fn an_unclosed_backtick_in_bold_yields_no_name_in_bold() {
        // 判定：無缺口——未閉合的反引號不成名稱，names_in_bold 為 false，plan 不列出。
        let cut = only_cut("**cut 1 `add-a**: 說明");
        assert_eq!(cut.id, "cut 1");
        assert!(!cut.names_in_bold);
    }

    #[test]
    fn a_very_long_item_parses_in_linear_time() {
        // 判定：無缺口——regex crate 保證線性時間，沒有回溯爆炸；長度不設上限。
        let title = "長".repeat(200_000);
        let cut = only_cut(&format!("**cut 1 `add-a`**: {title}"));
        assert_eq!(cut.title.chars().count(), 200_000);
    }

    #[test]
    fn a_change_name_repeated_across_cuts_stays_in_each_cut() {
        // 判定：無缺口——同一刀內去重；兩把刀寫了同一名稱是結論本身的寫法，照實各列一把。
        let conclusion = "**Decision**: 定案。\n\n- **cut 1 `add-a` `add-a`**: 一\n- **cut 2 `add-a`**: 二\n";
        let cuts = parse_cuts(conclusion);
        assert_eq!(cuts[0].names, ["add-a"]);
        assert_eq!(cuts[1].names, ["add-a"]);
    }

    // --- 圍欄：與前端 specSections.ts 的 fenceFlags 同一條收尾規則 ---

    #[test]
    fn a_shorter_fence_inside_a_longer_one_does_not_close_it() {
        let conclusion = "**Decision**: 定案。\n\n````\n```\n- **cut 1 `add-a`**: 範例\n```\n````\n\
                          - **cut 2 `add-b`**: 真的\n";
        let cuts = parse_cuts(conclusion);
        assert_eq!(cuts.iter().map(|c| c.id.as_str()).collect::<Vec<_>>(), ["cut 2"]);
    }

    #[test]
    fn a_tilde_line_does_not_close_a_backtick_fence() {
        let conclusion = "**Decision**: 定案。\n\n```\n~~~\n- **cut 1 `add-a`**: 範例\n```\n\
                          - **cut 2 `add-b`**: 真的\n";
        let cuts = parse_cuts(conclusion);
        assert_eq!(cuts.iter().map(|c| c.id.as_str()).collect::<Vec<_>>(), ["cut 2"]);
    }

    #[test]
    fn a_fence_line_with_an_info_string_does_not_close_a_fence() {
        let conclusion = "**Decision**: 定案。\n\n```\n```rust\n- **cut 1 `add-a`**: 範例\n```\n\
                          - **cut 2 `add-b`**: 真的\n";
        let cuts = parse_cuts(conclusion);
        assert_eq!(cuts.iter().map(|c| c.id.as_str()).collect::<Vec<_>>(), ["cut 2"]);
    }

    // --- 與改版前的前端判定不同、依規格字面的兩處（第 4 刀起前端改讀引擎資料，兩邊一致）---

    #[test]
    fn a_bold_cut_paragraph_outside_a_list_item_is_not_a_cut() {
        // 判定：依規格只認行首 `- ` 的頂層列點；改版前的前端另把列點後的散文段也當刀。
        let conclusion = "**Decision**: 定案。\n\n- **cut 1 `add-a`**: 一\n\n**cut 2 `add-b`**: 散文段\n";
        let cuts = parse_cuts(conclusion);
        assert_eq!(cuts.iter().map(|c| c.id.as_str()).collect::<Vec<_>>(), ["cut 1"]);
    }

    #[test]
    fn a_second_decision_label_does_not_end_the_field() {
        // 判定：依規格 Decision 欄位到下一個 Rationale／Rejected alternatives／Deferred／
        // Capture to／Next 標籤行為止，第二行 `**Decision**:` 不是邊界；改版前的前端只取最後一段。
        let conclusion = "**Decision**: 一\n\n- **cut 1 `add-a`**: 一\n\n**Decision**: 二\n\n- **cut 2 `add-b`**: 二\n";
        let cuts = parse_cuts(conclusion);
        assert_eq!(cuts.iter().map(|c| c.id.as_str()).collect::<Vec<_>>(), ["cut 1", "cut 2"]);
    }

    // --- 轉出判定 ---

    #[test]
    fn unpromoted_lists_the_names_not_in_promoted_to_in_names_order() {
        let cut = only_cut("**cut 1 `add-c` `add-a` `add-b`**: 三個");
        let promoted = ["add-a".to_string()];
        assert_eq!(cut.unpromoted(&promoted), ["add-c", "add-b"]);
        let all = ["add-a".to_string(), "add-b".to_string(), "add-c".to_string()];
        assert!(cut.unpromoted(&all).is_empty());
    }

    #[test]
    fn unpromoted_is_empty_when_the_names_are_not_in_bold() {
        // 粗體內沒有變更名：無從判定，不算尚未轉出。
        let cut = only_cut("**cut 2 外殼**（`add-x`）");
        assert!(cut.unpromoted(&[]).is_empty());
    }

    // --- 首行說明與列點原文（discussion-cuts-from-engine）---

    #[test]
    fn example_rows_carry_note_and_line() {
        // client-protocol「分刀各欄」Example 三列：(列點首行, cut, title, note, changes, changesInBold)
        let rows: &[(&str, &str, &str, &str, &[&str], bool)] = &[
            ("**cut 1 `a`**: 骨架——三種詳情頁改三欄", "cut 1", "骨架", "三種詳情頁改三欄", &["a"], true),
            (
                "**cut 2 外殼**（拆兩個 change：`b` 外殼、`c` 選單）",
                "cut 2",
                "外殼",
                "拆兩個 change：`b` 外殼、`c` 選單",
                &["b", "c"],
                false,
            ),
            ("**cut 3 `d` `e`**: 收尾", "cut 3", "收尾", "", &["d", "e"], true),
        ];
        for (item, id, title, note, names, in_bold) in rows {
            let cut = only_cut(item);
            assert_eq!(cut.id, *id, "{item}");
            assert_eq!(cut.title, *title, "{item}");
            assert_eq!(cut.note, *note, "{item}");
            assert_eq!(cut.names, *names, "{item}");
            assert_eq!(cut.names_in_bold, *in_bold, "{item}");
            assert_eq!(cut.line, *item, "{item}");
        }
    }

    #[test]
    fn note_matches_the_desktop_rows() {
        // 自前端 discussionModel.test.ts 移來的說明列案例（detail-content-redesign、desktop-ui-redesign 真實結論），
        // 加上 desktop-app「分刀列的解析」Example 第 1、4 列原句：
        // (列點首行, note)
        let rows: &[(&str, &str)] = &[
            (
                "**cut 1 `desktop-detail-doc-tree`**: 骨架——三種詳情頁改三欄，九份文件先以現有渲染器落進新骨架",
                "三種詳情頁改三欄，九份文件先以現有渲染器落進新骨架",
            ),
            (
                "**cut 2 `desktop-change-doc-views`**: 變更文件渲染器——提案、設計的新畫法；依賴 cut 1",
                "提案、設計的新畫法；依賴 cut 1",
            ),
            ("**cut 1 `desktop-detail-doc-tree`**: 骨架——三種詳情頁改三欄", "三種詳情頁改三欄"),
            (
                "**cut 2 外殼**（propose 期拆兩個 change：`desktop-shell-redesign` 外殼結構、`desktop-native-menu` 原生選單）",
                "propose 期拆兩個 change：`desktop-shell-redesign` 外殼結構、`desktop-native-menu` 原生選單",
            ),
            // 沒有「——」、範圍句不在粗體內：沒有說明。
            ("**cut 0 `fix-drawer-open-dismisses-overlays`**: 獨立 bug 修，不等換皮（已封存）", ""),
            ("**cut 5 `tray-panel-restyle`**: 系統匣面板，可與 3a、3b、4 並行", ""),
            // 粗體內有範圍詞：外圍整組括號（內含巢狀括號）拿掉。
            (
                "**cut 2 外殼**（propose 期拆三個 change：`desktop-shell-redesign` 外殼結構、\
                 `desktop-notice-relocation` 提示歸位（依賴前者）、`desktop-native-menu` macOS 原生選單（獨立）；三者皆已轉出）",
                "propose 期拆三個 change：`desktop-shell-redesign` 外殼結構、\
                 `desktop-notice-relocation` 提示歸位（依賴前者）、`desktop-native-menu` macOS 原生選單（獨立）；三者皆已轉出",
            ),
            ("**cut 3a 看板**(半形括號說明)", "半形括號說明"),
            // 外圍不是一整組括號：原樣。
            ("**cut 2 外殼**（甲）乙（丙）", "（甲）乙（丙）"),
            // 粗體內有範圍詞：粗體之後的全部文字（去掉開頭冒號）都是說明，「——」不切。
            ("**cut 2 外殼**: 說明——補充", "說明——補充"),
            ("**刀三**：系統匣面板", ""),
            ("**Cut 3a `x-y`**", ""),
        ];
        for (item, note) in rows {
            assert_eq!(only_cut(item).note, *note, "{item}");
        }
    }

    #[test]
    fn line_is_the_first_line_without_the_marker_and_outer_whitespace() {
        let conclusion = "**Decision**: 定案。\n\n- **cut 1 `a`**: 骨架   \n  續行散文。\n";
        let cuts = parse_cuts(conclusion);
        assert_eq!(cuts[0].line, "**cut 1 `a`**: 骨架");
    }

    // --- sharp-edges 稽核（discussion-cuts-from-engine tasks 2.4）：GET /discussions/{slug} 的 cuts
    // 來自 store 裡手改得到的記錄 ---

    #[test]
    fn a_very_long_note_and_line_parse_in_linear_time() {
        // 判定：無缺口——unwrap_parens 單趟掃描、note 與 line 只是複製，回應大小為內容的常數倍；長度不設上限。
        let long = "長".repeat(200_000);
        let cut = only_cut(&format!("**cut 1 外殼**（{long}）"));
        assert_eq!(cut.note.chars().count(), 200_000);
        assert_eq!(cut.line.chars().count(), 200_000 + "**cut 1 外殼**（）".chars().count());
    }

    #[test]
    fn mixed_and_unbalanced_parens_follow_the_desktop_rule() {
        // 判定：無缺口——全形與半形視為同一種括號（與改版前的前端規則相同）；不成對時原樣保留；
        // 切點都落在 char_indices 給的字元邊界，多位元組括號不會 panic。
        for (item, note) in [
            ("**cut 2 外殼**（混用)", "混用"),
            ("**cut 2 外殼**(混用）", "混用"),
            ("**cut 2 外殼**（沒有收尾", "（沒有收尾"),
            ("**cut 2 外殼**（（只收一層）", "（（只收一層）"),
            ("**cut 2 外殼**（）", ""),
        ] {
            assert_eq!(only_cut(item).note, note, "{item}");
        }
    }

    #[test]
    fn an_unpaired_bold_leaves_no_cut_for_the_detail_response() {
        // 判定：無缺口——只有開頭 `**` 的列不成刀（cut_of 找不到收尾即回 None），詳情回應的 cuts 為空。
        assert_eq!(parse_cuts(&decision_with("**cut 1 外殼（`add-a`）")), []);
    }

    #[test]
    fn an_empty_promoted_to_leaves_every_name_in_bold_unpromoted() {
        // 判定：無缺口——promoted_to 為空時粗體內的變更名全部尚未轉出；名稱不在粗體內的刀仍為空（無從判定）。
        assert_eq!(only_cut("**cut 1 `add-a` `add-b`**: 一").record(&[]).unpromoted, ["add-a", "add-b"]);
        assert!(only_cut("**cut 2 外殼**（`add-x`）").record(&[]).unpromoted.is_empty());
    }

    // --- 自前端 discussionModel.test.ts 移來的案例（discussion-cuts-from-engine 移除前端分刀解析時逐列對照）---

    #[test]
    fn desktop_rows_that_are_cuts() {
        // (列點首行, cut, changes, title, changesInBold)
        let rows: &[(&str, &str, &[&str], &str, bool)] = &[
            // desktop-app「分刀列的解析」Example 第 1、4 列原句（第 2、3 列見下方兩列）。
            ("**cut 1 `desktop-detail-doc-tree`**: 骨架——三種詳情頁改三欄", "cut 1", &["desktop-detail-doc-tree"], "骨架", true),
            (
                "**cut 2 外殼**（propose 期拆兩個 change：`desktop-shell-redesign` 外殼結構、`desktop-native-menu` 原生選單）",
                "cut 2",
                &["desktop-shell-redesign", "desktop-native-menu"],
                "外殼",
                false,
            ),
            ("**刀三**：系統匣面板", "刀三", &[], "系統匣面板", false),
            ("**第三刀**：系統匣", "第三刀", &[], "系統匣", false),
            (
                "**cut 2 `desktop-shell-redesign` `desktop-notice-relocation`**: 外殼 7 項",
                "cut 2",
                &["desktop-shell-redesign", "desktop-notice-relocation"],
                "外殼 7 項",
                true,
            ),
            // 粗體之後含空白的反引號片段（指令）不算變更名。
            (
                "**cut 4 設定**（先跑 `speclink plan`，再建 `desktop-settings-mode`）",
                "cut 4",
                &["desktop-settings-mode"],
                "設定",
                false,
            ),
            // 識別籤止於括號；粗體內沒有反引號片段時名稱取自粗體之後。
            ("**刀一（候選 1＋2）**：`KeyLines` 原語＋`DiscussionHead`", "刀一", &["KeyLines", "DiscussionHead"], "（候選 1＋2）", false),
        ];
        for (item, id, names, title, in_bold) in rows {
            let cut = only_cut(item);
            assert_eq!(cut.id, *id, "{item}");
            assert_eq!(cut.names, *names, "{item}");
            assert_eq!(cut.title, *title, "{item}");
            assert_eq!(cut.names_in_bold, *in_bold, "{item}");
        }
    }

    #[test]
    fn desktop_rows_that_are_not_cuts() {
        for item in [
            "**範圍與驗收**：只改 UI 渲染",
            "**cutover 計畫**：切換步驟",
            "**Cut scope**：範圍說明",
            "**`desktop-app`**: 粗體內只有反引號",
            "cut 1 `x`：沒有粗體",
        ] {
            assert_eq!(parse_cuts(&decision_with(item)), [], "{item}");
        }
    }

    #[test]
    fn bullets_other_than_a_dash_are_not_cuts() {
        // desktop-app「分刀列的解析」Example 第 6 列與同類寫法：只認 `- ` 起頭的頂層列點，
        // `*`、`+`、編號列點的刀列不成刀、留在定案細節（與 plan 的 unpromotedCuts 一致）。
        for item in ["* **cut 3 `add-x`**: 範圍", "+ **cut 3 `add-x`**: 範圍", "1. **cut 3 `add-x`**: 範圍"] {
            let conclusion = format!("**Decision**: 定案。\n\n{item}\n");
            assert_eq!(parse_cuts(&conclusion), [], "{item}");
        }
    }

    fn ids_titles_names(conclusion: &str) -> Vec<(String, String, Vec<String>)> {
        parse_cuts(conclusion).into_iter().map(|c| (c.id, c.title, c.names)).collect()
    }

    fn row(id: &str, title: &str, names: &[&str]) -> (String, String, Vec<String>) {
        (id.into(), title.into(), names.iter().map(|n| n.to_string()).collect())
    }

    #[test]
    fn the_detail_content_redesign_conclusion_has_three_cuts() {
        let conclusion = "**Decision**: 變更、討論、已封存三種詳情頁的內容呈現改成手冊式三欄閱讀頁，原始 Markdown 格式與模板不動，分三刀落地。\n\
             - 範圍與驗收：只改 UI 渲染\n\
             - 版面：左欄 240px 文件樹\n\
             - **cut 1 `desktop-detail-doc-tree`**: 骨架——三種詳情頁改三欄，九份文件先以現有渲染器落進新骨架\n\
             \x20 - 文件樹欄（身分區、文件節點、狀態區）\n\
             \x20 - 分頁列退場；已封存詳情頁同步\n\
             - **cut 2 `desktop-change-doc-views`**: 變更文件渲染器——提案、設計的新畫法；依賴 cut 1\n\
             \x20 - 章節白名單與逐項降級規則落在這一刀\n\
             - **cut 3 `desktop-discussion-doc-views`**: 討論文件渲染器——結論分刀卡；最後一刀\n\
             \x20 - desktop-app 討論輪、討論結論、討論詳情頁需求 MODIFIED\n\
             **Rationale**: 手冊頁已經證明三欄閱讀頁成立。\n";
        assert_eq!(
            ids_titles_names(conclusion),
            [
                row("cut 1", "骨架", &["desktop-detail-doc-tree"]),
                row("cut 2", "變更文件渲染器", &["desktop-change-doc-views"]),
                row("cut 3", "討論文件渲染器", &["desktop-discussion-doc-views"]),
            ]
        );
    }

    #[test]
    fn the_desktop_ui_redesign_cuts_take_names_after_a_scoped_bold() {
        let conclusion = "**Decision**: 整個介面重新設計，分七刀落地。\n\
             - 底層不換：React 19＋Tailwind v4\n\
             - **cut 0 `fix-drawer-open-dismisses-overlays`**: 獨立 bug 修，不等換皮（已封存）\n\
             \x20 - openDetail 清掉可取消浮層\n\
             - **cut 2 外殼**（propose 期拆三個 change：`desktop-shell-redesign` 外殼結構、`desktop-notice-relocation` 提示歸位（依賴前者）、`desktop-native-menu` macOS 原生選單（獨立）；三者皆已轉出）\n\
             \x20 - 三平台標題列\n\
             - **cut 3a 看板**（propose 期拆兩個 change：`desktop-board-reskin` 欄與卡、`desktop-list-pages-reskin` 規格／已封存／手冊三頁；皆依賴 desktop-shell-redesign；兩者皆已轉出）\n\
             - **cut 5 `tray-panel-restyle`**: 系統匣面板，可與 3a、3b、4 並行\n";
        assert_eq!(
            ids_titles_names(conclusion),
            [
                row("cut 0", "獨立 bug 修，不等換皮（已封存）", &["fix-drawer-open-dismisses-overlays"]),
                row("cut 2", "外殼", &["desktop-shell-redesign", "desktop-notice-relocation", "desktop-native-menu"]),
                row("cut 3a", "看板", &["desktop-board-reskin", "desktop-list-pages-reskin"]),
                row("cut 5", "系統匣面板，可與 3a、3b、4 並行", &["tray-panel-restyle"]),
            ]
        );
    }

    #[test]
    fn a_cut_item_inside_a_fenced_block_is_not_a_cut() {
        // 與桌面 parseListItems 同一條規則：圍欄內的行不是列點。
        let conclusion = "**Decision**: 定案。\n\n```\n- **cut 1 `add-a`**: 範例\n```\n";
        assert_eq!(parse_cuts(conclusion), []);
    }

    // --- set-cut 的粗體改寫（discuss-set-cut D2）---

    /// 一份有結論的記錄；`decision` 是 Decision 欄位定論句之後的原文。
    fn record(decision: &str) -> String {
        format!(
            "---\ntopic: t\nslug: talk-a\nstatus: promoted\npromoted_to: b\n---\n\n# Discussion: t\n\n\
             ## Context\n\n背景。\n\n## Rounds\n\n### Round 1 — assumptions (2026-01-02)\n\n**Focus**: scope\n\n\
             ## Conclusion\n\n**Decision**: 定案。\n\n{decision}\n**Rationale**: 理由。\n"
        )
    }

    fn names(list: &[&str]) -> Vec<String> {
        list.iter().map(|n| n.to_string()).collect()
    }

    fn rewritten(record: &str, cut: &str, list: &[&str]) -> String {
        set_cut_names(record, cut, &names(list)).unwrap().text.expect("the record is rewritten")
    }

    fn cuts_of(record: &str) -> Vec<Cut> {
        parse_cuts(&super::super::conclusion_body(record).unwrap())
    }

    #[test]
    fn example_rows_of_the_bold_rewrite() {
        // discussion-docs「以 set-cut 動詞改寫結論一刀的變更名稱」Example「粗體的改寫」五列：
        // (執行前的列點首行, <cut>, 名單, 執行後的列點首行)
        let rows: &[(&str, &str, &[&str], &str)] = &[
            ("**cut 3 `name-a`**: 第三刀", "cut 3", &["b", "c", "d"], "**cut 3 `b` `c` `d`**: 第三刀"),
            ("**刀二 收尾 `add-z`**", "刀二", &["add-y"], "**刀二 收尾 `add-y`**"),
            (
                "**cut 2 外殼**（拆兩個 change：`x` 外殼、`y` 選單）",
                "cut 2",
                &["x", "y"],
                "**cut 2 外殼 `x` `y`**（拆兩個 change：`x` 外殼、`y` 選單）",
            ),
            ("**cut 1 `speclink plan` `add-w`**: 說明", "cut 1", &["add-v"], "**cut 1 `speclink plan` `add-v`**: 說明"),
            ("**第 2 刀 `add-y` `add-y2`**", "第 2 刀", &["add-y"], "**第 2 刀 `add-y`**"),
        ];
        for (before, cut, list, after) in rows {
            let out = rewritten(&record(&format!("- {before}\n")), cut, list);
            assert_eq!(out, record(&format!("- {after}\n")), "{before}");
        }
    }

    #[test]
    fn example_rows_of_the_punctuation_between_names() {
        // 同一個 Example 後三列（D2「名稱之間的標點」）：兩個被移除的名稱之間只有標點與空白時一併移除，
        // 除非這會改變那一刀的 id、title 或 note。
        // (執行前的列點首行, 執行後的列點首行)
        let rows: &[(&str, &str)] = &[
            ("**cut 2 `a`、`b`**: 說明", "**cut 2 `x` `y`**: 說明"),
            // 半形逗號原本就是 title：移除會改變它，所以保留。
            ("**cut 2 `a`, `b`**: 說明", "**cut 2 , `x` `y`**: 說明"),
            // 兩個名稱之間有文字：不是標點，留著。
            ("**cut 2 `a` 與 `b`**", "**cut 2 與 `x` `y`**"),
        ];
        for (before, after) in rows {
            let rec = record(&format!("- {before}\n"));
            let old = cuts_of(&rec).remove(0);
            let out = rewritten(&rec, "cut 2", &["x", "y"]);
            assert_eq!(out, record(&format!("- {after}\n")), "{before}");
            let new = cuts_of(&out).remove(0);
            assert_eq!((&new.id, &new.title, &new.note), (&old.id, &old.title, &old.note), "{before}");
        }
    }

    #[test]
    fn each_run_of_punctuation_between_names_is_judged_on_its_own() {
        // 三個名稱、兩段標點：`、` 移除後 title 不變，移除；半形逗號是 title，保留。
        let rec = record("- **cut 2 `a`、`b`, `c`**: 說明\n");
        let old = cuts_of(&rec).remove(0);
        assert_eq!(old.title, ",");
        let out = rewritten(&rec, "cut 2", &["x", "y"]);
        assert_eq!(out, record("- **cut 2 , `x` `y`**: 說明\n"));
        let new = cuts_of(&out).remove(0);
        assert_eq!((&new.id, &new.title, &new.note), (&old.id, &old.title, &old.note));
    }

    #[test]
    fn the_cut_number_matches_ignoring_case_and_whitespace() {
        let rec = record("- **cut 3 `name-a`**: 第三刀\n");
        for given in ["cut 3", "Cut 3", "CUT 3", "cut3", " cut  3 "] {
            let found = set_cut_names(&rec, given, &names(&["b"])).unwrap();
            assert_eq!(found.cut.id, "cut 3", "{given:?}");
        }
    }

    #[test]
    fn a_cut_number_with_no_match_lists_the_cuts() {
        let rec = record("- **cut 1 `add-a`**: 一\n- **cut 2 `add-b`**: 二\n");
        assert_eq!(
            set_cut_names(&rec, "cut 9", &names(&["add-x"])).unwrap_err(),
            SetCutError::NotFound(names(&["cut 1", "cut 2"]))
        );
    }

    #[test]
    fn a_conclusion_without_cuts_or_a_record_without_a_conclusion_has_no_cuts() {
        let no_cut = record("- 一般細節\n");
        assert_eq!(set_cut_names(&no_cut, "cut 1", &names(&["a"])).unwrap_err(), SetCutError::NoCuts);
        let open = "---\nslug: talk-a\nstatus: open\n---\n\n## Conclusion\n\n<!-- Written by `speclink discuss conclude` -->\n";
        assert_eq!(set_cut_names(open, "cut 1", &names(&["a"])).unwrap_err(), SetCutError::NoCuts);
    }

    #[test]
    fn two_cuts_with_the_same_number_are_refused() {
        for decision in ["- **cut 3 `a`**: 一\n- **cut 3 `b`**: 二\n", "- **Cut 3 `a`**: 一\n- **cut3 `b`**: 二\n"] {
            let rec = record(decision);
            assert_eq!(set_cut_names(&rec, "cut 3", &names(&["c"])).unwrap_err(), SetCutError::Duplicate, "{decision}");
        }
    }

    #[test]
    fn the_rewrite_keeps_every_other_cut_and_the_cut_identity() {
        // D2 的不變量：刀的數量與順序不變；其他刀每個欄位不變；被改的刀 id、title、note 不變，
        // names 等於新名單且 names_in_bold 為真。
        let rec = record(
            "- **cut 1 `desktop-detail-doc-tree`**: 骨架——三種詳情頁改三欄\n  - 細節\n\
             - **cut 2 外殼**（propose 期拆兩個 change：`desktop-shell-redesign` 外殼結構、`desktop-native-menu` 原生選單）\n\
             - **cut 3 `name-a`**: 收尾——最後一刀\n",
        );
        let before = cuts_of(&rec);
        for (cut, list) in [("cut 1", &["a1"][..]), ("cut 2", &["x", "y"][..]), ("cut 3", &["b", "c", "d"][..])] {
            let after = cuts_of(&rewritten(&rec, cut, list));
            assert_eq!(after.len(), before.len(), "{cut}");
            for (old, new) in before.iter().zip(&after) {
                if old.id != cut {
                    assert_eq!(new, old, "{cut}: another cut changed");
                    continue;
                }
                assert_eq!((&new.id, &new.title, &new.note), (&old.id, &old.title, &old.note), "{cut}");
                assert_eq!(new.names, names(list), "{cut}");
                assert!(new.names_in_bold, "{cut}");
            }
        }
    }

    #[test]
    fn the_same_list_leaves_the_record_alone() {
        let rec = record("- **cut 3 `b` `c` `d`**: 第三刀\n");
        let found = set_cut_names(&rec, "cut 3", &names(&["b", "c", "d"])).unwrap();
        assert_eq!(found.text, None);
        assert_eq!(found.cut.names, names(&["b", "c", "d"]));
        // 順序不同就是不同的名單。
        assert!(set_cut_names(&rec, "cut 3", &names(&["d", "c", "b"])).unwrap().text.is_some());
        // 名稱寫在粗體之後的刀，名單相同也要改寫：執行後名稱在粗體內。
        let after_bold = record("- **cut 2 外殼**（`x` `y`）\n");
        assert_eq!(rewritten(&after_bold, "cut 2", &["x", "y"]), record("- **cut 2 外殼 `x` `y`**（`x` `y`）\n"));
    }

    #[test]
    fn lines_that_are_not_the_cut_are_never_rewritten() {
        // 圍欄內、巢狀列點與 Rationale 之後的同名行都不是這一刀。
        let decision = "```\n- **cut 3 `name-a`**: 圍欄內\n```\n\n\
                        - **cut 3 `name-a`**: 第三刀\n  - **cut 3 `name-a`**: 巢狀\n";
        let rec = record(decision).replace(
            "**Rationale**: 理由。\n",
            "**Rationale**: 理由。\n\n- **cut 3 `name-a`**: Rationale 之後\n",
        );
        let out = rewritten(&rec, "cut 3", &["b"]);
        assert_eq!(out, rec.replace("- **cut 3 `name-a`**: 第三刀", "- **cut 3 `b`**: 第三刀"));
    }

    #[test]
    fn a_second_copy_of_the_cut_line_in_the_conclusion_is_refused() {
        // 解析器只認得一把刀，但原文裡有另一行逐字相同（HTML 註解、圍欄、Rationale 之後）：
        // 分不出哪一行是那一刀，拒絕，而且不說成編號重複。
        const LINE: &str = "- **cut 3 `name-a`**: 第三刀\n";
        let in_comment = record(&format!("<!--\n{LINE}-->\n{LINE}"));
        let in_fence = record(&format!("```\n{LINE}```\n\n{LINE}"));
        let after_rationale = record(LINE).replace("**Rationale**: 理由。\n", &format!("**Rationale**: 理由。\n\n{LINE}"));
        for rec in [in_comment, in_fence, after_rationale] {
            assert_eq!(cuts_of(&rec).len(), 1, "{rec}");
            assert_eq!(set_cut_names(&rec, "cut 3", &names(&["b"])).unwrap_err(), SetCutError::RepeatedLine, "{rec}");
        }
    }

    #[test]
    fn the_result_carries_the_cut_as_it_reads_after_the_call_and_the_names_it_had() {
        let rec = record("- **cut 3 `name-a`**: 第三刀\n- **cut 4 外殼**（`x`）\n");
        let set = set_cut_names(&rec, "cut 3", &names(&["b", "c"])).unwrap();
        assert_eq!(set.cut.names, names(&["b", "c"]));
        assert!(set.cut.names_in_bold);
        assert_eq!(set.cut.line, "**cut 3 `b` `c`**: 第三刀");
        assert_eq!(set.previous_names, names(&["name-a"]));
        // 名稱原本在粗體之後：粗體內沒有名稱。
        assert!(set_cut_names(&rec, "cut 4", &names(&["x"])).unwrap().previous_names.is_empty());
        // 名單相同：刀就是原本那一把。
        let same = set_cut_names(&rec, "cut 3", &names(&["name-a"])).unwrap();
        assert_eq!((same.cut.names, same.previous_names, same.text), (names(&["name-a"]), names(&["name-a"]), None));
    }

    #[test]
    fn a_crlf_record_keeps_crlf_on_every_line() {
        let rec = record("- **cut 1 `add-a`**: 一\n- **cut 3 `name-a`**: 第三刀\n").replace('\n', "\r\n");
        let out = rewritten(&rec, "cut 3", &["b", "c"]);
        let want = record("- **cut 1 `add-a`**: 一\n- **cut 3 `b` `c`**: 第三刀\n").replace('\n', "\r\n");
        assert_eq!(out, want);
    }

    #[test]
    fn a_cut_on_the_decision_label_line_cannot_be_rewritten_in_place() {
        // 解析器認得標籤行其餘文字裡的刀，但那一行不是 `- ` 起頭的列點：不猜，拒絕。
        let rec = record("").replace("**Decision**: 定案。", "**Decision**: - **cut 1 `add-a`**: 一");
        assert_eq!(cuts_of(&rec).len(), 1);
        assert_eq!(set_cut_names(&rec, "cut 1", &names(&["b"])).unwrap_err(), SetCutError::Unlocatable);
    }
}
