## MODIFIED Requirements

### Requirement: 終端機旁邊顯示正在做的變更或討論
<!-- BEFORE: 沒有標記的 agent，終端機用整個寬度 -->

主區是 agent 時，終端機右邊 SHALL 顯示它標記的變更或討論的詳情。它沒有標記時，SHALL 顯示這個專案的看板清單。

下列情況終端機 SHALL 用整個寬度：

- 一般終端機
- 專案沒有 Speclink
- 專案的規格在團隊的伺服器上

標記改變時，右欄 SHALL 在 1 秒內跟著換；標記清掉時 SHALL 換回看板清單。右欄出現、消失或換內容時，終端機的輸入 SHALL NOT 中斷。

#### Scenario: 進入正在實作的 agent

- **WHEN** 使用者點 `t17p`，它標記的是 `bulk-export`
- **THEN** 左邊是 `t17p` 的終端機，右邊是 `bulk-export` 的任務

#### Scenario: 換標記

- **WHEN** 使用者從終端機卡把 `t18k` 換成 `add-team-invites`
- **THEN** 右欄換成 `add-team-invites`，終端機的內容不變

#### Scenario: 標記的變更不存在

- **WHEN** `t18k` 標記的變更已經封存
- **THEN** 右欄說明它已經封存，並提供收起來的按鈕

#### Scenario: 剛開的 agent

- **WHEN** 使用者在 `acme-web` 按「＋」開了 `t21c`，它還沒有標記
- **THEN** 左邊是 `t21c` 的終端機，右邊是 `acme-web` 的看板清單，使用者不必再按任何按鈕

#### Scenario: 開始做之後

- **WHEN** `t21c` 標記了 `add-export-queue`，之後使用者又清掉標記
- **THEN** 右欄先在 1 秒內換成 `add-export-queue`，清掉後換回看板清單

#### Scenario: 一般終端機

- **WHEN** 使用者在 `acme-web` 開一般終端機
- **THEN** 終端機用整個寬度，標題列沒有打開右欄的按鈕

## ADDED Requirements

### Requirement: 看板清單依階段分組

右欄的看板清單 SHALL 由上到下分成提案中、進行中、已就緒、討論、已轉出五組，每一組寫出數量。每一組裡的順序，以及哪些討論算「已轉出」，SHALL 和看板相同。

| 組 | 沒有項目時 | 一開始 |
| --- | --- | --- |
| 提案中、進行中、已就緒、討論 | 寫 0 | 打開 |
| 已轉出 | 不出現 | 收起 |

看板的資料改變時，清單 SHALL 自動更新，捲動位置 SHALL 不變。讀不到看板時 SHALL 寫出原因；讀到過的話 SHALL 留著上一次的內容。

「全部開工」、開始新的討論、搜尋與篩選 SHALL 只在完整的看板。

#### Scenario: 看得到有哪些工作

- **WHEN** `acme-web` 有 2 個提案中、1 個進行中的變更與 1 場討論，使用者進入沒有標記的 `t21c`
- **THEN** 右欄依序是提案中 2、進行中 1、已就緒 0、討論 1，沒有「已轉出」

#### Scenario: 別的 agent 完成任務

- **WHEN** 使用者看著清單，`t17p` 勾掉 `bulk-export` 的一項任務，從 4/12 變成 5/12
- **THEN** 清單上的 `bulk-export` 變成 5/12，清單沒有捲動

#### Scenario: 看板讀不到

- **WHEN** 清單已經顯示，之後看板讀取失敗
- **THEN** 清單的內容還在，上方寫出讀不到的原因

### Requirement: 看板清單的分組可以收合

點看板清單的一組標題 SHALL 收起或打開那一組。收合的狀態 SHALL 記住，重開 app 後仍在，所有專案共用。記住的狀態讀不出來時 SHALL 使用一開始的狀態。

一組超過 5 項時 SHALL 先列出前 5 項，下面寫「還有 N 個…」；按下後 SHALL 列出全部，並可以再收回 5 項。

#### Scenario: 收起一組

- **WHEN** 使用者收起「討論」，結束並重新打開 app，再進入另一個專案裡沒有標記的 agent
- **THEN** 「討論」仍是收起的，標題上看得到數量

#### Scenario: 項目很多

- **WHEN** 「提案中」有 8 個變更
- **THEN** 先列出 5 個與「還有 3 個…」；按下後列出 8 個

#### Scenario: 只用鍵盤

- **WHEN** 使用者用 Tab 移到「討論」的標題，按 Enter
- **THEN** 「討論」收起，焦點仍在標題，螢幕閱讀器念得出它是收起的

### Requirement: 看板清單的卡片寫出做到哪裡與誰在做

看板清單的變更與討論 SHALL 用和看板相同的卡片。卡片下方 SHALL 列出：

- 正在做它的每一個 agent，寫法和看板的卡片相同：編號、狀態圓點與正在做的事，在等使用者或出錯時寫出狀態文字；點了進入它的終端機
- 開工或建議的下一步，與放其他技能的「⋯」。什麼時候沒有這一列、「⋯」裡的項目併進哪一個 agent，照「沒有下一步可按時不多占一列」
- 不能開始的變更：在等哪些變更，寫出它們的名稱，不能只放在滑鼠提示裡

「已轉出」的討論 SHALL NOT 有按鈕。沒有連線時 SHALL NOT 有「⋯」。

