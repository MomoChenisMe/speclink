## ADDED Requirements

### Requirement: 討論還有刀沒轉出時，寫完提案的 agent 算在討論上

寫完提案停下來的 agent，在它寫的那場討論還有刀沒轉出時，SHALL 算在做那場討論，不算在做它最後寫的那個變更。

下列條件都成立時 SHALL 這樣算：

- 標籤同時有 `speclink.change` 與 `speclink.discussion`
- 標籤 `speclink.skill` 是 `speclink-propose`
- 狀態是閒著或做完
- 那場討論的結論還有刀沒轉出，和路線圖「尚未轉出的刀」相同

左欄與終端機卡上方的名稱、左欄的第二行、右欄（`herd-side-detail`）、系統通知（`herd-notifications`）、技能跳窗帶入的對象（`herd-skill-picker`）與 flockbell（`herd-start-work`）SHALL 都照這一條，不各自判斷。

它的標籤 SHALL NOT 因此改變。條件不再成立時，SHALL 在 5 秒內換回標籤上的變更。

讀不到專案的規格，或變更的依賴成環、算不出還剩哪些刀時，SHALL 當成沒有刀剩下。

#### Scenario: 前兩刀寫好了

- **WHEN** `export-plan` 規劃三刀，`t20b` 寫完 `add-export-queue` 與 `add-export-page` 之後停下來
- **THEN** 5 秒內左欄的 `t20b` 寫 `export-plan`，第二行是討論的圖示與第幾輪；右欄是 `export-plan`

#### Scenario: 接著寫下一刀

- **WHEN** 使用者按「寫提案」，`t20b` 開始寫第三刀 `add-export-history`
- **THEN** 變更建立之後，`t20b` 的名稱換成 `add-export-history`，第二行是提案的燈泡

#### Scenario: 最後一刀寫好了

- **WHEN** `t20b` 寫完第三刀停下來，`export-plan` 沒有刀剩下
- **THEN** `t20b` 的名稱仍是 `add-export-history`，右欄可以直接按「開工」

#### Scenario: 寫好時的通知

- **WHEN** 使用者在看瀏覽器，`t20b` 寫完前兩刀停下來
- **THEN** 系統通知的標題是 `export-plan`

#### Scenario: 斷線期間寫好的

- **WHEN** Speclink Herd 和核心斷線，期間 `t20b` 寫完前兩刀停下來，之後重新接上
- **THEN** 系統通知的標題與左欄的 `t20b` 一開始就是 `export-plan`，沒有先寫成 `add-export-page`

#### Scenario: 斷線期間連最後一刀都寫完了

- **WHEN** Speclink Herd 和核心斷線，期間 `t20b` 把 `export-plan` 剩下的刀都轉出並停下來，最後寫的是 `add-export-history`，之後重新接上
- **THEN** 系統通知的標題與左欄的 `t20b` 一開始就是 `add-export-history`，沒有先寫成 `export-plan`

#### Scenario: 剩下的刀在別的地方轉出了

- **WHEN** `t20b` 停在 `export-plan`，另一個 agent 轉出最後一刀
- **THEN** 5 秒內 `t20b` 的名稱換回它最後寫的 `add-export-page`

##### Example: 算在誰身上

`export-plan` 是同一場討論，`t20b` 的標籤是 `speclink.change=add-export-page` 與 `speclink.discussion=export-plan`。

| `speclink.skill` | 狀態 | 沒轉出的刀 | 算在 |
| --- | --- | --- | --- |
| speclink-propose | 做完 | 1 | export-plan |
| speclink-propose | 閒著 | 1 | export-plan |
| speclink-propose | 工作中 | 1 | add-export-page |
| speclink-propose | 在問使用者問題 | 1 | add-export-page |
| speclink-propose | 出錯 | 1 | add-export-page |
| speclink-propose | 做完 | 0 | add-export-page |
| speclink-commit | 做完 | 1 | add-export-page |

## MODIFIED Requirements

### Requirement: 名稱優先取變更或討論

<!-- BEFORE: 標籤有變更時一律以變更當名稱 -->

一列的名稱 SHALL 取下列第一個有值的來源。

agent：

1. 標籤 `speclink.change`
2. 標籤 `speclink.discussion`
3. 標籤 `speclink-herd.task`：agent 自己寫的一句話，用一般字型
4. agent 回報的標題
5. 終端機的標題
6. 開啟時取的 hc 名字
7. 目前執行的程式名稱

一般終端機：

1. 開啟時取的 hc 名字
2. 目前執行的程式名稱

算在討論上的 agent（「討論還有刀沒轉出時，寫完提案的 agent 算在討論上」）SHALL 從第 2 項開始取。

上面都沒有值時，名稱 SHALL 寫種類：agent 寫它的種類，例如「Claude Code」；一般終端機寫「終端機」。

#### Scenario: 剛打開、還不知道程式名稱

- **WHEN** 一般終端機 `t25a` 沒有取名，herdr-core 還沒有回報它目前執行的程式
- **THEN** 它那一列的名稱是「終端機」，不是空白

#### Scenario: 標籤換成別的變更

