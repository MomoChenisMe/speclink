use super::*;
use AgentKind::{Antigravity, Claude, Codex, Pi};

// 真的畫面，2026-12-25 從 Claude Code 2.1.358 與 Codex 0.179.0-alpha.5.1 讀出來的（100 × 30），
// 只換掉路徑與用量數字。使用者自己的狀態列與 /buddy 的寵物也在裡面。
macro_rules! sample {
    ($name:literal) => {
        include_str!(concat!("samples/", $name, ".txt"))
    };
}

fn assert_ends(text: &str, agent: AgentKind, expected: &[&str]) {
    let lines = last_lines(text, Some(agent));
    assert!(lines.len() <= LAST_LINES);
    let last: Vec<&str> = lines.iter().rev().take(expected.len()).rev().map(String::as_str).collect();
    assert_eq!(last, expected);
}

#[test]
fn claude_codes_input_box_and_everything_below_it_are_left_out() {
    let answered = ["› 處理了 8 秒 · 執行 1 次", "✻ 好"];
    assert_ends(sample!("claude-done"), Claude, &answered);
    assert_ends(sample!("claude-shell"), Claude, &answered);
    let working = ["· Dilly-dallying… (0s · thinking with low effort)", "  ⎿ \u{a0}Tip: Share Claude Code and earn $10 in usage credits · /passes"];
    assert_ends(sample!("claude-working"), Claude, &working);
    // 打到一半的字有兩行，上面多一行提示。
    let drafting = ["✻ 好", "                                                               ctrl+g to edit in Vim"];
    assert_ends(sample!("claude-draft"), Claude, &drafting);
}

#[test]
fn codex_input_box_and_everything_below_it_are_left_out() {
    let stopped = ["    ▸ Ran touch made2.txt (exit 1)", "■ Conversation interrupted - use /feedback if something went wrong"];
    assert_ends(sample!("codex-done"), Codex, &stopped);
    assert_ends(sample!("codex-draft"), Codex, &stopped);
    let working = ["› 再請求我的允許一次，在沙盒外執行 touch made2.txt", "• Working (1s • esc to interrupt)"];
    assert_ends(sample!("codex-working"), Codex, &working);
}

#[test]
fn a_question_at_the_bottom_stays() {
    // 狀態還沒跟上時，也不能把問題砍掉。
    let questions = [(sample!("claude-allow"), Claude), (sample!("claude-question"), Claude), (sample!("codex-allow"), Codex)];
    for (text, agent) in questions {
        assert_eq!(last_lines(text, Some(agent)), last_lines(text, None));
    }
    assert_ends(sample!("claude-question"), Claude, &["    3. Type something else", "  ↑/↓ to navigate · enter to select · esc to cancel"]);
    let codex = ["  3. No, and tell Codex what to do differently (esc)", "  Press enter to confirm or esc to cancel"];
    assert_ends(sample!("codex-allow"), Codex, &codex);
}

#[test]
fn a_screen_without_a_known_input_box_keeps_its_last_six_lines() {
    let screens = [
        // 送出去的話後面還有回答，沒有輸入框。
        "› 修好了嗎\n\n• 修好了 5 個\n",
        "❯ 修好了嗎\n\n✻ 修好了 5 個\n",
        // 只有一條線，或兩條線之間不是輸入框。
        "──────────────\n❯ 1. 朋友\n  2. 大家\n",
        "──────────────\n 計畫\n──────────────\n❯ 1. 好\n",
        "❯",
        "›",
        "──────────────\n──────────────",
        "",
    ];
    for text in screens {
        let whole = last_lines(text, None);
        for agent in [Claude, Pi, Antigravity] {
            assert_eq!(last_lines(text, Some(agent)), whole, "{agent:?}：{text}");
        }
    }
    let answered = "› 修好了嗎\n\n• 修好了 5 個\n";
    assert_eq!(last_lines(answered, Some(Codex)), ["› 修好了嗎", "• 修好了 5 個"]);
}

#[test]
fn a_shell_prompt_is_not_an_input_box() {
    let shell = "❯ npm test\n修好了 5 個\n› \n──────────────\n❯ ls\n──────────────\n  a.txt\n";
    assert_eq!(last_lines(shell, None), ["❯ npm test", "修好了 5 個", "› ", "❯ ls", "  a.txt"].map(str::trim_end));
}

#[test]
fn blank_lines_and_frames_do_not_count() {
    let text = "line 1\nline 2\n\nline 3\r\n  修好了 5 個  \n╭──────╮\n│ > 補測試 │\n╰──────╯\n\t\nline 6\n  ? for shortcuts\n\n\n";
    // 縮排留著，才看得出層次。
    assert_eq!(last_lines(text, None), ["line 2", "line 3", "  修好了 5 個", "│ > 補測試 │", "line 6", "  ? for shortcuts"]);
    assert_eq!(last_lines("  \n", None), [""; 0]);
}
