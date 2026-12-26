## MODIFIED Requirements

### Requirement: 終端機依工作資料夾歸到專案
<!-- BEFORE: 只看目前的工作資料夾，不在清單上的任何專案裡時就不屬於任何專案 -->

終端機 SHALL 依它目前的工作資料夾歸到專案；資料夾不在清單上的任何專案裡時，SHALL 留在它原本的專案。判定 SHALL 依下列順序，以第一個成立的為準：

1. 工作資料夾在清單上的專案裡：歸到那個專案。資料夾在 git worktree 裡時，先換成主資料夾裡的相同位置；好幾個專案都包含這個位置時，取路徑最長的那一個
2. 它有標籤 `speclink-herd.project`：歸到標籤寫的專案；那個專案不在清單上時，不屬於任何專案，不再往下看
3. 開它的終端機屬於清單上的某個專案：跟著開它的那一個

三項都不成立時，它不屬於任何專案。

暫時問不到它目前的工作資料夾時，例如前景的程式以別的使用者執行（`sudo`），只知道它是在哪個資料夾開的。這時 SHALL 先看第 2 項的標籤；沒有標籤時才以開啟時的資料夾套用第 1 項，最後才是第 3 項。SHALL NOT 因為問不到就把它的標籤改成別的專案。

#### Scenario: worktree 裡的 agent 歸到主專案

- **WHEN** 專案 `/work/acme-web` 在清單上，某個 agent 在它的 worktree `/work/acme-web-worktrees/bulk-export` 裡工作
- **THEN** 這個 agent 列在 `acme-web` 底下

##### Example: 歸屬判定

- **GIVEN** 清單上有 `/work/acme-web` 與 `/work/acme-web/tools/cli`，而 `/work/wt/bulk-export` 是 `/work/acme-web` 的 git worktree

| 工作資料夾 | 歸到 | 說明 |
| --- | --- | --- |
| `/work/acme-web/src` | `/work/acme-web` | 在專案的子資料夾 |
| `/work/acme-web/tools/cli/src` | `/work/acme-web/tools/cli` | 兩個都包含，取路徑較長的 |
| `/work/wt/bulk-export` | `/work/acme-web` | worktree 換成主資料夾 |
| `/work/wt/bulk-export/tools/cli` | `/work/acme-web/tools/cli` | 先換位置，再取路徑較長的 |
| `/work/acme-web-old` | 不屬於任何專案 | 只是名稱開頭相同，也沒有標籤 |

#### Scenario: 切到清單以外的資料夾

- **WHEN** 清單上只有 `acme-web`，使用者在它底下的 `t17p` 切到 `/work/playground`，再執行 Claude Code
- **THEN** `t17p` 仍列在 `acme-web` 底下，圖示與狀態換成 Claude Code 的

#### Scenario: agent 在別的資料夾開了背景程式

- **WHEN** `acme-web` 的 agent `t218` 用 `hc run` 在 `/tmp/pg-data` 開了資料庫 `t219`
- **THEN** `t219` 列在 `acme-web` 底下，緊接在 `t218` 後面並縮排

#### Scenario: 原本的專案移出清單再放回來

- **WHEN** `acme-web` 的 `t17p` 在 `/work/playground` 裡，使用者把 `acme-web` 移出清單，再按「放回來」
- **THEN** 移出後左欄沒有 `t17p`，它繼續執行；放回來之後 `t17p` 又列在 `acme-web` 底下

##### Example: 資料夾、標籤與開它的終端機

- **GIVEN** 清單上有 `/work/acme-web` 與 `/work/acme-api`，沒有 `/work/old-site`

| 工作資料夾 | `speclink-herd.project` | 開它的終端機屬於 | 歸到 |
| --- | --- | --- | --- |
| `/work/acme-api` | `/work/acme-web` | （沒有） | `/work/acme-api` |
| `/work/playground` | `/work/acme-web` | （沒有） | `/work/acme-web` |
| `/work/playground` | `/work/acme-web` | `/work/acme-api` | `/work/acme-web` |
| `/tmp/pg-data` | （沒有） | `/work/acme-web` | `/work/acme-web` |
| `/tmp/pg-data` | `/work/old-site` | `/work/acme-web` | 不屬於任何專案 |
| `/work/playground` | （沒有） | （沒有） | 不屬於任何專案 |