- **WHEN** `t18k` 的標籤從 `speclink.change=bulk-export` 換成 `speclink.change=add-team-invites`
- **THEN** 它那一列的名稱在 1 秒內換成 `add-team-invites`，編號不變

#### Scenario: 統籌別人的 agent

- **WHEN** Claude Code `t1t2` 回報的標題是「Claude Code」，它執行 `hc label t1t2 speclink-herd.task="統籌三個變更的實作"`
- **THEN** 它那一列的名稱在 1 秒內從「Claude Code」換成「統籌三個變更的實作」，終端機卡上方也是

##### Example: 名稱的來源

| 種類 | 標籤 | 標題 | hc 名字 | 程式 | 名稱 |
| --- | --- | --- | --- | --- | --- |
| agent | `speclink.change=bulk-export`、`speclink.discussion=export-plan` | 匯出改到背景 | （沒有） | claude | bulk-export |
| agent | `speclink.discussion=export-plan` | 匯出改到背景 | （沒有） | claude | export-plan |
| agent | `speclink.change=bulk-export`、`speclink-herd.task=統籌三個變更的實作` | Claude Code | （沒有） | claude | bulk-export |
| agent | `speclink-herd.task=統籌三個變更的實作` | Claude Code | （沒有） | claude | 統籌三個變更的實作 |
| agent | `speclink-herd.task=`（只有空白） | 修正登入頁的錯字 | （沒有） | claude | 修正登入頁的錯字 |
| agent | （沒有） | 修正登入頁的錯字 | login | claude | 修正登入頁的錯字 |
| agent | （沒有） | （沒有） | login | claude | login |
| agent | （沒有） | （沒有） | （沒有） | codex | codex |
| 一般終端機 | `speclink-herd.task=統籌三個變更的實作` | acme-web — zsh | dev-server | zsh | dev-server |
| 一般終端機 | （沒有） | acme-web — zsh | dev-server | zsh | dev-server |
| 一般終端機 | （沒有） | acme-web — zsh | （沒有） | zsh | zsh |

### Requirement: 第二行用圖示與進度寫出做到哪裡

<!-- BEFORE: 標籤同時有變更與討論時一律以變更為準 -->

有在做變更或討論的 agent，左欄的第二行 SHALL 是圖示與進度，不論它的狀態。

| 在做什麼 | 圖示 | 接在圖示後面 | 顏色 |
| --- | --- | --- | --- |
| 討論 | 對話框 | 第幾輪，例如「2 輪」；還沒有回合時沒有 | 桃紫 |
| 正在寫提案，或變更在提案中 | 燈泡 | 任務進度，例如 `0/7` | 主色 |
| 變更在進行中 | 鎚子 | 任務進度，例如 `4/15` | 藍 |
| 變更已就緒 | 勾 | 任務進度，例如 `9/9` | 綠 |

- 變更還沒有任務時，SHALL 只有圖示
- 圖示的形狀與顏色 SHALL 和看板的卡片與欄位相同
- agent 在等使用者或出錯時，圖示與進度 SHALL 換成狀態的顏色
- 螢幕閱讀器 SHALL 念得出每個圖示的意思

標籤同時有變更與討論時 SHALL 以變更為準；算在討論上的 agent（「討論還有刀沒轉出時，寫完提案的 agent 算在討論上」）SHALL 用「討論」那一列。

只標記了討論、寫完提案停下來的 agent 也 SHALL 用「討論」那一列。

#### Scenario: 好幾個 agent 一起實作

- **WHEN** `t18k` 在做進行中的 `bulk-export`，完成 15 項任務中的 4 項；`t19a` 在做進行中的 `add-team-invites`，完成 8 項中的 7 項
- **THEN** `t18k` 的第二行是藍色的鎚子與 `4/15`，`t19a` 的是藍色的鎚子與 `7/8`，都沒有「實作」

#### Scenario: 閒著的 agent

- **WHEN** `t18k` 做完一輪之後閒著，`bulk-export` 完成 15 項任務中的 12 項
- **THEN** 它的圓點是灰色，第二行仍是藍色的鎚子與 `12/15`

#### Scenario: 正在寫提案

- **WHEN** `t19a` 的標籤是 `speclink.discussion=background-exports` 與 `speclink.skill=speclink-propose`，還沒有標記變更
- **THEN** 它的第二行只有燈泡；標記了變更 `add-export-queue`、任務清單也寫好之後，變成燈泡與 `0/7`

#### Scenario: 正在討論

- **WHEN** `t21d` 的標籤是 `speclink.discussion=background-exports` 與 `speclink.skill=speclink-discuss`，討論有 2 個回合
- **THEN** 它的第二行是桃紫色的對話框與「2 輪」

#### Scenario: 寫完一部分的提案

- **WHEN** `t20b` 寫完 `export-plan` 的前兩刀停下來，還有一刀沒轉出，討論有 6 個回合
- **THEN** 它的第二行是桃紫色的對話框與「6 輪」，沒有燈泡

#### Scenario: 品質關卡等使用者選

- **WHEN** `t17p` 在做已就緒的 `bulk-export`，9 項任務都完成，審查與驗證都在進行，它在問使用者問題
- **THEN** 它的第二行是印章、盾牌、`9/9` 與「在問你問題」，整行都是橘色
