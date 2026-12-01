## Why

設計文件的「Open Questions」是寫下待決問題的地方，但引擎沒有把它當成資料：範本沒有這一段，只有產出流程的說明提到它；說明沒有規定標題不翻譯；也沒有任何動詞回報還有幾個問題沒決定。內嵌引擎的宿主做了「提案的人看得到工程師端的問題」之後，只能自己讀每個進行中變更的設計全文、自己找標題、自己數清單（討論 embedded-host-needs-13 的 J10）。標題一旦被模型翻譯，宿主就數不到；沒有這一段時也分不出「沒有問題」和「沒寫」。

問題數是文件內容的摘要，和任務數、提案 Why 的第一行同一類，引擎本來就在算這一類的值。這個變更把它補齊：範本給固定的段落，說明寫明標題照原樣寫，動詞回報數量。

目標使用者有兩種：把引擎內嵌進自己後端、經動詞組出大綱畫面的整合者；以及透過 AI agent 寫設計文件的開發者，和在畫面上追問題的 PM 與 PO。對應的階段是 propose 與 ingest（寫設計文件時），以及 apply 期間的追蹤（讀清單與單筆變更時）。

掃過的相關正式規格：workflow-schemas（內建產出流程的範本與說明）、verb-contract（清單的詳細輸出、單筆變更的輸出）、client-protocol（變更清單的回應型別）、user-documentation（動詞參考文件與 SDK 文件）、change-analysis（分析器不讀 Open Questions）、desktop-app（詳情頁認得這個標題，照一般段落顯示）、store-port-contract（契約不含歷史查詢，維持不變）。沒有一份涵蓋「設計文件的待決問題數」。

同一個討論的另外兩項（J11 讀文件的修改記錄、J12 規格差異被別人改過）結論是引擎不做，由宿主用自己保存的每版記錄處理；這個變更只在 SDK 文件補一句說明。

## What Changes

- **設計範本多一段**：兩種內建產出流程（spec-driven、no-spec-change）共用的設計範本，結尾加 `## Open Questions` 與一行註解：一題一個清單項目；沒有問題時寫一句話，不寫清單項目。
- **說明寫明標題不翻譯**：兩種內建產出流程的提案說明與設計說明各加一句：範本與說明列出的二級標題照原樣用英文寫，標題底下的內文才用專案的語言。提案一起加，因為引擎本來就靠 `## Why` 這個標題產生清單的摘要與 `whyExcerpt`，同樣沒有明文保證。
- **動詞回報問題數**：`speclink list --json --detail` 的每個變更與 `speclink show <變更> --json` 多一個選填的鍵 `openQuestions`（整數）。
  - 規則：找設計文件第一個標題是 `## Open Questions` 的段落，數最上層的清單項目。巢狀的子項目、圍欄程式碼區塊裡的行與 HTML 註解裡的行不算。
  - 沒有設計文件、設計文件沒有這一段，或變更的 metadata 讀不出來時，這個鍵不出現，不用 null。有這一段而沒有清單項目時是 0。
  - `show` 用名稱讀到已封存的變更時照同一規則。
  - 只回數量。問題的文字仍從 `show --json` 既有的 `design` 鍵讀設計全文。
- **連線協定**：變更清單的回應項目多一個同名的選填欄位。連到遠端的 CLI 的輸出與本機相同。
- **文件**：動詞參考文件（中英兩版）寫明 `openQuestions` 的規則；SDK 文件（中英兩版）在「在提交函式記下最後一次寫入」那一段補一句：要回答「誰在什麼時候改了哪份文件、改了什麼」，在同一個提交函式存每一版的內容、身分、命令與時間，引擎不提供文件的歷史，也不回報規格差異被誰改過。

指令介面沒有新的子指令或旗標，兩個動詞都不讀 stdin，exit code 不變。不新增也不變更任何設定欄位。不改任何技能檔，所以技能的版號不變；propose 與 ingest 兩支技能（claude、codex 與其他工具都一樣）會從 `speclink instructions` 的輸出讀到新的範本與說明。

### 相容性影響

