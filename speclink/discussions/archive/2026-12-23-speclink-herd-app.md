---
topic: 我想要自己製作一個 app，把 speclink 的功能鑲嵌到裡面，左側要有工作區和執行中的 agent
slug: speclink-herd-app
status: promoted
created: 2026-12-23
created_by: MomoChen <momochenisme@gmail.com>
promoted_to: add-herd-app-shell, add-herd-terminal, add-herd-agent-guide, add-herd-agent-start, add-herd-core-updates, restyle-herd-left-column, add-herd-waiting-alerts, add-herd-drag-and-drop
---

# Discussion: 我想要自己製作一個 app，把 speclink 的功能鑲嵌到裡面，左側要有工作區和執行中的 agent

<!--
Document rules:
- Rounds are appended by `speclink discuss add-round`; never rewrite an earlier round.
  A changed position gets a new round that names what changed and why.
- Each round distills one focus question: **Focus** / **Position** / **Ruled out** / **Open**.
- The conclusion must resolve or explicitly defer every open question left by the rounds.
-->

## Context

使用者平常在 Herdr 裡開好幾個 agent，另外開 Speclink Desktop 看規格與看板，兩邊來回切。想要一個公開的桌面 app，把「專案＋執行中的 agent＋終端機」和 Speclink 的看板、詳情與文件放進同一個視窗。需求一開始就具體，沒有先磨需求；過程以可點的示意畫面逐輪定案，本記錄收錄定案的內容。

相關規格：desktop-app、desktop-roadmap、desktop-config、desktop-manual-page（畫面與元件的來源）、terminal-activity-report（speclink 指令回報正在做哪個變更）、desktop-release（發版管線）、ui-copy-vocabulary（用詞）。進行中的變更沒有動到這些能力。

herdr-core（指令 `hc`）是 Herdr 的核心程式：開終端機、讀寫畫面、貼標籤、通知事件；不裝 Herdr 也能單獨安裝。
Prior discussions: herdr-speclink-panel, release-first-and-distribution, instruction-downgrade-guard, init-marker-openspec-alignment

## Rounds

<!-- `### Round N — <mode> (<date>)` entries are appended here by the CLI. -->

### Round 1 — interview (2026-12-23)

**Focus**: 這個 app 是什麼、放在哪裡、和 Speclink Desktop 怎麼分
**Position**: 新的公開桌面 app「Speclink Herd」，放在 speclink repo 的 apps/，和 Speclink Desktop 並存。
- Desktop 看規格、管規格，不需要 Herdr；Speclink Herd 用來和 agent 一起工作，需要 herdr-core
- 兩邊共用 packages/ui 的元件與同一份資料，看板或詳情頁改一次兩邊都更新；視覺照 Desktop 的顏色、尺寸與圖示
- App 圖示是 Speclink 標誌的 S 加兩支羊角
- 第一個公開版先做 Mac，再做 Windows 與 Linux；不要求使用者另外安裝 Node 或 Python
**Ruled out**: 「Speclink Studio」— 只是暫名；「Herdr Speclink」— 看起來像 Herdr 官方出品，也和既有技能 herdr-speclink 同名；直接加進 Speclink Desktop — 會讓不用 Herdr 的人多一整套用不到的介面
**Open**: 版面、和 hc 的關係、CLAUDE.md、沒有 Speclink 的專案、各頁內容、分幾步做

### Round 2 — interview (2026-12-23)

**Focus**: 視窗怎麼排，使用者平常停在哪裡
**Position**: 只有兩個畫面——看板管全部，進入一個 agent 才談細節。
- 左欄常駐：每個專案一組，底下列出執行中的 agent 與終端機；每列有 hc 的編號（例如 t17p）、狀態、正在做的那一步與關閉鈕；左上角是圖示加名稱與全域搜尋，左下角是加入專案與設定
- 每個專案一顆「＋」，按一下開預設的 agent；旁邊的小箭頭選其他 agent、開終端機、改預設
- 預設畫面是看板，卡片寫出對應的 agent，沒有 agent 的卡片可直接開工
- 進入 agent 後：中間是單一終端機卡，沒有分頁；右欄是那個 agent 在做的變更，可放大成整頁。沒有 agent 的卡片點進去直接是整頁詳情
- 依據使用者實際使用記錄：討論時才長時間看終端機，提案與實作大多只需要看得到進度，所以討論時終端機較寬
**Ruled out**: 終端機分頁與分割畫面 — 左欄已經能切換；左下角的進度區塊、右上角的「N 個等你」— 左欄與卡片已看得到；右欄照搬 Desktop 整頁 — 太擠；右欄自創樣式 — 和 Speclink 不一致，改為同一套元件重排成一欄
**Open**: 和 hc 的關係、CLAUDE.md、沒有 Speclink 的專案、各頁內容、分幾步做

