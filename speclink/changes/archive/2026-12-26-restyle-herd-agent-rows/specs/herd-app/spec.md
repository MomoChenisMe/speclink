## MODIFIED Requirements

### Requirement: 每一列顯示編號、狀態與正在做的事
<!-- BEFORE: 第二行一律是正在做的事的文字，工作中的圓點緩慢明暗變化 -->

左欄的 agent SHALL 占兩行，一般終端機 SHALL 只占一行。

| 種類 | 第一行 | 第二行 |
| --- | --- | --- |
| agent | 標誌與粗體的名稱，右邊是 herdr-core 給的編號與狀態圓點 | 有在做變更或討論的是圖示與進度，其他的是正在做的事 |
| 一般終端機 | 圖示與一般粗細的名稱，右邊是 herdr-core 給的編號 | 沒有這一行 |

一般終端機正在做的事 SHALL 寫在名稱的滑鼠提示與這一列的無障礙名稱裡；名稱就是目前執行的程式時 SHALL 只寫一次。

agent 在等使用者或出錯時，第二行 SHALL 接著寫出狀態文字，而且整行用和圓點相同的顏色。其他狀態 SHALL 只有圓點，狀態文字 SHALL 寫在第二行的滑鼠提示與這一列的無障礙名稱裡。第二行是圖示與進度時，正在做的事也 SHALL 寫在這兩個地方。

列太窄時 SHALL 截短名稱、正在做的事，以及圖示與進度；編號、圓點與第二行寫出來的狀態文字 SHALL 完整顯示。

終端機的標籤 `herdr.seen` 或 `flockbell.seen` 等於它目前的 `turn` 時，算使用者看過了。

| herdr-core 回報的狀態 | 文字 | 顏色 | 第二行寫出文字 |
| --- | --- | --- | --- |
| `blocked`，原因是 `permission` | 在等你允許 | 橘 | 是 |
| `blocked`，原因是 `question` | 在問你問題 | 橘 | 是 |
| `blocked`，原因是 `auth` | 在等你登入 | 橘 | 是 |
| `blocked`，沒有原因 | 在等你回答 | 橘 | 是 |
| `working` | 工作中 | 藍 | 否 |
| `done`，使用者還沒看過 | 做完了 | 綠 | 否 |
| `done`，使用者看過了 | 做完了 | 灰 | 否 |
| `error` | 出錯了 | 紅 | 是 |
| `idle` | 閒著 | 灰 | 否 |
| 沒有回報 | 沒有狀態文字與圓點 | 無 | 否 |

#### Scenario: agent 等使用者允許

- **WHEN** agent `t17p` 正在「實作」`bulk-export`，回報 `blocked`，原因是 `permission`
- **THEN** 它的第一行右邊是 `t17p` 與橘色圓點，第二行是「在等你允許」，前面是它的圖示與進度，整行都是橘色

#### Scenario: agent 正在工作

- **WHEN** agent `t18k` 正在「實作」`add-team-invites`，完成 8 項任務中的 4 項，回報 `working`
- **THEN** 它的第一行右邊是 `t18k` 與藍色的轉圈圈，第二行是鎚子與 `4/8`，沒有「實作」與「工作中」；滑鼠停在第二行上看得到這兩個，螢幕閱讀器也念得出來

#### Scenario: 在別的 app 看過做完的 agent

- **WHEN** agent `t18k` 回報 `done`、`turn` 是 12，使用者在 Herdr 裡看了它，標籤變成 `herdr.seen=12`
- **THEN** 它的圓點從綠色變成灰色，滑鼠提示仍寫「做完了」

#### Scenario: 一般的終端機

- **WHEN** 某個終端機裡只有 shell，沒有回報過狀態，開啟時取名為 `dev-server`
- **THEN** 它的列只有一行：終端機的圖示、`dev-server` 與編號，沒有狀態文字與圓點；滑鼠停在名稱上看得到目前執行的程式名稱，螢幕閱讀器也念得出來