- `--json`：`show <變更> --json` 與 `list --json --detail` 在設計文件有 `## Open Questions` 段落時多出 `openQuestions`；既有的鍵與值不變。不帶 `--detail` 的 `list --json`、正式規格的 `show`、`status --json` 與 `plan --json` 逐位元不變。讀動詞 JSON 的程式若用嚴格的 schema 驗證輸出，要放行新的鍵。
- 人眼輸出：`list` 與 `show` 的人眼輸出逐位元不變。
- `speclink instructions design --json` 的 `template` 與 `instruction` 會變；`speclink instructions proposal --json` 的 `instruction` 會變；`speclink schema fork` 兩種內建產出流程的輸出跟著變。對應的回歸對照同批更新。
- 既有的設計文件不回改、不遷移。已經有這一段的設計文件立刻有值。已知的代價：把「沒有問題」寫成清單項目（例如「- 無。」）的設計文件會算成 1 題；範本的註解引導新的文件不這樣寫，引擎不排除。
- 已經 fork 的自訂產出流程用自己的範本與說明，不會自動多出這一段與這一句；`openQuestions` 只看設計文件的內容，不看產出流程，所以自訂產出流程的設計文件有這個標題時照樣有值。
- 新的 CLI 連到舊的 Server：清單的回應沒有新欄位，`openQuestions` 不出現，指令不失敗。舊的 CLI 與舊的 Desktop 連到新的 Server：多出的欄位被忽略。

### 三種形態

| 項目 | 本機專案 | 連到遠端的 checkout | 內嵌宿主 |
| --- | --- | --- | --- |
| 範本的新段落與說明的新句子 | 可用 | 可用（說明由 Server 端的引擎產生；Server 升級之後才有） | 可用（`dispatch` 執行 instructions 動詞時取得） |
| `show --json` 的 `openQuestions` | 可用 | 可用（CLI 用既有讀到的設計文件算，不改協定，不必等 Server 升級） | 可用（`dispatch` 與掛鉤的讀取函式） |
| `list --json --detail` 的 `openQuestions` | 可用 | 可用；舊版 Server 不送這個欄位時鍵不出現 | 可用（`dispatch`、HTTP 入口的變更清單） |

## Non-Goals (optional)

（design 的 Goals / Non-Goals 會寫，這裡不重複。）

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `workflow-schemas`: 新增需求，規定內建的設計範本含 Open Questions 段落，以及提案與設計的說明寫明二級標題不翻譯
- `verb-contract`: 新增需求，規定 `show --json` 與清單的詳細輸出帶待決問題數，以及它的判定規則與出現條件
- `client-protocol`: 新增需求，規定變更清單的回應項目帶選填的待決問題數，舊 Server 不送時以缺席容錯
- `user-documentation`: 新增需求，規定動詞參考文件說明待決問題數，SDK 文件說明文件的歷史由宿主在提交函式保存

## Impact

- Affected specs: workflow-schemas、verb-contract、client-protocol、user-documentation
- Affected crates and apps: speclink-core、speclink-verbs、speclink-cli、speclink-protocol、speclink-host、speclink-node（只有測試）、apps/desktop 的 Tauri 殼（只補新欄位的字面值，畫面不變）
- 來源：討論 embedded-host-needs-13；它的來源文件在 repo 之外，不隨這個變更提交
- Affected code:
  - Modified:
    - crates/engine/speclink-core/assets/schema/spec-driven/design.template.md
    - crates/engine/speclink-core/assets/schema/spec-driven/fork.schema.yaml
    - crates/engine/speclink-core/assets/schema/no-spec-change/fork.schema.yaml
    - crates/engine/speclink-core/src/workspace/schema.rs
    - crates/engine/speclink-core/src/workspace/instructions.rs
    - crates/engine/speclink-core/src/lifecycle/newcmd.rs
    - crates/engine/speclink-core/src/lifecycle/listing.rs
    - crates/engine/speclink-core/src/lifecycle/discuss.rs
    - crates/engine/speclink-core/src/util.rs
    - crates/adapters/speclink-verbs/src/render/query.rs
    - crates/adapters/speclink-cli/src/verbs/query.rs
    - crates/adapters/speclink-cli/tests/it/show_detail.rs
    - crates/adapters/speclink-cli/tests/it/instructions_policy.rs
    - crates/adapters/speclink-cli/tests/it/remote_verb_parity.rs
    - crates/protocol/speclink-protocol/src/query.rs
    - crates/host/speclink-host/src/documents.rs
    - crates/host/speclink-host/src/http/routes.rs
    - crates/host/speclink-host/src/http/wire.rs
    - crates/host/speclink-host/tests/station_wire.rs
    - crates/host/speclink-host/tests/http_door.rs
    - crates/host/speclink-host/tests/documents.rs
    - crates/host/speclink-host/tests/port_cost.rs
    - crates/adapters/speclink-node/__test__/host.spec.ts
    - apps/desktop/src-tauri/src/remote.rs
    - apps/desktop/src-tauri/tests/it/remote_data.rs
    - docs/verb-contract.md
    - docs/verb-contract.zh-TW.md
    - docs/sdk-node.md
    - docs/sdk-node.zh-TW.md
  - New: (none)
  - Removed: (none)
