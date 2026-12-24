## MODIFIED Requirements

### Requirement: commit 確認閘門所見即所簽
<!-- BEFORE: 每次提交都在提交技能內確認；先封存子流程執行後一律再確認一次 -->

內嵌 speclink-commit 技能（事實來源 crates/engine/speclink-core/assets/skills/commit.md，經 init 與 update 渲染至各工具技能目錄）SHALL 規定以下確認流程：commit 訊息 SHALL 於使用者確認之前生成；commit 計畫（分組檔案清單）與 commit 訊息 SHALL 在呼叫確認工具之前以可見文字一次輸出；確認問題的文字 SHALL NOT 指涉對話中未曾輸出的內容。確認 SHALL 可由 speclink-quality 的收尾選項轉交：該處已輸出完整的計畫與訊息、且使用者選了含提交的選項時，技能 SHALL NOT 再次詢問；且 SHALL 沿用該處輸出的訊息；實際的檔案與輸出的不同時，SHALL 輸出更新後的計畫與訊息並重新確認，只有檔案不同使訊息不正確時才改寫訊息。提交 SHALL 只含使用者確認過的檔案，先前已暫存的其他檔案 SHALL NOT 被一起提交。使用者直接執行提交技能時，確認流程 SHALL 維持不變。本能力屬 Speclink 自身延伸；渲染產物內容由 speclink-core 的 render_golden 測試（cargo test）保護，golden 快照更新屬刻意變更。

#### Scenario: 渲染產物將訊息生成排在確認之前

- **WHEN** 執行 speclink init 或 speclink update 渲染 claude 與 codex 工具的技能檔
- **THEN** 產出的 speclink-commit 技能檔 SHALL 將「生成 commit 訊息」步驟置於使用者確認步驟之前，且確認步驟 SHALL 引用先前已輸出的計畫與訊息

#### Scenario: 渲染產物含可見性守則

- **WHEN** 檢視渲染產出的 speclink-commit 技能檔的 Guardrails 段落
- **THEN** 該段落 SHALL 含以下守則：呼叫確認工具前，commit 計畫與 commit 訊息必須已作為可見文字輸出；確認問題不得指涉未曾輸出的內容

#### Scenario: archive 子流程後重新確認

- **WHEN** 使用者於確認閘門選擇 Archive first, then commit together 且 archive 子流程執行完成
- **THEN** 技能檔 SHALL 規定重新輸出更新後的 commit 計畫與含 Archived: yes 的 commit 訊息，並再次經確認工具確認後才執行暫存與提交

#### Scenario: 確認工具不可用時的降級

- **WHEN** 執行環境沒有 AskUserQuestion 工具
- **THEN** 技能檔 SHALL 規定以純文字提出相同的確認問題並等待使用者回覆，且同樣 SHALL 先輸出計畫與訊息後才提問

#### Scenario: 品質關卡轉交的確認

- **WHEN** 使用者在 speclink-quality 的收尾選項看過完整的計畫與訊息並選擇「蓋章＋封存＋提交」，封存後的檔案和輸出的相同
- **THEN** 技能檔 SHALL 規定不再經確認工具詢問，直接逐檔加入暫存區並提交

#### Scenario: 轉交後內容不同

- **WHEN** 確認由 speclink-quality 轉交，而封存後的檔案清單和輸出的不同
- **THEN** 技能檔 SHALL 規定重新輸出計畫與訊息，並經確認工具確認後才提交

#### Scenario: 先前已暫存的檔案不被帶進提交

- **WHEN** 開始提交之前，暫存區已有計畫標為不納入的 src/other.rs，使用者確認提交計畫
- **THEN** 提交不含 src/other.rs，它留在暫存區