#### Scenario: 執行需要管理者權限的程式

- **WHEN** `t17p` 在 `acme-web` 開啟，先切到清單上的 `acme-api`，再切到清單以外的 `/work/playground`，在那裡用 `sudo` 執行程式
- **THEN** 程式執行時與結束之後，`t17p` 都列在 `acme-api` 底下，沒有回到 `acme-web`

##### Example: 問不到目前的資料夾

- **GIVEN** 清單上有 `/work/acme-web` 與 `/work/acme-api`，沒有 `/work/old-site`

| 開啟時的資料夾 | `speclink-herd.project` | 歸到 | 算在專案的資料夾裡 |
| --- | --- | --- | --- |
| `/work/acme-web` | `/work/acme-api` | `/work/acme-api` | 不算 |
| `/work/acme-web` | `/work/acme-web` | `/work/acme-web` | 算 |
| `/work/acme-web` | `/work/old-site` | 不屬於任何專案 | （不適用） |
| `/work/acme-web` | （沒有） | `/work/acme-web` | 算 |
| `/work/playground` | `/work/acme-api` | `/work/acme-api` | 不算 |
| `/work/playground` | （沒有） | 不屬於任何專案 | （不適用） |

---
### Requirement: 沒有進度可寫時照舊寫文字
<!-- BEFORE: 沒有「離開了專案的資料夾」這一項 -->

下列情況，左欄的第二行 SHALL 寫出正在做的事的文字：

- agent 沒有標記變更也沒有標記討論
- 標記的變更或討論已經封存、刪除，或名稱找不到；正在寫提案、只標記了討論的除外
- 還沒讀完這個專案的看板，或讀不到，例如規格在團隊的伺服器上
- agent 在代測手動任務
- agent 離開了專案的資料夾（「離開專案資料夾的 agent 不算在做專案的工作」）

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

#### Scenario: 在別的專案做同名的變更

- **WHEN** `acme-web` 的 `t17p` 離開了專案的資料夾，在清單以外的 `/work/playground` 實作那裡的 `bulk-export`，`acme-web` 也有一個 `bulk-export`
- **THEN** `t17p` 的第二行是「實作」，沒有寫出 `acme-web` 那一個的進度

## ADDED Requirements

### Requirement: 終端機換專案時主區跟著它

選到的終端機換到另一個專案時，主區 SHALL 仍是它的終端機，左欄 SHALL 在新的專案底下選取它，並捲到看得見它的位置。它離開專案的資料夾、但仍屬於原本的專案時，主區與左欄的選取 SHALL 不變。兩種情況下，終端機的畫面與輸入 SHALL NOT 中斷。

它換專案時左欄沒有選取的列，例如設定頁開著，或它的專案還不在清單上，SHALL 等左欄再次選取它時才捲。

#### Scenario: 換到清單上的另一個專案

- **WHEN** 主區是 `acme-web` 的 `t17p`，使用者在裡面切到 `/work/docs-site`，`docs-site` 在清單上，但在左欄看得見的範圍以外
- **THEN** 10 秒內 `t17p` 移到 `docs-site` 底下，仍是選取的列，左欄捲到看得見它；主區仍是 `t17p`

#### Scenario: 離開清單上的專案

- **WHEN** 主區是 `acme-web` 的 `t17p`，使用者在裡面切到清單以外的 `/work/playground`，執行 Claude Code，它詢問要不要信任這個資料夾
- **THEN** 主區仍是 `t17p` 的終端機，使用者可以直接回答；左欄的 `t17p` 仍是選取的列，並顯示它在等使用者

#### Scenario: 之後把那個資料夾加入清單

- **WHEN** `t17p` 在 `/work/playground` 裡，仍列在 `acme-web` 底下，使用者從「加入專案」加入 `playground`
- **THEN** `t17p` 移到 `playground` 底下，仍是選取的列，主區沒有改變

#### Scenario: 換專案時設定頁開著

- **WHEN** 主區是 `acme-web` 的 `t17p`，使用者打開設定頁，`t17p` 這時換到 `docs-site`，使用者再離開設定頁
- **THEN** 左欄在 `docs-site` 底下選取 `t17p`，並捲到看得見它

---
### Requirement: 只有真的結束才說已經結束

使用者要看的終端機不在左欄時，Speclink Herd SHALL 依下表說明原因。這包括主區正在看的，以及從 flockbell 或通知點進來的。