### Round 3 — interview (2026-12-23)

**Focus**: app 用什麼方式操作 agent，怎麼知道每個 agent 在做哪個變更
**Position**: 和 agent 有關的動作一律走 hc，「在做哪個變更」用 hc 的標籤表示，不用 hook。
- 標籤有三個來源：app 開工時自己貼；speclink 指令成功後回報（已有的 terminal-activity-report）；CLAUDE.md 裡的用法段落提醒 agent 自己貼
- 開工照 Herdr 面板的規則：選「用 worktree」或「主資料夾」、開新的 agent、畫面留在看板；建議的下一步依序是合併、品質關卡、封存並提交
- 「全部開工」把現在能同時做的變更各開一個 agent，一律用 worktree，一個接一個開，避免同時動 git
- 關閉：做完的按一次；在忙或在等人的要再按一次確認；關掉後可用 agent 自己的接續功能重新打開
- 支援 Claude Code、Codex、Antigravity、Pi，也能自己加；每天檢查一次 hc 新版，使用者按了才更新；電腦沒有 hc 時引導安裝官方版
- 「在 Finder 打開」放在終端機卡上方，另外也在專案選單、卡片選單與文件的「開啟」裡
**Ruled out**: 用 agent 的 hook 標記 — 每種 agent 各一套，且會動到使用者的設定；不替使用者回答 agent 的問題，也不自動同意權限；把 hc 包進 app — 版本會和使用者自己裝的分岔
**Open**: CLAUDE.md、沒有 Speclink 的專案、各頁內容、分幾步做

### Round 4 — interview (2026-12-23)

**Focus**: 怎麼把 Herdr 的用法告訴每個 agent
**Position**: app 開啟時檢查 `~/.claude/CLAUDE.md` 裡的一段受管文字，缺少或過期就處理，並且一定告訴使用者。
- 第一次先給使用者看內容，按下去才寫；之後的更新自動寫入並通知，可看差異、可還原
- 成對標記包住內容，只動標記中間的字；版號只在內容改變時加一；檔案裡的版號比 app 新時不改，舊版 app 不會蓋掉新內容
- 標記名稱不沿用 `SPECLINK:START`：`speclink update` 會剝除那個舊標記的段落
- 段落只寫原則，細節叫 agent 執行 `hc --skill`；第一句寫明只在 Herdr 終端機裡適用
- 其他 agent 的規則檔：裝了哪個就寫哪個，設定裡各有開關，關掉就移除那一段
**Ruled out**: 不問就寫 — 公開版會改到別人的個人檔案；寫進每個專案的 CLAUDE.md — 會進版本控制，也要每個專案各寫一次
**Open**: 沒有 Speclink 的專案、各頁內容、分幾步做

### Round 5 — interview (2026-12-23)

**Focus**: 專案沒有 Speclink 時怎麼辦，團隊的伺服器何時做
**Position**: 沒有 Speclink 的專案照樣能用，隨時可以啟用。
- 這種專案上方固定有「Agent」與「Speclink」兩頁：「Agent」每個 agent 一格，寫出最後幾行，不寫入任何檔案；「Speclink」問規格放在這個專案裡，或放在團隊的伺服器
- 團隊的伺服器放到第四步，和公開版一起做；前三步使用者自己先用，還用不到
**Ruled out**: 沒有 Speclink 就擋住不給用 — agent 與終端機本身就有用；只能單向進入「Agent」畫面 — 使用者試過會找不到回去的路
**Open**: 各頁內容、分幾步做

### Round 6 — interview (2026-12-23)

