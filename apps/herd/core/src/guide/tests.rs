use speclink_core::{init, skills::Tool};

use super::*;

pub(super) const V1: Edition = Edition { version: 1, text: "## 在 Herdr 終端機裡工作\n- 第一條\n" };
pub(super) const V2: Edition = Edition { version: 2, text: "## 在 Herdr 終端機裡工作\n- 第一條\n- 第二條\n" };
pub(super) const V3: Edition = Edition { version: 3, text: "## 在 Herdr 終端機裡工作\n- 只剩一條\n" };

const START: &str = "<!-- SPECLINK-HERD:START";
const END: &str = "<!-- SPECLINK-HERD:END -->";

/// 使用者原本的內容：LF、CRLF、兩種混用、結尾沒有換行、多一個空行、空檔案、只有換行、帶 BOM、
/// 以單獨的 `\r` 結尾（舊的 Mac 換行），以及程式碼區塊有收尾與沒有收尾。
const ORIGINALS: [&str; 16] = [
    "",
    "\n",
    "# 我的規則\n- 用繁體中文\n",
    "# 我的規則\n- 用繁體中文",
    "# 我的規則\n\n\n",
    "# 我的規則\r\n- 用繁體中文\r\n",
    "# 我的規則\r\n- 用繁體中文",
    "# 我的規則\n- 用繁體中文\r\n",
    "# 我的規則\r\n- 用繁體中文\n",
    "\u{feff}# 我的規則\n",
    "\u{feff}",
    "\r",
    "# 我的規則\r- 用繁體中文\r",
    "# 我的規則\n\r",
    "# 我的規則\n```sh\nls\n```\n",
    "# 我的規則\n```sh\nls\n",
];

fn written(file: &str, edition: &Edition) -> String {
    put(file, edition).unwrap()
}

/// 使用者在段落裡加了一行自己的規則。
pub(super) fn with_own_line(file: &str) -> String {
    file.replace("- 第一條", "- 第一條\n- 我自己加的")
}

fn state(file: &str, edition: &Edition) -> State {
    read(file, edition).state
}

#[test]
fn the_segment_is_a_pair_of_markers_with_the_version_and_a_hash() {
    let file = written("", &V1);
    let lines: Vec<&str> = file.lines().collect();
    let hash = lines[0].strip_prefix("<!-- SPECLINK-HERD:START v1 ").and_then(|rest| rest.strip_suffix(" -->")).unwrap();
    assert_eq!(hash.len(), 8);
    assert!(hash.chars().all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase()), "{hash}");
    assert_eq!(&lines[1..], ["## 在 Herdr 終端機裡工作", "- 第一條", END]);
    assert!(file.ends_with("-->\n"), "檔案裡只有這一段，結尾有換行");
}

#[test]
fn each_state_is_read_from_the_file_alone() {
    let (v1, v2, v3) = (written("a\n", &V1), written("a\n", &V2), written("a\n", &V3));
    for (file, expected, version) in [
        ("", State::Absent, None),
        ("a\n", State::Absent, None),
        // 只是提到標記，不在一行的開頭。
        ("標記是 `<!-- SPECLINK-HERD:START v1 3f9a1c07 -->`\n", State::Absent, None),
        (&v2, State::Current, Some(2)),
        (&v1, State::Outdated, Some(1)),
        (&v3, State::Newer, Some(3)),
        (&with_own_line(&v1), State::Edited, Some(1)),
        (&with_own_line(&v2), State::Edited, Some(2)),
        // 比較新的一律當成比較新，不管有沒有改過。
        (&with_own_line(&v3).replace("- 只剩一條", "- 改過"), State::Newer, Some(3)),
    ] {
        let edited = file.contains("- 我自己加的") || file.contains("- 改過");
        assert_eq!(read(file, &V2), Reading { state: expected, version, edited, reason: None }, "{file}");
    }
}

/// 有些編輯器另存時會在檔案開頭加上 BOM。
#[test]
fn a_byte_order_mark_before_the_segment_does_not_hide_it() {
    let file = format!("\u{feff}{}", written("", &V1));
    assert_eq!(state(&file, &V1), State::Current);
    assert_eq!(written(&file, &V2), format!("\u{feff}{}", written("", &V2)));
    assert_eq!(remove(&file).unwrap(), "\u{feff}");
}

/// 規則檔裡可能貼了一整段當範例。
#[test]
fn a_segment_quoted_in_a_code_block_is_not_the_real_one() {
    let sample = written("", &V1);
    for (open, close) in [("```", "```"), ("```md", "````"), ("~~~", "~~~"), ("  ```", "  ```"), ("````\n```", "````")] {
        let quoted = format!("範例：\n{open}\n{sample}{close}\n");
        assert_eq!(state(&quoted, &V1), State::Absent, "{open}");
        assert_eq!(remove(&quoted).unwrap(), quoted, "{open}");
        let both = written(&quoted, &V2);
        assert!(both.starts_with(quoted.trim_end()), "{open}：範例不變");
        assert_eq!(state(&both, &V2), State::Current, "{open}");
        assert_eq!(remove(&both).unwrap(), quoted, "{open}");
    }
}