#### Scenario: 名稱就是目前執行的程式

- **WHEN** 某個終端機裡只有 `zsh`，開啟時沒有取名，它的列名是 `zsh`
- **THEN** 滑鼠停在名稱上只看到 `zsh`，螢幕閱讀器也只念一次

#### Scenario: 名稱與訊息都很長

- **WHEN** agent `t17p` 的名稱與回報的訊息都超過左欄的寬度，狀態是在問使用者問題
- **THEN** 名稱與訊息被截短，`t17p`、圓點與「在問你問題」都完整，滑鼠停在名稱上看得到全文

### Requirement: 正在做的事優先取 Speclink 的標籤
<!-- BEFORE: 有變更的 agent，情境寫的是左欄第二行顯示「實作」 -->

一列「正在做的事」SHALL 取下列第一個有值的來源。

agent：

1. 標籤 `speclink.skill`：寫成做法的名稱
2. agent 回報的訊息，內容和列的名稱不同時才採用
3. agent 的種類，例如「Claude Code」

一般終端機：

1. 目前執行的程式名稱，和列的名稱不同時才採用
2. 「終端機」

#### Scenario: agent 有 Speclink 的標籤

- **WHEN** agent 的標籤是 `speclink.skill=speclink-apply` 與 `speclink.change=bulk-export`，狀態是工作中
- **THEN** 它的名稱是 `bulk-export`，正在做的事是「實作」：左欄寫在第二行的滑鼠提示裡，終端機卡上方直接寫出來

##### Example: 做法的名稱

| `speclink.skill` 的值 | 顯示 |
| --- | --- |
| `speclink-discuss` | 討論 |
| `speclink-propose` | 寫提案 |
| `speclink-ingest` | 併入新需求 |
| `speclink-apply`、`speclink-apply-with-worktree` | 實作 |
| `speclink-analyze` | 檢查文件 |
| `speclink-drift` | 比對落差 |
| `speclink-quality` | 品質關卡 |
| `speclink-review` | 審查 |
| `speclink-verify` | 驗證 |
| `speclink-archive` | 封存 |
| `speclink-worktree-merge` | 合併 |
| `speclink-commit` | 提交 |
| `speclink-improve` | 找改善點 |
| `speclink-audit` | 安全檢查 |
| `speclink-trace` | 查來龍去脈 |
| `speclink-lookup` | 查規格 |
| `speclink-manual` | 產生手冊 |
| `speclink-baseline` | 建立初始規格 |
| `speclink-config` | 整理專案說明 |
| `speclink-example`（表上沒有的） | example |

#### Scenario: agent 沒有 Speclink 的標籤

- **WHEN** agent 沒有任何 `speclink.` 開頭的標籤，它回報的標題是「修正登入頁的錯字」，訊息是「測試都通過了」
- **THEN** 它的第一行是「修正登入頁的錯字」，第二行是「測試都通過了」

#### Scenario: agent 什麼都沒說

- **WHEN** Claude Code 沒有 `speclink.` 開頭的標籤，也沒有回報訊息，狀態是閒著
- **THEN** 它的第二行是「Claude Code」

### Requirement: agent 的標誌是彩色
<!-- BEFORE: 一般終端機一律是同一個灰色的線條圖示 -->

Speclink Herd 畫出 agent 標誌的地方 SHALL 用各家自己的彩色標誌。設定的「Agent」只寫名稱，沒有標誌。

| agent | 標誌的顏色 |
| --- | --- |
| Claude Code | 橘色 |
| Codex | 藍紫漸層 |
| Antigravity | 彩色 |
| Pi | 和一般文字相同，亮色外觀是深色，深色外觀是淺色 |
| 一般終端機 | 灰色的圖示，樣子依執行的程式；在選單裡是線條圖示，和其他項目的圖示同色 |
| 認不得的 agent | 灰色的線條圖示 |

