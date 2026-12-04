## Context

`@speclink/engine` 給宿主一個現成的 Agent 工具定義：`agentTool`（常數）與 `agentToolDescription({ exclude })`（函式）。兩者的說明文字都由 `crates/adapters/speclink-verbs/src/tool.rs` 的 `tool_description` 產生：走訪和 dispatch 共用的 clap 指令樹，對每個有引擎命令的末端動詞寫一行 `- <用法>: <一行說明>`，用法取自 clap 的 `render_usage()`。clap 把選填旗標收成 `[OPTIONS]`，所以模型看不到旗標名稱。

dispatch 的三個入口——`engine.dispatch`、`host.dispatch`、`beforeCommand` 的 `read`——都先呼叫 `crates/adapters/speclink-node/src/lib.rs` 的 `parse_verb`，它把共用解析 `speclink_verbs::parse` 的每一種失敗（含 `ParseErrorKind::Help`）轉成 `invalid_argv`。這是變更 shared-verb-parsing 的設計 D7 定的，當時沒有寫理由；CLI 不經這條路，它的 `--help` 印到 stdout、exit code 0。

現況的實測（2026-12-04，本機 `engine.dispatch`）：

- `['list', 'specs', '--json']` → `invalid_argv`（unexpected argument）。
- `['show', '--help']`、`['show', '-h']`、`['help', 'show']`、`['discuss', '--help']`、`['--help']` → `invalid_argv`，message 是說明文字。
- `['discuss']`（缺子動詞）→ `invalid_argv`，CLI 對同一串 argv 以 exit code 2 結束；`['--version']` → `invalid_argv`（頂層 `--version` 不在共用解析裡）。
- 對清單裡的每個動詞，`-h` 與 `--help` 的文字相同。

限制：CLI 的 `--help`、usage 行、人眼輸出、`--json` 與 exit code 是既成契約，不能動。來源討論：embedded-agent-spec-lookup（cut 1）。

## Goals / Non-Goals

**Goals:**

- 模型只看工具說明，就知道每個動詞有哪些旗標、哪些旗標要接值。
- 模型查 `--help` 時，宿主收到的是成功的結果，不是錯誤。
- 兩項都只有一個實作落點，三個 dispatch 入口與兩個說明匯出自動一致。

**Non-Goals:**

- 不改 CLI：指令、旗標、`--help` 文字、usage 行（仍是 `[OPTIONS]`）、exit code 都不變。
- 不改共用解析 `speclink_verbs::parse` 的回傳：它照舊把說明文字放在 `ParseError`（`command-runtime` 的正式規格）。
- 不處理 `show` 的 `[ITEM]`：經 dispatch 省略名稱會得到 `Please specify an item name.`，但 usage 顯示成可省略。只有 `show` 如此、錯誤訊息已清楚，來源討論列為暫緩。
- 不列旗標的可選值（例如 `--item-type` 的 `change`、`spec`）：這次只標值的位置，來源討論列為暫緩。
- 不在用法段落加「方括號是選填」之類的圖例句：usage 的寫法是通用慣例，多一句每次呼叫都要送。
- 不新增查詢技能：那是同一份討論的 cut 2（變更 lookup-skill）。
- 否決：只列旗標名稱、不標值的位置——模型分不出 `--item-type` 要接值而 `--json` 不用，仍會組出錯的 argv（多花約 220 字元換掉這個錯）。
- 否決：手寫一張「不列的旗標」清單——不會跟著指令定義更新。
- 否決：維持 `--help` 以錯誤回傳——宿主把正常的查用法顯示成失敗，也和 CLI 的 exit code 0 不一致。

## Decisions

### D1: 用法行的 [OPTIONS] 換成選填旗標清單

落點：`speclink-verbs` 的 `tool.rs`，`verb_line` 產生每一行的地方。`tool_definition()` 與 `tool_description(exclude)` 已經共用它，所以兩個匯出自動一致，Node 這一側不用改程式。

做法：照舊取 clap 的 `render_usage()`（去掉 `Usage:` 與 `speclink `），把其中的 `[OPTIONS]` 換成這個末端動詞的選填旗標清單；清單是空的就把 `[OPTIONS]` 連同一個相鄰的空格去掉。usage 的其餘部分（必填旗標、位置參數、必填群組）原樣保留。

一個旗標進清單的條件（全部成立）：