/// 區塊裡包著別的區塊，或只包著單獨一行圍欄。
const NESTED: [&str; 3] = ["````md\n```sh\nls\n```\n````\n", "````\n```\n````\n", "~~~\n```\n~~~\n"];

/// 範例的前後還有別的程式碼區塊，或範例寫在清單項目、區塊裡的區塊。
#[test]
fn a_quoted_segment_is_recognized_next_to_other_code_blocks() {
    let sample = written("", &V1);
    let quoted = [
        format!("```\n{sample}```\n"),
        format!("```md\n# 整份檔案\n\n{sample}```\n"),
        format!("- 範例：\n- ```\n  {}  ```\n", sample.replace('\n', "\n  ")),
        format!("1. ```md\n   {}   ```\n", sample.replace('\n', "\n   ")),
        format!("````md\n```md\n{sample}```\n````\n"),
        format!("````md\n```sh\nls\n```\n{sample}````\n"),
    ];
    let around = ["", "```\nls\n```\n", "```sh\nls\n```\n", "- ```sh\n  ls\n  ```\n", "```sh\nls\n```\n~~~\nls\n~~~\n"];
    let around = || around.into_iter().chain(NESTED);
    for quoted in &quoted {
        assert_eq!(state(&format!("{quoted}````sh\n少了收尾\n"), &V1), State::Absent, "{quoted}");
        for before in around() {
            for after in around() {
                let file = [before, quoted, after].concat();
                assert_eq!(state(&file, &V1), State::Absent, "{file}");
                assert_eq!(state(&written(&file, &V1), &V1), State::Current, "{file}");
            }
        }
    }
}

/// 用比較長的圍欄收尾也可以：這樣的區塊再多，都不像一個沒收尾的那麼奇怪。
#[test]
fn a_quoted_segment_is_recognized_next_to_blocks_closed_by_a_longer_fence() {
    let sample = written("", &V1);
    let longer = "~~~\nls\n~~~~\n";
    for quoted in [
        format!("```\n{sample}````\n{longer}"),
        format!("```\n{sample}```\n{longer}{longer}{longer}"),
        format!("```\n{sample}````\n````\nls\n`````\n"),
    ] {
        assert_eq!(state(&quoted, &V1), State::Absent, "{quoted}");
        let both = written(&quoted, &V1);
        assert_eq!(remove(&both).unwrap(), quoted);
    }
}

/// 忘了收尾的程式碼區塊在 Markdown 裡一直到下一個圍欄或檔案結尾，但不能因此認不出自己寫的段落。
#[test]
fn a_code_block_that_never_ends_does_not_hide_the_segment() {
    let before = [
        "```\n少了收尾\n",
        "```sh\n少了收尾\n",
        "```\n~~~\n",
        "````\n```\n",
        "~~~\nls\n",
        "- ```sh\n  少了收尾\n",
        "```md\n```sh\nls\n```\n```\n",
    ];
    let after = [
        "",
        "```\nls\n```\n",
        "```sh\nls\n```\n",
        "```\na\n```\n```sh\nb\n```\n",
        "- ```sh\n  ls\n  ```\n",
        "~~~\nls\n~~~\n",
        "```sh\n也少了收尾\n",
        "- ```\n  也少了收尾\n",
    ];
    for before in before {
        for after in after.into_iter().chain(NESTED) {
            let file = format!("{}\n{after}", written(before, &V1));
            assert_eq!(state(&file, &V1), State::Current, "{file}");
            assert_eq!(remove(&file).unwrap(), format!("{before}\n{after}"));
        }
    }
}

/// 前後的程式碼區塊都好好收尾了，不論寫在清單裡，或檔案開頭有 BOM。
#[test]
fn code_blocks_around_the_segment_do_not_hide_it() {
    let blocks = ["```\nls\n```\n", "```sh\nls\n```\n", "- ```sh\n  ls\n  ```\n", "12) ```sh\n    ls\n    ```\n", "\u{feff}```\nls\n```\n"];
    for before in blocks {
        for after in blocks {
            let file = format!("{}\n{after}", written(before, &V1));
            assert_eq!(state(&file, &V1), State::Current, "{file}");
        }
    }
    // 三個反引號寫在同一行裡的不是程式碼區塊。
    let inline = "```ls``` 是一個指令\n";
    assert_eq!(state(&format!("{}```\n", written(inline, &V1)), &V1), State::Current);
}