標誌的顏色 SHALL NOT 隨所在的列有沒有選取而改變。標誌旁邊沒有產品名時，螢幕閱讀器 SHALL 念得出是哪一種。

#### Scenario: 一眼分出兩種 agent

- **WHEN** `acme-web` 底下有一個 Claude Code 與一個 Codex
- **THEN** 左欄、看板的卡片與「＋」的選單裡，前者的標誌都是橘色，後者都是藍紫漸層

#### Scenario: 選單裡的終端機

- **WHEN** 使用者打開專案的選單
- **THEN** 「終端機」的圖示和「在 Finder 打開」的圖示同色；左欄裡終端機的圖示是灰色

#### Scenario: 深色外觀的 Pi

- **WHEN** 使用者把外觀換成深色，左欄有一個 Pi
- **THEN** Pi 的標誌是淺色，在深色底上看得見

## ADDED Requirements

### Requirement: 第二行用圖示與進度寫出做到哪裡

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

標籤同時有變更與討論時 SHALL 以變更為準。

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

#### Scenario: 品質關卡等使用者選

- **WHEN** `t17p` 在做已就緒的 `bulk-export`，9 項任務都完成，審查與驗證都在進行，它在問使用者問題
- **THEN** 它的第二行是印章、盾牌、`9/9` 與「在問你問題」，整行都是橘色

### Requirement: 審查、驗證與 worktree 有自己的圖示

變更有審查或驗證的狀態時，左欄第二行的鎚子或勾 SHALL 換成審查的印章與驗證的盾牌。只有其中一種狀態時，SHALL 只有那一個。

印章與盾牌的形狀與顏色 SHALL 和看板的卡片相同：檢查中是藍色，通過是紫色，通過之後又有改動是琥珀色。進度的顏色 SHALL 仍是階段的顏色。

變更有 worktree 時，進度的前面 SHALL 多一個藍色的分支圖示。

#### Scenario: 審查通過，驗證還在進行

- **WHEN** `bulk-export` 已就緒，審查通過，驗證還在進行
- **THEN** 做它的 agent 第二行依序是紫色的印章、藍色的盾牌與綠色的 `9/9`，沒有勾

#### Scenario: 在 worktree 裡實作

- **WHEN** `t18k` 在 `bulk-export` 的 worktree 裡實作，完成 15 項任務中的 4 項
- **THEN** 它的第二行依序是鎚子、分支圖示與 `4/15`；滑鼠停在第二行上看得到「實作」

### Requirement: 沒有進度可寫時照舊寫文字

下列情況，左欄的第二行 SHALL 寫出正在做的事的文字：

- agent 沒有標記變更也沒有標記討論
- 標記的變更或討論已經封存、刪除，或名稱找不到；正在寫提案、只標記了討論的除外
- 還沒讀完這個專案的看板，或讀不到，例如規格在團隊的伺服器上
- agent 在代測手動任務

讀不到看板時 SHALL NOT 在左欄顯示錯誤。

#### Scenario: 統籌別人的 agent

- **WHEN** `t1t2` 沒有標記變更與討論，它回報的訊息是「等 t218 做完再安排下一個」
- **THEN** 它的第二行是「等 t218 做完再安排下一個」，沒有圖示

#### Scenario: 變更封存之後

- **WHEN** `t18k` 把 `bulk-export` 封存了，標籤還是 `speclink.change=bulk-export` 與 `speclink.skill=speclink-archive`
- **THEN** 它的第二行從圖示與進度換成「封存」

#### Scenario: 規格在團隊的伺服器上

- **WHEN** `acme-api` 的規格在團隊的伺服器上，`t1a2` 標記了變更 `rotate-api-keys`，正在「實作」
- **THEN** 它的第二行是「實作」，左欄沒有錯誤訊息

### Requirement: 左欄的進度跟著檔案更新

任務打勾、討論多了回合，或審查與驗證的狀態改變後，左欄的圖示與進度 SHALL 在 5 秒內更新，不論主區顯示哪個專案。

已經顯示進度之後有一次讀不到，SHALL 保留上一次的內容。

