## ADDED Requirements

### Requirement: apply-with-worktree 的提交訊息規則

apply-with-worktree 技能的兩處提交 SHALL 用和 commit 技能相同的訊息規則。兩處是建立 worktree 之前的規格提交，與 apply 本體完成之後的收尾提交。

- 主旨：專案的指引檔寫明提交規範時照規範的格式與語言；沒有寫明時用 `speclink(<change-name>): <summary>`。
- 內文：固定含 `Change: <change-name>` 與 `Tasks: <completed>/<total> complete`。
- 技能 SHALL NOT 指定特定的提交規範，例如 Conventional Commits。

主旨規則與內文規則的文字 SHALL 和同一個工具的 commit 技能檔逐字相同。

完整的規則 SHALL 只在收尾提交的步驟寫一次；規格提交的步驟 SHALL 指向它。規格資料夾位於與不位於這個 checkout 的兩種渲染 SHALL 都含完整的規則。

#### Scenario: 專案寫明提交規範

- **WHEN** 專案的 CLAUDE.md 寫明描述用繁體中文的 Conventional Commits，使用者對變更 add-auth 執行 apply-with-worktree，規格文件還沒提交
- **THEN** 規格提交與收尾提交的主旨都照該規範，兩者的內文都含 `Change: add-auth`

#### Scenario: 專案沒有寫明規範

- **WHEN** 專案的指引檔沒有提到提交訊息
- **THEN** 兩處提交的主旨都是 `speclink(<change-name>): <summary>`，不是 Conventional Commits 格式

#### Scenario: 兩個技能的規則逐字相同

- **WHEN** 檢視為同一個工具產生的 commit 與 apply-with-worktree 技能檔，規格資料夾位於或不位於這個 checkout
- **THEN** 兩份技能檔的主旨規則逐字相同，內文規則也逐字相同

#### Scenario: 規格不在這個 checkout

- **WHEN** 以「規格資料夾不在這個 checkout」產生 apply-with-worktree 技能
- **THEN** 收尾提交的步驟含完整的訊息規則；技能檔沒有規格提交的步驟，也沒有指向不存在步驟的句子