#[test]
fn line_endings_and_blank_lines_around_the_text_are_not_an_edit() {
    let file = written("a\n", &V2);
    assert_eq!(state(&file.replace('\n', "\r\n"), &V2), State::Current);
    assert_eq!(state(&file.replace(END, &format!("\n{END}")), &V2), State::Current);
}

#[test]
fn a_newer_marker_with_more_fields_is_still_read_as_newer() {
    let file = format!("{START} v9 abcdef01 en -->\ntext\n{END}\n");
    assert_eq!(read(&file, &V2), Reading { state: State::Newer, version: Some(9), edited: true, reason: None });
}

#[test]
fn broken_markers_say_which_problem_it_is_and_are_never_rewritten() {
    let good = written("a\n", &V1);
    for (file, reason) in [
        (good.replace(END, ""), "guide.noEnd"),
        (format!("{END}\n{START} v1 3f9a1c07 -->\n"), "guide.noEnd"),
        (good.replace(START, "<!-- 不見了"), "guide.noStart"),
        (format!("{good}\n{good}"), "guide.repeated"),
        (good.replace(START, &format!("{START} v1 3f9a1c07 -->\n{START}")), "guide.repeated"),
        (good.replace(END, &format!("{END}\n{END}")), "guide.repeated"),
        (format!("{START} -->\ntext\n{END}\n"), "guide.noVersion"),
        (format!("{START} vX 3f9a1c07 -->\ntext\n{END}\n"), "guide.noVersion"),
        (format!("{START} v1 -->\ntext\n{END}\n"), "guide.noVersion"),
        (format!("{START} v1 3f9a1c07\ntext\n{END}\n"), "guide.noVersion"),
        (format!("{START} v99999999999 3f9a1c07 -->\ntext\n{END}\n"), "guide.noVersion"),
    ] {
        assert_eq!(read(&file, &V1), Reading { state: State::Broken, version: None, edited: false, reason: Some(reason) }, "{file}");
        assert_eq!(put(&file, &V1), Err(reason), "{file}");
        assert_eq!(remove(&file), Err(reason), "{file}");
        assert_eq!(put_back(&file, "x"), Err(reason), "{file}");
        assert_eq!(segment(&file), None, "{file}");
    }
}

#[test]
fn writing_updating_and_removing_never_touch_the_rest() {
    for original in ORIGINALS {
        let first = written(original, &V1);
        assert_eq!(state(&first, &V1), State::Current, "{original:?}");
        let own = first.replacen(segment(&first).unwrap(), "", 1);
        let second = written(&first, &V2);
        assert_eq!(state(&second, &V2), State::Current, "{original:?}");
        assert_eq!(second.replacen(segment(&second).unwrap(), "", 1), own, "{original:?}");
        // 移除時連當初加上的空行也拿掉，回到原本的每一個位元組。
        assert_eq!(remove(&second).unwrap(), original, "{original:?}");
    }
}

#[test]
fn the_segment_goes_to_the_end_after_one_blank_line() {
    let segment_of = |file: &str| segment(file).unwrap().to_string();
    for (original, before, after) in [
        ("a\n", "a\n\n", "\n"),
        ("a", "a\n\n", ""),
        ("a\r\n", "a\r\n\r\n", "\r\n"),
        ("a\nb\n", "a\nb\n\n", "\n"),
    ] {
        let file = written(original, &V1);
        assert_eq!(file, format!("{before}{}{after}", segment_of(&file)), "{original:?}");
    }
}

#[test]
fn text_around_the_segment_stays_where_it_is() {
    for newline in ["\n", "\r\n"] {
        let lines = |text: &str| text.replace('\n', newline);
        let file = lines(&format!("前面\n\n{}\n\n後面\n", written("", &V1).trim_end()));
        let updated = written(&file, &V2);
        assert_eq!(updated, lines(&format!("前面\n\n{}\n\n後面\n", written("", &V2).trim_end())));
        assert_eq!(remove(&updated).unwrap(), lines("前面\n\n後面\n"));
    }
}

#[test]
fn the_segment_uses_the_line_endings_of_the_file() {
    let file = written("a\r\nb\r\n", &V1);
    assert_eq!(file.matches('\n').count(), file.matches("\r\n").count(), "{file:?}");
}

#[test]
fn forty_lines_of_own_rules_survive_a_write_and_an_update() {
    let own: String = (1..=40).map(|n| format!("- 規則 {n}\r\n")).collect();
    let updated = written(&written(&own, &V1), &V2);
    assert!(updated.starts_with(&own));
    assert_eq!(updated.matches("規則 ").count(), 40);
}

#[test]
fn removing_from_a_file_without_the_segment_changes_nothing() {
    for original in ORIGINALS {
        assert_eq!(remove(original).unwrap(), original);
    }
}

