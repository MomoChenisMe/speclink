## MODIFIED Requirements

### Requirement: 內容教 agent 怎麼在 Herdr 裡工作
<!-- BEFORE: 只在 Speclink 的工作開始或換了時標記，不確定是哪一個就不標；其他工作沒有規則 -->

寫入的內容 SHALL 是繁體中文，開頭 SHALL 說明只在 `HC_TERMINAL_ID` 有值時適用，並包含下列各項：

- 收到工作後先用 `hc label` 標記自己在做什麼，再開始做；換了工作就重新標記，並清掉上一件的標籤
- Speclink 的工作標技能與變更或討論；討論的名稱一想好就標，不等記錄建立；還不知道是哪個變更時先只標技能
- 其他工作在 `speclink-herd.task` 寫一句在做什麼，用使用者的語言，一行以內
- 開別的 agent 與長時間執行的指令時，用 `hc run` 開成看得到的終端機；開 agent 時就帶上它要做什麼的標籤
- 用 `hc wait` 等結果
- 不替其他 agent 回答問題或同意權限
- 不結束不是自己開的終端機，不停止或重新啟動 herdr-core

#### Scenario: agent 換了變更

- **WHEN** 使用者在 Herdr 裡的 Claude Code 說「改做 `add-team-invites`」，規則檔已有這一段
- **THEN** 規則指示 agent 先執行 `hc label`，把 `speclink.change` 換成 `add-team-invites` 並清掉 `speclink-herd.task`，再開始做；左欄的那一列隨之改變

#### Scenario: 沒有用 Speclink 的工作

- **WHEN** 使用者在 Herdr 裡的 Claude Code 說「把登入頁的錯字改掉」，規則檔已有這一段
- **THEN** 規則指示 agent 先執行 `hc label "$HC_TERMINAL_ID" speclink.change= speclink.discussion= speclink.skill= speclink-herd.task="修登入頁的錯字"`，再開始改；左欄的名稱是「修登入頁的錯字」

#### Scenario: 還沒有討論記錄

- **WHEN** 使用者送出 `/speclink-discuss 大量匯出要不要放到背景跑？`，agent 決定這場討論叫 `export-plan`，記錄還沒建立
- **THEN** 規則指示 agent 這時就標 `speclink.discussion=export-plan`，左欄的名稱是 `export-plan`

#### Scenario: 不在 Herdr 裡

- **WHEN** 使用者在一般的終端機打開 Claude Code，沒有 `HC_TERMINAL_ID`
- **THEN** 這一段的第一句就指示 agent 略過其餘內容
