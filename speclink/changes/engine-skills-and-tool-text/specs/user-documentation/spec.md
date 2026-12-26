## ADDED Requirements

### Requirement: Node SDK 文件說明兩種角色的技能與工具定義

Node SDK 文件（中英兩版）SHALL 以一張表並排說明兩種角色各用哪一組技能與工具定義：

- 在程式碼旁邊、有 `createEngine` 引擎的 Agent：`engine.skills()` 與 `engine.agentTool()`，動詞交給 `engine.dispatch`；
- Server 端、沒有程式碼的 Agent：`skills.render`（`checkout: false`）與 `agentTool`、`agentToolDescription`，動詞交給 `host.dispatch`。

文件 SHALL 有一個完整範例：以 `createEngine` 連到 Server、取得技能與工具定義、把模型的工具輸入交給 `engine.dispatch`。文件 SHALL 說明：兩個入口的 `invocation` 預設不同；`source` 與 `version` 的意義；SDK 不快取也不安裝技能；技能的內容來自你指定的 Server；Server 比套件新時要更新套件；`exclude` 只影響工具說明、不會禁止動詞。文件 SHALL 列出 `dispatch` 沒有的動詞，並說明 `validate` 查出錯誤時照樣回傳報告、不以 Error 拒絕。

#### Scenario: 整合者選對入口

- **WHEN** Agent 與程式碼在使用者電腦、規格在 Server 的整合者，讀 Node SDK 文件（中英任一版）關於 Agent 的段落
- **THEN** 表格指向 `engine.skills()` 與 `engine.agentTool()`，並說明 `agentTool` 沒有需要 checkout 的動詞

#### Scenario: 範例可以執行

- **WHEN** 整合者照貼完整範例，換上自己的程式碼資料夾、網址與 token
- **THEN** 程式取得技能與工具定義，並執行一個動詞成功
