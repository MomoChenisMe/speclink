## MODIFIED Requirements

### Requirement: worktree 環境的技能敘述

內嵌 speclink-archive 技能（事實來源 crates/engine/speclink-core/assets/skills/archive.md，經 init 與 update 渲染至工具技能目錄）在規格位於 checkout 的渲染裡 SHALL 敘明：封存於主 checkout 執行；於 linked worktree（speclink/ 分支）內執行封存會被引擎拒絕，應先以 worktree-merge 技能收尾合回主分支再封存。規格不位於 checkout 的渲染（連到遠端的專案、內嵌宿主）SHALL NOT 含這一段：那裡沒有本機的規格資料夾，worktree 的守門不適用。

批次封存的段落（一次給多個名稱、`speclink archive --all`）SHALL 同樣只出現在規格位於 checkout 的渲染；規格不位於 checkout 的渲染 SHALL NOT 含 `speclink archive --all`，因為批次封存在那兩種形態不支援。兩段 SHALL 用原稿既有的條件區塊控制，SHALL NOT 新增渲染選項。這是刻意的變更：變更前兩段出現在每一種渲染；變更後規格位於 checkout 的渲染在這兩段上逐位元不變，規格不位於 checkout 的渲染少了這兩段。

#### Scenario: 技能檔含主 checkout 限定敘述

- **WHEN** 檢視規格位於 checkout 時渲染產出的 speclink-archive 技能檔全文
- **THEN** 內文含「封存於主 checkout 執行」與「worktree 內封存會被引擎拒絕」的敘述，且指路 worktree-merge 技能；批次封存的段落也在

#### Scenario: 規格不位於 checkout 的渲染沒有這兩段

- **WHEN** 以規格不位於 checkout 的設定渲染 speclink-archive 技能（例如內嵌宿主以 `specInCheckout: false` 呼叫 `skills.render('archive', …)`）
- **THEN** 輸出不含主 checkout 與 worktree 的那一段，不含批次封存的段落，也不含字串 `speclink archive --all`

## ADDED Requirements

### Requirement: 封存被拒絕時的技能敘述

speclink-archive 技能的每一種渲染（每一個工具、規格是否位於 checkout、命令列或工具呼叫）SHALL 在執行封存的步驟裡敘明：封存被拒絕，而且原因不是技能已經寫明處理方式的兩種（封存名稱已存在、合併檢查拒絕）時，Agent SHALL 把拒絕的訊息逐字完整放在回答的本文，以引用區塊呈現；只把訊息放進問使用者的問題裡 SHALL NOT 算完成這一步。Agent SHALL 照訊息說的去做，SHALL NOT 自己加上旗標（`--skip-specs`、`--no-validate`、`--mark-tasks-complete`、`--carry-review`、`--carry-verify`）重試來繞過拒絕；旗標只在使用者選了它的時候使用。技能 SHALL NOT 要求分辨拒絕來自引擎的守門還是執行它的宿主的規則：兩者的處理相同。技能的 Guardrails 清單 SHALL 有一條對應的檢查項。這一段的文字 SHALL NOT 使原稿超過既有的強調詞上限。

#### Scenario: 每一種渲染都有這一段

- **WHEN** 檢視 claude、codex 與工具呼叫（規格不位於 checkout）三種渲染產出的 speclink-archive 技能全文
- **THEN** 三者在執行封存的步驟裡都敘明：訊息逐字放在回答本文的引用區塊、照訊息去做、不自己加旗標重試

#### Scenario: 宿主的掛鉤拒絕封存

- **WHEN** Agent 照技能執行封存，工具回 `speclink refused: <一段含檔案路徑、分支與 commit 的原因，以及要先執行的指令>`
- **THEN** Agent 的回答本文以引用區塊逐字列出那段原因，接著照原因裡的指示去做；它沒有改用其他旗標再封存一次

#### Scenario: 引擎的守門拒絕封存

- **WHEN** Agent 照技能執行封存，引擎因為還有未蓋章的工單而拒絕
- **THEN** Agent 以同樣的方式原文轉述訊息並照訊息處理，沒有自己加上 `--carry-review` 或 `--carry-verify`

### Requirement: 文件完成度的確認只看必要的文件

speclink-archive 技能檢查文件完成度的步驟 SHALL 讀 `speclink status --change <name> --json` 每份文件的 `required`（見 verb-contract「status 標示必要的文件」）：`required` 為 `true` 的文件不是 `done` 時，技能 SHALL 列出它們、顯示警告並請使用者確認後才繼續；`required` 為 `false` 的文件不是 `done` 時，技能 SHALL NOT 顯示警告，SHALL NOT 提問。輸出的文件都沒有 `required` 時（連到舊版 Server），技能 SHALL 把每份文件當成必要，行為與變更前相同。完成摘要裡未完成文件的警告 SHALL 只數必要的文件。Guardrails 清單的對應項 SHALL 同步改寫。這是刻意的變更：變更前任何一份不是 `done` 的文件都會觸發確認。

#### Scenario: 沒有 design 的變更不多問

- **WHEN** spec-driven 的變更 add-demo 沒有 design，`status --json` 列 design 為 `status` `ready`、`required` `false`，其餘文件都是 `done`，Agent 照技能封存它
- **THEN** Agent 沒有顯示關於 design 的警告，也沒有問「design 還沒完成，仍要封存嗎？」，直接進到下一步

#### Scenario: 必要的文件沒寫完時照舊確認

- **WHEN** 變更的 `specs` 是 `status` `ready`、`required` `true`
- **THEN** Agent 列出 specs、顯示警告並請使用者確認

##### Example: 各種文件狀態下技能的行為

| 文件 | `status` | `required` | 技能的行為 |
| --- | --- | --- | --- |
| design | `ready` | `false` | 不警告、不問 |
| design | `done` | `false` | 不警告、不問 |
| specs | `ready` | `true` | 警告並請使用者確認 |
| tasks | `blocked` | `true` | 警告並請使用者確認 |
| design | `ready` | 沒有這個鍵 | 警告並請使用者確認（舊版 Server） |

#### Scenario: 舊版 Server 沒有 required

- **WHEN** `status --json` 的文件都沒有 `required`，design 是 `ready`
- **THEN** Agent 照變更前的行為，為 design 顯示警告並請使用者確認
