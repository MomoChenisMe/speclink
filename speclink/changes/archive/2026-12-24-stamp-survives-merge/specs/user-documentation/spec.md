## MODIFIED Requirements

### Requirement: workflow 文件載明蓋章前的預防規矩
<!-- BEFORE: 只寫先合進主分支再跑關卡，沒有 worktree 的例外 -->

中英文 workflow 文件的「品質關卡的共同規則」SHALL 載明兩條蓋章前的預防規矩，並各自寫出原因：先把最新的主分支合進來（rebase 或合併）再跑品質關卡——主分支前進時改到變更範圍內的檔，即使合併沒有衝突也會讓章失效；例外是 worktree：以 worktree-merge 技能合併時會核對並沿用章，SHALL 寫明沿用的三種結果（內容沒變、只複查有衝突的檔、不沿用而要重跑）；專案有 CI 時先等 CI 在所有平台通過再蓋章——章凍結範圍內檔案的內容指紋，蓋章後為了 CI 再修任何一行都會讓章失效。同一節 SHALL 說明章失效後重新蓋章要從首輪重跑兩道關卡（工單在蓋章時已刪除），SHALL NOT 寫成只要「再跑一輪」。

#### Scenario: 讀者在共同規則看到兩條預防規矩

- **WHEN** 讀者打開 docs/workflow.zh-TW.md 或 docs/workflow.md 的「品質關卡的共同規則」
- **THEN** 可見「先合進主分支再跑關卡」與「先等 CI 綠再蓋章」兩條規矩，各自附原因，且中英兩版一一對應

#### Scenario: 重蓋成本寫實

- **WHEN** 讀者在同一節查「蓋章後檔案又被改」怎麼辦
- **THEN** 說明寫出重新蓋章要從首輪重跑兩道關卡、原因是工單在蓋章時已刪除，沒有「再跑一輪」的說法

#### Scenario: 讀者查到 worktree 合併後章的去向

- **WHEN** 讀者在 docs/workflow.zh-TW.md 或 docs/workflow.md 查「worktree 內蓋的章合併後還算不算數」
- **THEN** 可見三種結果各自的條件，以及連到遠端的專案不核對的原因，且中英兩版一一對應
