## ADDED Requirements

### Requirement: 選擇按開工時在哪裡做

設定的「Agent」SHALL 有「按『開工』時在哪裡做」，選項是「每次問我」「worktree」「主資料夾」，預設「每次問我」。選擇 SHALL 立刻生效並在重開後保留。

專案沒有開 worktree 流程時，不論怎麼選都 SHALL 在主資料夾做。這項設定 SHALL NOT 影響「全部開工」，它一律用 worktree。

#### Scenario: 固定用 worktree

- **WHEN** 使用者選「worktree」，再到看板按「開工」
- **THEN** 直接開 agent 並建立 worktree，沒有再問

#### Scenario: 固定用主資料夾但有人在用

- **WHEN** 使用者選「主資料夾」，主資料夾裡的 agent 正在實作一個還沒做完的變更，再按另一個變更的「開工」
- **THEN** 沒有開 agent，卡片寫出是哪個變更還沒做完，並提供「用 worktree」

#### Scenario: 舊的設定檔

- **WHEN** 使用者從沒有這項設定的版本更新上來
- **THEN** 選項是「每次問我」，其他設定不變