**Focus**: Speclink 的各頁怎麼放，動態島歸誰
**Position**: 上方只放 Desktop 的四頁（變更、已封存、規格、手冊），「變更」裡有看板、路線圖、手動驗收三種看法。
- 四頁的名稱、順序、圖示與版面照 Desktop；專案設定與技能放在右上角，專案設定的六頁也照 Desktop
- 路線圖照 Desktop 的表，每列加上 agent 或開工鈕；尚未轉出的刀用「寫提案」送給當初討論的 agent，同一份討論一次寫一個
- 手動驗收跨變更列出現在能試的手動項目；可以請 agent 代測，但只有使用者按「通過」才會打勾
- 左上角的搜尋（⌘K）找所有專案的 agent、變更、討論、規格、手冊與已封存；各頁自己的搜尋框只找那一頁
- 動態島是另一個獨立 repo（flockbell），Speclink Herd 只貼來源標籤與送出進度
**Ruled out**: 手動驗收和四頁並排 — 看起來像多一種文件；app 自己畫動態島 — 兩個 app 各畫一個會互相蓋住
**Open**: 分幾步做，第一步怎麼拆成變更

### Round 7 — assumptions (2026-12-23)

**Focus**: 分幾步做，第一步拆成哪些變更
**Position**: 分四步，前三步使用者自己先用、第四步才公開；第一步拆成五個變更、分三批做，使用者全部確認。
- 四步依序是：能開工（取代 Herdr 的視窗）、照流程走（看板、路線圖、開工、右欄、品質關卡）、補齊其他頁（技能跳窗、手動驗收、規格、手冊、已封存、專案設定、搜尋）、公開（首次引導、中英文、簽章、自動更新、團隊的伺服器、其他平台）
- 第一步五個變更：視窗與左欄 → 終端機、Herdr 用法與設定頁 → 開關 agent、hc 更新；同一批的可以同時做
- 終端機直接連 hc 的 socket：2026-12-23 以隔離的 hc 0.1.23 實測，`hello` 帶 `framed: true` 後呼叫 `terminal.attach`，能直接收送終端機位元組、改大小，中文輸入有回顯；不需要虛擬終端機，也不必執行 `hc attach`
- 前三步不進發版管線：`.github/workflows/release.yml` 只打包 apps/desktop，新 app 只在使用者的電腦建置安裝
- 用詞：現有詞彙表「專案（開啟的工作目錄）」把「工作區」列為避免用詞，使用者裁定照詞彙表用「專案」
**Ruled out**: 畫面寫「工作區」— 和 Desktop 對同一個東西有兩種叫法；第一步做成一個大變更 — 任務與審查面過大；經 Node 或 Python 轉接終端機 — 別人要多裝兩樣東西，實測也用不到
**Open**: none

## Conclusion

**Decision**: 在 speclink repo 新增公開的桌面 app「Speclink Herd」（apps/herd），把專案、執行中的 agent、終端機和 Speclink 的看板與文件放進同一個視窗；分四步做，這份記錄轉出第一步的五個變更。
- 定位：和 Speclink Desktop 並存。Desktop 看規格、管規格，不需要 Herdr；Speclink Herd 用來和 agent 一起工作，需要 herdr-core（`hc`）。元件、顏色、尺寸與圖示沿用 packages/ui
- 圖示是 Speclink 標誌的 S 加兩支羊角；使用者可見文案用「專案」，不用「工作區」
- 版面：左欄常駐（專案、agent、終端機、「＋」、加入專案、設定），主區只有看板與單一 agent 兩種畫面，沒有終端機分頁
- 和 agent 有關的動作一律走 hc；「在做哪個變更」用 hc 標籤 `speclink.change`、`speclink.discussion`、`speclink.skill` 表示，不安裝 hook
- 不替使用者回答 agent 的問題，不自動同意權限；不要求使用者安裝 Node 或 Python；第一個公開版先做 Mac
- 前三步不進發版管線，只在使用者的電腦建置安裝
- **cut 1 `add-herd-app-shell`**: 新 app 的視窗、hc 連線與左欄，看得到每個專案有哪些 agent 在做什麼
  - 新增 apps/herd（Tauri 殼、React 前端、不依賴 Tauri 的邏輯 crate），圖示與名稱就位，本機建置安裝的入口就位
  - 連 hc 的 socket：讀終端機清單、訂閱事件、斷線後自己接回；使用者停掉的 hc 不由 app 啟動
  - 左欄：每個專案一組，列出 agent 與終端機的編號、狀態、正在做的那一步；等人的用橘色標出；依終端機的工作資料夾歸到專案，worktree 歸到主專案
  - 加入專案：選資料夾，或勾選 app 找到的專案（Speclink Desktop 開過的、現在有 agent 在跑的）；移出清單不刪檔案、不動 agent
  - 電腦沒有 hc、hc 沒在執行、版本太舊時各有說明畫面，沒有 hc 時引導安裝官方版
  - 主區先顯示選到的 agent 最後幾行輸出，等 cut 2 換成終端機