#### Scenario: 主區在別的專案

- **WHEN** 主區是 `acme-api` 的看板，`acme-web` 的 `t18k` 在 worktree 裡完成 `bulk-export` 的第 5 項任務
- **THEN** 5 秒內 `t18k` 的第二行從 `4/15` 變成 `5/15`

#### Scenario: 專案裡只有討論

- **WHEN** `docs-site` 沒有 agent 標記變更，`t1b8` 標記了討論 `rewrite-install-guide`，並記下第 3 個回合
- **THEN** 5 秒內 `t1b8` 的第二行從「2 輪」變成「3 輪」

### Requirement: 工作中的圓點轉圈

Speclink Herd 畫出 agent 狀態圓點的地方，工作中 SHALL 是藍色的轉圈圈，其他狀態 SHALL 是圓點。左欄、看板的卡片、路線圖、手動驗收、終端機卡與搜尋 SHALL 都一樣。

系統要求減少動態效果時 SHALL NOT 轉動，仍 SHALL 是圓環，和其他狀態的圓點分得開。

換成轉圈圈時，同一列其他內容的位置 SHALL NOT 改變。

#### Scenario: 開始工作

- **WHEN** 閒著的 `t18k` 收到指令，回報 `working`
- **THEN** 1 秒內它在左欄與看板卡片上的灰色圓點都換成藍色的轉圈圈，編號沒有移動

#### Scenario: 減少動態效果

- **WHEN** 系統設定要求減少動態效果，`t18k` 在工作中，`t19a` 閒著
- **THEN** `t18k` 是不動的藍色圓環，`t19a` 是灰色圓點

### Requirement: 一般終端機的圖示依執行的程式

一般終端機的圖示 SHALL 依它目前執行的程式決定，用單色灰。左欄、終端機卡與專案頁 SHALL 相同。

有圖示的程式：Node、npm、pnpm、Bun、Vite、Vitest、TypeScript、Rust、Python、Go、PostgreSQL、Redis、Docker、Git。

- 以 Node 或 Bun 執行的，或經由 npx、npm exec、pnpm exec 執行的，SHALL 看它執行的是什麼；那一個沒有圖示時，才用執行它的那一個
- 沒有圖示的程式、停在 shell，或程式結束之後，SHALL 是原本的終端機圖示
- 程式改變後，圖示 SHALL 在 1 秒內跟著改變
- 螢幕閱讀器 SHALL 念得出是哪一個程式

#### Scenario: 一個 agent 開了好幾個終端機

- **WHEN** `t261` 開了三個終端機，分別在跑 cargo 測試、Vite 與停在 zsh
- **THEN** 三列依序是灰色的 Rust、Vite 與終端機圖示

#### Scenario: 程式結束

- **WHEN** `t26m` 的 cargo 測試跑完，回到 zsh
- **THEN** 1 秒內它的圖示從 Rust 變回終端機

##### Example: 執行的指令與圖示

| 目前執行的指令 | 圖示 | 說明 |
| --- | --- | --- |
| `cargo test -p acme-core` | Rust | |
| `node /work/node_modules/vite/bin/vite.js --port 5173` | Vite | 看 Node 執行的是什麼 |
| `node server.js` | Node | `server` 沒有圖示 |
| `npm exec vitest run` | Vitest | npm 把整句寫成程式的名稱 |
| `npx vite@latest` | Vite | 套件的版本不影響 |
| `node (vitest)` | Vitest | Vitest 把自己的名稱改成這樣 |
| `npm run dev` | npm | 看不出 `dev` 會執行什麼 |
| `/opt/homebrew/bin/python3.13 -m http.server` | Python | 版本號不影響 |
| `postgres -D data` | PostgreSQL | |
| `redis-server *:6379` | Redis | Redis 把整句寫成程式的名稱 |
| `htop` | 終端機 | 沒有圖示的程式 |
| `-zsh` | 終端機 | 停在 shell |