- 有長名（`get_long()`）。
- 不是必填（`is_required_set()` 為否）——必填的已經在 usage 的其餘部分。
- 不在必填群組裡（例如 `change rank` 的 `--before` 與 `--after`）——群組已經以 `<--before <OTHER>|--after <OTHER>>` 寫在 usage 的其餘部分，再列成選填會重複而且和必填矛盾；clap 判斷要不要寫 `[OPTIONS]` 時也不算這種旗標。
- 沒有隱藏（`is_hide_set()` 為否）。
- 長名不是 `no-color` 或 `help`。
- 不是 D2 判定的「只能在 CLI 執行」的旗標。

寫法：不接值的寫 `[--name]`；接值的寫 `[--name <VALUE>]`，`VALUE` 取 clap 的值名稱（`get_value_names()`），多個值名稱以空格相連。不寫短名、不寫 `...`、不寫可選值與預設值。

順序：和這個動詞 `--help` 的 Options 段相同——依 clap 的顯示順序（`get_display_order()`），相同時依定義順序。不能直接用定義順序：`--no-color` 是全域旗標，在不同動詞的 Options 段出現在不同位置，其他旗標的相對順序以 `--help` 為準。

兩個 stamp 的隱藏 `--stdin` 照舊由 `verb_line` 既有的那段加在行尾，不經這份清單。

- **否決：整行自己組、不用 `render_usage()`**——必填群組（`<--before <OTHER>|--after <OTHER>>`）與多值位置參數的寫法要重做一遍，而且會和 CLI 的 usage 漂移。
- **否決：改 clap 的設定讓 CLI 的 usage 也展開旗標**——會動到 CLI 的 `--help`，那是既成契約。

### D2: 只能在 CLI 執行的旗標由轉換結果判定

`tool.rs` 現有的 `converts(argv)` 回傳布林：解析失敗、轉換報錯、轉換成 `CommandTarget::LocalOnly` 都是 false。它不能直接拿來篩旗標：`list --detail` 單獨用是用法錯誤（必須配 `--json`），會被誤刪。

做法：把判斷拆成三種結果——轉成引擎命令、只能在 CLI 執行（`LocalOnly`）、其他失敗。對每個候選旗標，取這個動詞「能轉成引擎命令的最少 argv」（`minimal_argv_of` 的結果），在後面加上這個旗標（接值的照 `minimal_argv_of` 既有的規則給佔位值：有可選值取第一個，否則 `demo`，要成對的給 `demo=demo`），交給 `parse` 與 `to_command(VerbInputs::default())`：

- 結果是 `LocalOnly` → 不列。
- 其他（轉成命令、解析錯誤、轉換報錯）→ 列出。

`converts` 改成以這個三態函式實作（「是引擎命令」），`minimal_argv_of` 的行為不變。目前只有 `instructions --skill` 會得到 `LocalOnly`（原因 `CliSkillText`）；之後新增這類旗標時，清單自動跟著變。

- **否決：以「加上旗標後 `converts` 為 false」當條件**——會刪掉 `--detail` 這類要配別的旗標才合法的旗標。
- **否決：在各家族的 clap 定義上加標記**——要多維護一份宣告；轉換結果已經是事實的來源。

### D3: 說明文字請求在 parse_verb 回傳成功

落點：`speclink-node` 的 `parse_verb`（`crates/adapters/speclink-node/src/lib.rs`）——三個入口唯一的共用點，不在各入口各寫一次。

做法：`parse_verb` 的回傳多一種「說明文字」：

- `speclink_verbs::parse` 成功 → 動詞（和現在相同）。
- 失敗且 `kind` 是 `ParseErrorKind::Help` → 說明文字（`ParseError.message`，已經沒有 ANSI 色碼與結尾換行）。
- 失敗且 `kind` 是 `Usage` → `invalid_argv`（和現在相同）。

三個呼叫端——`lib.rs` 的 `run_dispatch`、`host.rs` 的 `run` 與 `read`——拿到說明文字時直接回傳成功值 `{ "output": <說明文字> }`，不往下走。這一步在 `command_of`、`through_kit` 與 `read` 的「不是讀取類動詞」檢查之前，所以不會轉換命令、不經宿主套件、不呼叫掛鉤、不碰儲存。`host.rs` 的 `dispatch` 入口在呼叫 `run` 之前已經檢查身分、範圍與 `fields` 的形狀，這個順序不變；`index.js` 對過期的 `read` 的拒絕也在進原生端之前，不變。

`ParseErrorKind::Help` 的範圍由 clap 決定（`e.use_stderr()` 為否）：`--help`、`-h`、`help` 子指令。缺子動詞（`['discuss']`）走 stderr，是 `Usage`，照舊拒絕。共用解析的根指令沒有設版本，所以 `--version` 是不認得的旗標，照舊拒絕。