- **cut 2 `add-herd-terminal`**: 中間的終端機卡，直接在 app 裡和 agent 對話
  - 以 hc socket 的原始資料流顯示與輸入，不經虛擬終端機；視窗大小改變時同步大小，斷線後重新接上
  - 中文輸入、捲動、選取複製、貼上文字與圖片、連結點開都要能用；最近看過的幾個終端機保持連線，切換時不重畫
  - 卡片上方：agent 圖示、編號、正在做什麼、中斷、在 Finder 打開它的資料夾、在做哪個變更
  - 依賴 cut 1
- **cut 3 `add-herd-agent-guide`**: 把 Herdr 用法寫進 agent 的個人規則檔，並建立 app 的設定頁
  - 開啟 app 時檢查 `~/.claude/CLAUDE.md` 的受管段落：缺少時先給使用者看內容，按下去才寫；過期時自動更新並通知，可看差異、可還原；檔案裡的版號比 app 新時不改
  - 成對標記包住內容，只動標記中間的字，標記名稱不用 `SPECLINK:START`；版號只在內容改變時加一
  - Codex、Pi、Antigravity 裝了哪個就寫哪個，設定裡各有開關，關掉就移除那一段
  - 設定頁的骨架與分類：一般、Agent、Herdr 用法、更新、關於；伺服器分類等第四步
  - 依賴 cut 1，和 cut 2 可以同時做
- **cut 4 `add-herd-agent-start`**: 從左欄開 agent、關 agent，以及沒有 Speclink 的專案畫面
  - 每個專案一顆「＋」，按一下開預設的 agent；小箭頭選 Claude Code、Codex、Antigravity、Pi、自己加的、終端機，也能改預設
  - 開的 agent 補貼 Herdr 需要的標籤，Herdr 也看得到；另貼 `flockbell.source` 與可跳回 app 的網址
  - 關閉：做完的按一次；在忙或在等人的再按一次確認；關掉後可用 agent 自己的接續功能重新打開；可一次關閉做完的
  - 沒有 Speclink 的專案顯示每個 agent 一格與最後幾行，可傳一句話，並有啟用 Speclink 的入口
  - 依賴 cut 2（開了就進入終端機）與 cut 3（預設 agent 的設定頁）
- **cut 5 `add-herd-core-updates`**: 檢查 hc 有沒有新版，使用者按了才更新
  - 開啟時檢查一次、之後每天一次；有新版時左欄下方與設定頁顯示
  - 更新走 hc 自己的更新方式，執行中的 agent 不中斷；用 Homebrew 等其他方式安裝時只說明怎麼更新
  - 依賴 cut 3（設定的「更新」頁）
**Rationale**: 使用者一天裡大多在 agent 旁邊工作，只在需要時才看規格與進度，所以把兩者放進同一個視窗、每個動作都從卡片或左欄直接做；先做出能取代 Herdr 視窗的第一步自己用，再依實際使用補上流程與文件頁，最後才處理公開版才需要的事。
**Rejected alternatives**:
- 直接加進 Speclink Desktop — 不用 Herdr 的人會多一整套用不到的介面
- 用 agent 的 hook 標記在做哪個變更 — 每種 agent 各一套，且會動到使用者的設定
- 把 hc 包進 app — 會和使用者自己裝的版本分岔
- 經 Node 或 Python 轉接終端機 — 別人要多裝兩樣東西，實測直接連 hc 就可以
- 不問就寫入 CLAUDE.md — 公開版會改到別人的個人檔案
- app 自己畫動態島 — 兩個 app 各畫一個會互相蓋住，交給獨立的 flockbell
- 畫面用「工作區」— 和詞彙表與 Desktop 的「專案」不一致
- 第一步做成一個大變更 — 任務與審查面過大
**Deferred**:
- 第二步：看板、路線圖、從卡片開工、右欄、品質關卡與下一步 — 等第一步自己用過再開新的討論
- 第三步：技能跳窗、手動驗收、規格、手冊、已封存、專案設定、搜尋 — 依賴第二步的看板
- 第四步：首次引導、中英文、簽章與公證、自動更新、團隊的伺服器、Windows 與 Linux — 公開版才需要
**Capture to**: proposal | design | spec | tasks | LANGUAGE.md（「專案」的定義補上 Speclink Herd）
**Next**: /speclink-propose --from-discussion speclink-herd-app