#### Scenario: 進行中的變更

- **WHEN** `t17p` 正在實作 `bulk-export`，做完 4 項、共 12 項，在 worktree 裡
- **THEN** `t21c` 旁邊的清單上，`bulk-export` 有波次、4/12 與進度條、worktree 的標示，下方是 `t17p` 與它的狀態圓點

#### Scenario: 正在做的 agent 在忙

- **WHEN** `t17p` 正在實作 `bulk-export`，狀態是工作中
- **THEN** `bulk-export` 的卡片最下面是 `t17p` 那一列，沒有另外一列放下一步；`t17p` 旁邊的「⋯」有「更多技能」與「退回提案中」

#### Scenario: 進入正在做的 agent

- **WHEN** 使用者點 `bulk-export` 卡片上的 `t17p`
- **THEN** 主區換成 `t17p` 的終端機，右欄換成 `bulk-export` 的詳情

#### Scenario: 還不能開始

- **WHEN** `add-export-page` 要等 `add-export-queue` 封存
- **THEN** `add-export-page` 的卡片變淡，寫出在等 `add-export-queue`，沒有「開工」

### Requirement: 從看板清單打開一項

點看板清單的卡片 SHALL 在右欄打開它的詳情，左邊的終端機不變。左上角 SHALL 有回到清單的按鈕；回去後清單 SHALL 停在原本的捲動位置。

打開的詳情 SHALL 和有標記時相同：可以換文件、把選到的文字交給左邊的 agent、放大成整頁。清單本身 SHALL NOT 有最下面那一列；打開一項之後，那一列 SHALL 寫出正在做它的 agent；沒有人在做時 SHALL 只有開工或下一步，SHALL NOT 寫左邊的 agent 在做它，也 SHALL NOT 寫做完接什麼。

正在看的那一項不見了（封存或刪除）時，SHALL 說明原因，仍可以回到清單。左邊的 agent 有了標記時，右欄 SHALL 換成標記的那一項。

#### Scenario: 先看內容再決定

- **WHEN** 使用者在 `t21c` 旁邊的清單往下捲，點 `add-export-queue`，看完規格後按左上角回去
- **THEN** 終端機一直是 `t21c`；右欄先是 `add-export-queue` 的詳情，回去後清單停在原本的位置

#### Scenario: 有人在做的也先看內容

- **WHEN** 使用者點 `bulk-export` 的卡片，`t17p` 正在做它
- **THEN** 右欄打開 `bulk-export` 的詳情，最下面寫出 `t17p` 與它的狀態，主區沒有換到 `t17p`

#### Scenario: 問一段規格

- **WHEN** 使用者在打開的詳情選了一段文字，按「交給 agent」
- **THEN** 文字與出處放進 `t21c` 的輸入區，沒有送出，右欄仍是那一項

### Requirement: 看板清單放大成完整的看板

看板清單的標題 SHALL 寫「看板」，右邊 SHALL 有「查規格和手冊」、放大與收起。按放大 SHALL 打開這個專案完整的看板；沒有連線時 SHALL NOT 離開終端機，並說明原因。

視窗放不下右欄時，清單 SHALL 和其他右欄一樣收起，終端機卡上打開右欄的按鈕 SHALL 打開完整的看板。使用者自己收起右欄之後新開的 agent，右欄 SHALL 仍是收著的。

沒有拖過分隔線時，清單的寬度 SHALL 和變更的詳情相同。

#### Scenario: 放大

- **WHEN** 使用者在 `t21c` 旁邊的清單按放大
- **THEN** 主區換成 `acme-web` 的「變更」頁，顯示四欄的看板；從左欄點 `t21c` 回來時清單還在右邊

#### Scenario: 視窗很窄

- **WHEN** 視窗寬 1200px，使用者按「＋」開了 `t21c`，再按打開右欄的按鈕
- **THEN** 開好時只有終端機；按下後打開完整的看板

#### Scenario: 使用者收起過右欄

- **WHEN** 使用者在 `t17p` 旁邊收起右欄，之後按「＋」開了 `t21c`
- **THEN** `t21c` 的終端機用整個寬度，標題列有「打開看板」；按下後清單出現

##### Example: 不同視窗寬度下的看板清單

| 視窗寬 | 沒拖過 | 記住 600px |
| --- | --- | --- |
| 1383px | 收起 | 收起 |
| 1384px | 380px | 550px |
| 1440px | 422px | 600px |
| 1920px | 440px | 600px |

### Requirement: 把名稱放進旁邊 agent 的輸入區

看板清單的卡片上，名稱旁邊 SHALL 有一顆把名稱放進左邊 agent 輸入區的按鈕，與複製名稱的按鈕。放進去時 SHALL 在名稱後面加一個空格，不送出，並把焦點移到終端機。

不能放進去的情況與說明 SHALL 和「交給 agent」相同。按這兩顆按鈕 SHALL NOT 打開那一項。

#### Scenario: 自己寫要做什麼

- **WHEN** 使用者按 `add-export-queue` 旁邊放進輸入區的按鈕
- **THEN** `t21c` 的輸入區出現 `add-export-queue` 與一個空格，游標在最後面，`t21c` 還沒有收到，右欄仍是清單

#### Scenario: agent 在問問題

- **WHEN** `t21c` 正在等使用者選一個答案，使用者按同一顆按鈕
- **THEN** 終端機沒有收到任何內容，畫面說明要先回答