為什麼不放在別處：

- **否決：改 `speclink_verbs::parse` 讓說明文字變成 `Ok`**——`ParsedVerb` 是「一個動詞」；說明文字不是動詞，`command-runtime` 的正式規格也寫明解析把說明文字交回呼叫端。要不要當成成功是 dispatch 這個入口的決定。
- **否決：放進 `speclink-host`（Rust 的宿主套件）**——宿主套件收的是引擎命令，不收 argv；argv 的解析只在 Node 綁定這一層。
- **否決：在 `index.js` 把特定的 `invalid_argv` 改成成功**——要用訊息文字猜是不是說明文字，而且 Rust 端已經有明確的 `kind`。

### D4: 用法段落改寫說明文字的去向

`tool.rs` 的 `USAGE` 常數裡的這一句：

```
Add --help to a verb to get its arguments; the help text comes back as the error message.
```

改成：

```
Add --help to a verb to get what each argument does; the help text comes back as the "output" of the result.
```

其餘的句子（argv 的寫法、`--stdin`、`--json`、`path` 是儲存的鍵）一個字都不改。動詞那一行已經列出旗標，所以這一句把 `--help` 的用途改成「看每個參數的作用」。

## Implementation Contract

**行為（宿主與模型看到的）**

- `agentTool.description` 與 `agentToolDescription()` 的動詞清單每一行列出選填旗標，沒有任何一行含 `[OPTIONS]`、`--no-color` 或 `--help`。四行的確切文字：
  - `- list [--specs] [--changes] [--sort <SORT>] [--json] [--detail] [--archived]: List changes or specs`
  - `- show [--json] [--item-type <type>] [--deltas-only] [--requirements] [--detail] [ITEM]: Show change or spec content`
  - `- instructions [--change <CHANGE>] [--schema <SCHEMA>] [--json] [ARTIFACT]: Get instructions for an artifact`
  - `- in-progress add <NAME>: Mark a change as in-progress`
- `review stamp` 與 `verify stamp` 兩行含 `[--accept]`、`[--agent <AGENT>]`，行尾照舊有 `--stdin`。
- 動詞的集合與順序、每行冒號後的一行說明、`exclude` 的語意都不變；`agentToolDescription({ exclude })` 留下的行與 `agentTool.description` 的同一行相同。
- `engine.dispatch`、`host.dispatch`、`read` 對要求說明文字的 argv 解析為 `{ output }`（只有這一個欄位），三個入口的值相同；`output` 是共用解析回報的說明文字。對指名動詞或動詞家族的 argv，它等於 CLI 對同一串 argv 的 stdout 去掉結尾換行。
- 用法段落的那一句照 D4 的英文原文。

**介面與資料形狀**

- 對外的 JS 介面沒有新增或改名的匯出；`index.d.ts` 只改註解。
- 成功值：`{ "output": string }`。沒有 `stderr` 欄位、沒有別的鍵。
- Rust 內部：`parse_verb` 的回傳型別改成能表示「動詞／說明文字」兩種成功；三個呼叫端各自處理說明文字那一支。`tool.rs` 多一個三態的判斷函式（引擎命令／只能在 CLI／其他失敗）。兩者都是 crate 內部的，不公開。

**失敗模式**

- 用法錯誤（不認得的旗標、缺必填參數、缺子動詞、`--version`）：照舊 `invalid_argv`，message 是 clap 的錯誤文字。
- `host.dispatch` 的身分、範圍或 `fields` 形狀不合：照舊在解析之前以 `invalid_argv` 拒絕，即使 argv 是 `--help`。
- 過期的 `read`（beforeCommand 已經結束）：照舊以 `invalid_argv` 拒絕，即使 argv 是 `--help`。
- 產生說明時某個候選旗標加上去之後解析失敗或轉換報錯：不是錯誤，照常列出（D2）。

**驗收**