#[test]
fn a_kept_segment_can_be_put_back_as_it_was() {
    let edited = with_own_line(&written("前面\n", &V1));
    let kept = segment(&edited).unwrap().to_string();
    let replaced = written(&edited, &V2);
    assert_eq!(state(&replaced, &V2), State::Current);
    assert_eq!(put_back(&replaced, &kept).unwrap(), edited);
}

#[test]
fn replaced_lines_are_listed_as_the_old_ones_then_the_new_ones() {
    let marked = |old, new| {
        let mark = |line: Line| match line.kind {
            LineKind::Same => format!(" {}", line.text),
            LineKind::Old => format!("-{}", line.text),
            LineKind::New => format!("+{}", line.text),
        };
        compare(old, new).into_iter().map(mark).collect::<Vec<_>>()
    };
    assert_eq!(marked("a\nb\nc\nd", "a\nB\nC\nd"), [" a", "-b", "-c", "+B", "+C", " d"]);
    assert_eq!(marked("a\r\nb", "a\nb\nc"), [" a", " b", "+c"], "只有換行方式不同不算差異");
    assert_eq!(marked("", "a"), ["+a"]);
    assert_eq!(marked("a", ""), ["-a"]);
}

/// 內容改了卻沒有把版本號加一，已經寫入舊內容的電腦就不會更新。
#[test]
fn the_text_of_each_version_is_fixed() {
    assert_eq!(
        (EDITION.version, hash(EDITION.text).as_str()),
        (2, "eb3ed10b"),
        "內容改了：把 EDITION 的版本號加一，再把這裡換成新的版本號與雜湊"
    );
}

#[test]
fn the_text_tells_agents_how_to_work_inside_herdr() {
    let lines: Vec<&str> = EDITION.text.trim().lines().collect();
    assert!(lines.len() <= 20, "佔用每次對話的空間：{} 行", lines.len());
    // 不在 Herdr 的 agent 看到第一句就略過。
    assert!(lines[1].contains("只在 $HC_TERMINAL_ID 有值時適用"), "{}", lines[1]);
    for part in [
        "hc --skill",
        "hc <指令> --help",
        "收到工作後，先標記自己在做什麼，再開始做；換了工作就重新標記",
        // 每一種都清掉另外兩種：左欄先看變更，再看討論，最後才是那一句，留著舊的就會停在上一件工作。
        r#"變更：hc label "$HC_TERMINAL_ID" speclink.change=<變更> speclink.discussion= speclink.skill=<技能> speclink-herd.task="#,
        r#"討論：hc label "$HC_TERMINAL_ID" speclink.change= speclink.discussion=<討論> speclink.skill=<技能> speclink-herd.task="#,
        r#"其他：hc label "$HC_TERMINAL_ID" speclink.change= speclink.discussion= speclink.skill= speclink-herd.task="<一句話>""#,
        "討論的名稱一想好就標，不等記錄建立",
        "還不知道是哪個變更時，先只標 speclink.skill、清掉其他三個，知道了再補",
        "用使用者的語言寫在做什麼，一行以內",
        "hc run --bg --outlive-parent --name <名稱> --cwd <專案資料夾> --label speclink.change=<變更> --",
        r#"不是做變更時，--label 改用 speclink-herd.task="<一句話>""#,
        // 沒有它的話，Codex 的指令會在 hc 之外執行，標記不到自己。
        "codex --no-daemon",
        "測試、建置、伺服器：hc run --bg --name <名稱> -- <指令>",
        "hc wait",
        "不替別的 agent 回答問題或同意權限",
        "不結束不是你開的終端機",
        "不跑 hc server stop 或 hc server restart",
    ] {
        assert!(EDITION.text.contains(part), "少了：{part}");
    }
    // 第 1 版的這一句讓沒有用 Speclink 的 agent 一直沒有名稱。
    assert!(!EDITION.text.contains("就先不標"), "{}", EDITION.text);
}

/// 引擎更新專案時會移除舊版留下的 `SPECLINK:START` 段落，名稱相近的這一段不能被一起刪掉。
#[test]
fn updating_a_project_with_the_engine_leaves_the_segment_alone() {
    let project = tempfile::tempdir().unwrap();
    let root = project.path();
    init::init(root, &[Tool::Claude, Tool::Codex], false, "speclink").unwrap();
    let ours = written("# 我的規則\n", &EDITION);
    for name in ["CLAUDE.md", "AGENTS.md"] {
        std::fs::write(root.join(name), format!("<!-- SPECLINK:START -->\n舊的\n<!-- SPECLINK:END -->\n{ours}")).unwrap();
    }
    init::update(root, false).unwrap();
    for name in ["CLAUDE.md", "AGENTS.md"] {
        assert_eq!(std::fs::read_to_string(root.join(name)).unwrap(), ours, "{name}");
    }
}
