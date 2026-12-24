## Context

2026-12-25 在本機查證的事實：

| agent | 模型 | 思考程度 | 清單 |
| --- | --- | --- | --- |
| Claude Code | `--model` | `--effort`：low、medium、high、xhigh、max | 沒有列出的指令；說明寫可以用 `fable`、`opus`、`sonnet` 這類別名 |
| Codex 0.179 | `-m` | 沒有專用的參數，用 `-c model_reasoning_effort="high"` | `codex debug models`，JSON，每個模型附支援的思考程度 |
| Pi | `--model` | `--thinking`：off、minimal、low、medium、high、xhigh、max | `pi --list-models`；沒登入時印出一段說明 |
| Antigravity | `--model` | `--effort`：none、low、medium、high、xhigh、max | `agy models`，每行是代號、Tab、名稱 |

- Codex 的說明把 `-c` 標成已淘汰，建議用專用的參數或寫進設定檔；`model_reasoning_effort` 目前仍然接受，不認得的鍵會讓它拒絕啟動
- 開啟的參數由 `launch.rs` 的 `differences` 與 `start_args` 組成，參數各自分開交給 shell，不組成一行字
- 重新打開時由 `resume_args` 組成，手上有它關掉之前執行的指令
- 設定檔是 `settings.json` 的 `agents`，代號以文字保存

## Goals / Non-Goals

**Goals:**

- 選一次就記住，每一條開新 agent 的路都照著用
- 模型名稱常變，app 不必跟著更新

**Non-Goals:**

- 換掉正在執行的 agent 的模型：在 agent 裡自己切
- 每個專案或每種技能各記一份：需要時另開變更
- 改 agent 自己的設定檔
- 確認模型能不能用、要多少錢
- 替自己加的 agent 列出這兩項：指令裡已經能帶參數

## Decisions

### D1：參數的寫法放在既有的差異表

`differences` 多兩個欄位：`model` 是參數名稱，`effort` 是把值變成參數的寫法。Codex 的是 `-c` 加上 `model_reasoning_effort="<值>"`，其他是參數名稱加值。`start_args` 把它們放在既有的固定參數之後、第一個指令之前。

思考程度只接受表裡列出的值，不接受自己填。

Codex 的 `-c` 被移除時，會在終端機看到它拒絕啟動的原因；那時只要改差異表的一列。

不採用的做法：寫進 `~/.codex/config.toml`。那會改到使用者在別處開的 Codex。

### D2：設定存在 `agents.models`

`AgentChoices` 多 `models`：以 agent 的代號對應 `{ model?, effort? }`。兩項都沒有時移除那一筆。不認得的代號與值原樣保留，不使用。

### D3：清單由各家的指令取得

`models.rs` 以 agent 的執行環境執行上表的指令，5 秒沒有結果就放棄。每一種各有一個解析函式，看不懂的那一行略過，一行都看不懂時當成取不到。Claude Code 固定列出四個別名：`fable`、`opus`、`sonnet`、`haiku`。

使用者打開那一種 agent 的選單時才執行，結果在這次執行期間記住；重新打開 app 才會再問一次。

不採用的做法：把模型清單寫死在 app 裡。各家每個月都在改。

### D4：重新打開時取自原本的指令

`resume_args` 從關掉之前的指令找出這兩項參數，原樣帶上。找不到時不帶。

### D5：畫面

「＋」的選單在每一種 agent 的那一列多一個子選單，內容是 `ModelPicker`：模型的單選清單、思考程度的單選清單、「自己填」。設定的「Agent」頁在每一種 agent 底下用同一個元件。列上寫出目前選到的，例如「opus・高」。

思考程度用中文寫：無、最少、低、中、高、很高、最高；不在這張表的原樣顯示。

沿用 `DropdownMenu` 的子選單與單選、`Input`、`Button`、`SettingsRow`，不新增 `@speclink/ui` 元件。

## Implementation Contract

**Tauri command**

- `list_models`：`{ agent }`，回傳 `{ models: [{ id, name, efforts? }], efforts: [string] }`；取不到清單時 `models` 是 null
- `set_agent_model`：`{ agent, model: string | null, effort: string | null }`；失敗分 `error.modelName`、`error.effort` 與寫入失敗的原因
- `list_agents` 的每一種多 `model` 與 `effort`

**設定檔**

`settings.json` 的 `agents` 多 `models: { "claude": { "model": "opus", "effort": "high" } }`。沒有這個欄位時是空的。

**怎麼確認完成**

- `cargo test -p speclink-herd-core`：四種 agent 選了一項、兩項、都沒選時的完整參數；沒選時和以前逐字相同；清單的解析、逾時、看不懂；名稱的檢查；重新打開；舊的設定檔
- 測試以假的執行檔回應，不執行使用者的 agent
- `npm test -w apps/herd`：每條需求的情境，加 jest-axe

**範圍**

- 範圍內：四種認得的 agent 的模型與思考程度
- 範圍外：自己加的 agent、正在執行的 agent、子代理的模型

## Risks / Trade-offs

- [各家改了參數或清單的格式] → 差異都在一張表與四個解析函式；清單取不到時仍然可以自己填
- [Codex 移除 `-c`] → 只影響選過思考程度的 Codex；選回「照 agent 的預設」就能開
- [`codex debug models` 是除錯用的指令，隨時會變] → 取不到就當成沒有清單
- [模型名稱變成別的參數] → 拒絕以 `-` 開頭與含有空白的名稱；參數各自分開傳遞
- [Windows 與 Linux] → 執行檔的位置沿用既有的查找；清單的換行以兩種都接受
- [既有輸出的回歸] → 不碰 `speclink` 的輸出、golden 與 CLI 測試

## Open Questions

沒有未決的問題。