- `cargo test -p speclink-verbs tool` 通過，其中新增的測試：上面四行的確切文字；每一行的旗標清單等於該末端動詞 `render_help()` 的 Options 段去掉 `--no-color`、`--help`、只能在 CLI 執行的旗標與已經寫在 usage 其餘部分的旗標（必填旗標與必填群組裡的旗標，例如 `change depends` 的 `--on`、`change rank` 的 `--before` 與 `--after`）之後的長名與值名稱，順序相同；沒有任何一行含 `[OPTIONS]`；`instructions` 那一行沒有 `--skill`；`list` 那一行有 `--detail`；產生說明之後，動詞樹的 `list` 末端的 `render_usage()` 仍含 `[OPTIONS]`。
- `npm --prefix crates/adapters/speclink-node test` 通過，其中新增或改寫的測試：delta spec「dispatch 的說明文字請求」的每個 scenario 與 Example 表的每一列；「Agent 工具說明列出每個動詞的旗標」的「列出的旗標都被解析接受」；既有的「lists only verbs host.dispatch can parse」在新格式下仍通過。
- `cargo test -p speclink-core --test it render_golden::` 沒有 golden 被改（這個變更不碰技能與人眼輸出）。

**範圍界線**

- 範圍內：`speclink-verbs` 的 `tool.rs`、`speclink-node` 的 `lib.rs` 與 `host.rs`、`index.d.ts` 的註解、Node 的三個測試檔、`docs/sdk-node.md` 與 `docs/sdk-node.zh-TW.md`。
- 範圍外：`speclink-cli`、`speclink-core`、`speclink-host`、`speclink-server`、apps/desktop、技能原稿、`speclink_verbs::parse`、各家族的 clap 定義（不改任何旗標的名稱、說明或隱藏與否）。

## Risks / Trade-offs

- [回歸對照：測試輔助函式依賴舊格式] `tool.rs` 的 `verbs_of`、`agent-tool.spec.ts` 的 `words` 與 `minimalArgv` 以「第一個 `[` 或 `<`」切出動詞的字。新格式下 `[--sort <SORT>]` 以空格切開後第二段 `<SORT>]` 以 `<` 開頭，`minimalArgv` 會把它當成位置參數 → 同批改寫輔助函式：先去掉整組方括號再判斷，切動詞的字時遇到 `-` 開頭也停。`dispatch-contract.spec.ts` 釘住「`--help` 以 `invalid_argv` 拒絕」的那個測試改寫成新行為。
- [回歸對照：golden 與 CLI 測試] 這個變更不碰 `speclink-core` 的渲染與 CLI 的指令樹，render golden 與 CLI 測試不該有任何變動 → 收尾時跑 render golden 確認沒有 golden 被改；`tool.rs` 的新測試確認寫出一行說明之後，共用動詞樹的 usage 仍是 `[OPTIONS]`（旗標只寫進說明的文字，不改指令樹）；CLI 有自己的指令樹，它的 usage 行由 `dispatch-contract.spec.ts` 直接對 CLI 的 stdout 檢查。
- [相容性：依賴 `--help` 會丟錯的宿主] 以 `catch` 取說明文字的宿主會改走成功的那一支 → proposal 的相容性影響與 docs/sdk-node 兩份文件標明這是行為變更；發 minor 版並寫進更新日誌。
- [相容性：自己解析說明字串的宿主] 每一行的用法部分變了 → 文件寫明說明字串是給模型看的文字、格式不是可以解析的契約；動詞的集合請用 `commandNames` 或 `exclude`。
- [說明變長] 全部動詞約多 880 字元（約 12%）→ 宿主可以用 `agentToolDescription({ exclude })` 拿掉不開放的動詞；`--no-color` 與 `--help` 不列，已經是最小的寫法。
- [clap 升級改變顯示順序或值名稱的取法] → 新測試以 clap 自己算出的 `render_help()` 對照每一行，升級後不一致會直接失敗。
- [權限：說明文字不經 beforeCommand] 身分、範圍與 `fields` 合格的呼叫者，即使掛鉤會拒絕它的每一個動詞，也拿得到說明文字 → 不修：說明文字是固定的 CLI 文字，和 CLI 的 `--help` 相同，不含儲存裡的任何資料；這是規格「dispatch 的說明文字請求」刻意的行為（稽核 3.2 的結論）。
- [說明的產生多做約 150 次解析] D2 對每個候選旗標各解析、轉換一次，`agentToolDescription()` 在 debug 建置從約 21 毫秒變成約 45 毫秒（2026-12-04 本機量測）→ 不修：`agentTool` 在載入時只算一次；宿主若每次請求都呼叫 `agentToolDescription`，可以把結果存起來（同一個 `exclude` 的結果不會變）。改成共用一棵解析樹會讓 `parse` 多一個入口，換來的時間不值得（稽核 3.2 的結論）。
- [跨平台] 兩項都是純字串處理，不碰路徑、換行或 git；Windows、macOS、Linux 行為相同。Node 測試比對 CLI 的 stdout 時照既有測試的做法 `trimEnd()`。

## Open Questions

目前沒有未決的問題。
