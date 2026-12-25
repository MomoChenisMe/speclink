# herd-project-page Specification

## Purpose

點左欄的專案名稱後，主區的專案頁：這個專案每個 agent 的格子、不進入終端機就傳一句話，以及替還沒有 Speclink 的專案啟用。邊界在於此 capability 不含變更看板與文件頁，也不含連到團隊的伺服器。

## Requirements

### Requirement: 專案頁列出每個 agent

沒有 Speclink、只有規格資料夾、規格在團隊的伺服器上，或設定檔讀不懂的專案，點它的名稱時，主區 SHALL 顯示專案頁，每個 agent 與終端機一格，寫出圖示、名稱、編號、狀態、正在做的事與目前畫面的最後 6 行。圖示、名稱、編號與狀態圓點 SHALL 和左欄的那一列相同；左欄只用圖示與圓點表示的，這裡 SHALL 仍然寫出文字。內容 SHALL 在 3 秒內反映新的輸出。讀取輸出時 SHALL NOT 捲動那個終端機。最後 6 行的取法 SHALL 和看板的卡片相同（`herd-board`）。

規格在本機的專案，點它的名稱時顯示看板，不顯示專案頁。

點一格 SHALL 進入它的終端機。

#### Scenario: 一次看三個 agent

- **WHEN** 沒有 Speclink 的 `docs-site` 有三個 agent 在工作，使用者點左欄的 `docs-site`，切到「Agent」
- **THEN** 主區有三格，各自寫出名稱、編號、正在做的事與最後 6 行，內容隨輸出更新

#### Scenario: 沒有任何 agent

- **WHEN** 專案沒有任何 agent 或終端機
- **THEN** 專案頁說明還沒有 agent，並有按鈕開預設的 agent

#### Scenario: 規格在本機的專案

- **WHEN** 規格在本機的 `acme-web` 有三個 agent 在工作，使用者點左欄的 `acme-web`
- **THEN** 主區是看板，沒有 agent 的格子

#### Scenario: 看得到 agent 寫的結論

- **WHEN** `docs-site` 的 Claude Code 寫完結論後停下來，輸入框下面有 3 行狀態列
- **THEN** 它那一格看得到結論，沒有輸入框與狀態列


<!-- @trace
source: restyle-herd-agent-rows
updated: 2026-12-26T04:52:11+08:00
-->

---
### Requirement: 不進入終端機就傳一句話

每個 agent 的格子 SHALL 有輸入框，送出後 SHALL 把那句話交給 agent。agent 在等使用者回答時，輸入框 SHALL 停用並說明要進入終端機回答，SHALL NOT 把文字送進它的問題裡。

#### Scenario: 請它補測試

- **WHEN** `t18k` 做完了，使用者在它的格子輸入「補上空資料的測試」並送出
- **THEN** `t18k` 收到這句話並開始工作，主區仍停在專案頁

#### Scenario: 送出的瞬間開始等使用者

- **WHEN** 使用者送出時，`t18k` 剛好開始問使用者問題
- **THEN** 那句話沒有送進去，輸入框保留原本的文字，並說明 `t18k` 在等使用者回答

#### Scenario: 送出中離開專案頁

- **WHEN** 使用者送出一句話後馬上離開專案頁，那句話最後沒有送進去
- **THEN** 畫面以提示說明 `t18k` 沒有收到與原因；回到專案頁時，輸入框仍有原本的文字


<!-- @trace
source: add-herd-agent-start
updated: 2026-12-25T01:30:00+08:00
-->

---
### Requirement: 沒有 Speclink 的專案可以先只開 agent

專案沒有 Speclink 時，專案頁 SHALL 有「Agent」與「Speclink」兩頁，使用者可以隨時來回。「Agent」旁邊 SHALL 寫出有幾個 agent 與終端機；「Speclink」旁邊 SHALL 標「還沒啟用」。第一次打開 SHALL 停在「Speclink」；使用者選「先不用，只開 agent」後，之後 SHALL 停在「Agent」。從終端機卡按「Agent」返回時一律 SHALL 停在「Agent」，即使是第一次打開。

使用者啟用之前，Speclink Herd SHALL NOT 在專案裡建立或修改任何檔案。

已經有 Speclink 的專案 SHALL NOT 顯示「Speclink」這一頁；剛在這一頁啟用、還沒選從哪裡開始時除外。

#### Scenario: 先只開 agent

- **WHEN** 使用者加入沒有 Speclink 的 `docs-site`，選「先不用，只開 agent」，再按右上角的「開 Claude Code」
- **THEN** agent 正常工作，`docs-site` 的 `git status` 沒有因為 Speclink Herd 多出任何檔案

#### Scenario: 之後再回來

- **WHEN** 使用者一週後打開 `docs-site` 的專案頁
- **THEN** 停在「Agent」，按「Speclink」仍然可以啟用

#### Scenario: 從終端機返回

- **WHEN** 使用者還沒打開過 `docs-site` 的專案頁，直接從左欄進入它的 `t1b8`，再按左上角的「Agent」
- **THEN** 停在「Agent」，按「Speclink」仍然可以啟用


<!-- @trace
source: align-herd-agent-view
updated: 2026-12-26T02:42:10+08:00
-->

---
### Requirement: 在專案裡啟用 Speclink

「Speclink」頁 SHALL 先列出會建立的檔案，並讓使用者勾選要安裝技能的 agent，預設勾選已安裝而且 Speclink 支援的。使用者按「啟用」後才 SHALL 寫入，寫入的內容 SHALL 和 `speclink init` 相同。

啟用後 SHALL 問使用者要從哪裡開始：開一個討論，或請 agent 從現有的程式寫出規格。使用者選擇之前切到「Agent」再切回來，SHALL 仍然是這個問題，SHALL NOT 再要使用者啟用一次。

#### Scenario: 啟用並開始討論

- **WHEN** 使用者在 `docs-site` 勾選 Claude Code、按「啟用」，再選「開一個討論」
- **THEN** 專案多了規格資料夾、`.speclink.yaml` 與 Claude Code 的技能；開了一個新的 agent 並執行討論的技能，主區是它的終端機

#### Scenario: 啟用後先看一眼 Agent

- **WHEN** 使用者按「啟用」後切到「Agent」，再切回「Speclink」
- **THEN** 頁面仍然問從哪裡開始，沒有「啟用」按鈕

#### Scenario: 還沒安裝 speclink 指令

- **WHEN** 電腦上找不到 `speclink` 指令，使用者打開「Speclink」頁
- **THEN** 頁面說明技能需要這個指令，提供安裝指令與複製按鈕，並可以重新檢查；找到之前不能按「啟用」

#### Scenario: 啟用失敗

- **WHEN** 專案的資料夾沒有寫入權限，使用者按「啟用」
- **THEN** 頁面顯示失敗的原因，可以再試一次，專案頁仍有「Agent」

#### Scenario: Antigravity 沒有技能

- **WHEN** 電腦上只有 Antigravity
- **THEN** 頁面說明 Speclink 還不能替 Antigravity 安裝技能，沒有把它列為可以勾選

<!-- @trace
source: add-herd-agent-start
updated: 2026-12-25T01:30:00+08:00
-->