| 終端機 | 說明 |
| --- | --- |
| 已經結束 | 它已經結束 |
| 還在執行，但不屬於清單上的任何專案 | 它的專案不在清單上，並寫出它現在的資料夾 |

說明 SHALL NOT 開啟或關閉任何終端機，也 SHALL NOT 自動把專案加入清單。

送出工作、把指令放給它或換掉它標記的變更時，如果它換了專案或不再屬於任何專案，原因 SHALL NOT 說它已經結束。

主區顯示上表的說明時，如果和 herdr-core 的連線中斷，SHALL 改為說明連線的狀況；接回來之後再照上表說明。

主區正在看的終端機，因為使用者把它的專案移出清單而不再列出時，主區 SHALL 離開它，不顯示上表的說明；畫面照「移出清單後可以放回來」說明。

#### Scenario: 專案已經移出清單

- **WHEN** `t17p` 屬於 `acme-web`，使用者把 `acme-web` 移出清單，再從 flockbell 點 `t17p`
- **THEN** Speclink Herd 到最前面，說明 `t17p` 的專案不在清單上，並寫出 `/work/acme-web`；沒有說它已經結束，`t17p` 繼續執行

#### Scenario: 正在看的時候移出它的專案

- **WHEN** 主區是 `acme-web` 的 `t17p`，使用者把 `acme-web` 移出清單
- **THEN** 主區離開 `t17p`，畫面說明資料夾與 agent 都沒有動，並有「放回來」；沒有說 `t17p` 已經結束

#### Scenario: 真的結束了

- **WHEN** 使用者從 flockbell 點 `t17p` 之前，它剛好結束
- **THEN** Speclink Herd 到最前面，說明 `t17p` 已經結束

#### Scenario: 說明顯示著的時候 hc 停了

- **WHEN** 主區說明 `t17p` 的專案不在清單上，這時 hc 停止執行
- **THEN** 主區說明 hc 沒在執行，沒有空的終端機；hc 接回來、`t17p` 還在執行時，主區又說明它的專案不在清單上

---
### Requirement: 離開專案資料夾的 agent 不算在做專案的工作

agent 屬於某個專案，但目前的工作資料夾不在那個專案裡時，SHALL NOT 算在做那個專案的變更或討論，不論它的標籤。專案的 git worktree 算在專案裡；好幾個專案都包含它的位置時，只算在路徑最長的那一個裡。問不到目前的工作資料夾時，以開啟時的資料夾判斷。

- 左欄的名稱、正在做的事與狀態 SHALL 照舊顯示
- 專案的工作 SHALL NOT 交給它。使用者按下之後、送出之前它才離開時，包括換到清單上的另一個專案，SHALL NOT 送出，並說明它不在這個專案的資料夾裡
- 它回到專案的資料夾後，SHALL 在 10 秒內恢復

看板、右欄、技能跳窗、終端機卡的選單與 flockbell 各自怎麼做，寫在 `herd-board`、`herd-side-detail`、`herd-skill-picker`、`herd-terminal` 與 `herd-start-work`。

#### Scenario: 名稱與狀態照舊

- **WHEN** `acme-web` 的 `t17p` 在 `/work/playground` 裡，標籤是 `speclink.change=try-queue`，正在等使用者允許
- **THEN** 左欄的 `t17p` 仍寫 `try-queue`，圓點是橘色

#### Scenario: 在 worktree 裡

- **WHEN** `t18k` 在 `acme-web` 的 worktree 裡做 `bulk-export`
- **THEN** 它照舊算在做 `bulk-export`

#### Scenario: 按下的瞬間它離開了

- **WHEN** 使用者按「品質關卡」要送給 `t18k` 時，`t18k` 剛好換到 `/work/playground`
- **THEN** `t18k` 沒有收到指令，標籤不變，畫面說明它不在這個專案的資料夾裡

#### Scenario: 按下的瞬間它換到裡層的專案

- **WHEN** 清單上有 `/work/acme-web` 與 `/work/acme-web/tools/cli`，使用者按「品質關卡」要送給 `acme-web` 的 `t18k` 時，`t18k` 剛好換到 `/work/acme-web/tools/cli`
- **THEN** `t18k` 沒有收到指令，標籤不變，畫面說明它不在這個專案的資料夾裡，沒有說它已經結束
