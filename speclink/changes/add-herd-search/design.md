## Context

2026-12-25 查證的事實：

- `speclink-desktop-core` 的 `search_workspace_at` 只找一個專案，內容是進行中變更的全文與討論記錄，沒有規格、手冊與已封存
- 各種清單都有名稱與一行說明：`list_changes_at`、`list_discussions_at`、`list_specs_at`、`list_manual_pages_at`、`archived_changes_at`。規格的清單只有需求的數量，沒有標題
- 規格的需求標題固定是 `### Requirement: ` 開頭的一行，`speclink-core` 已有解析
- 快捷鍵只有 `apps/herd/src/shortcuts.ts` 一張表，設定頁列出的快捷鍵也從這裡來；對話框開著時會擋下快捷鍵
- `packages/ui` 沒有指令面板的元件，也沒有相依 `cmdk`

## Goals / Non-Goals

**Goals:**

- 記得幾個字就到得了，不必先想在哪個專案、哪一頁
- 打字時不卡

**Non-Goals:**

- 找全文：規格、手冊與已封存都要另外建索引；名稱與需求標題已經夠用
- 在搜尋裡執行動作（開工、換主題）
- 找不在清單上的專案
- 放進 Desktop

## Decisions

### D1：先讀成一份名單，在前端比對

`apps/herd/core/src/search.rs` 的 `search_entries` 逐一專案讀出名單：種類、名稱、一行說明；規格另外帶需求標題。不讀任何文件的內文以外的部分，也不回傳全文。

前端拿到後在記憶體裡比對。3,000 個項目逐一比對字串只要幾毫秒，不必做索引。

不採用的做法：每打一個字就請 Rust 重找一次。每次都要重讀檔案。

### D2：打開搜尋時才讀，並記住結果

第一次打開搜尋時逐一專案讀取，一個專案讀完就送回一次。之後再打開時先用記住的名單，同時在背景重讀；規格檔案依修改時間決定要不要重新解析。

結果更新時，選到的那一項以種類、專案與名稱記住，不因為前面多了項目而改變。

不採用的做法：開 app 就讀所有專案。沒用到搜尋時白做，也拖慢啟動。

### D3：agent 直接用既有的狀態

agent 的名單來自 `herd-state` 事件，不經過 `search_entries`，所以打開的瞬間就有。

### D4：比對與排序放在一個純函式

`apps/herd/src/search.ts` 的 `match(entries, query, currentProject)`：以空白切成詞，每個詞都要出現在名稱、說明或需求標題其中之一；先比名稱符合，再比目前的專案，最後照原本清單的順序。已封存取最近的在前。

### D5：對話框用既有的元件

`SearchDialog.tsx` 用 `Dialog` 與 `Input`，清單依 WAI-ARIA 的 combobox 做法：焦點留在輸入框，用 `aria-activedescendant` 指出選到的那一項。

輸入法選字時的方向鍵與 Enter 不處理，沿用終端機那邊判斷輸入法組字中的做法。

不採用的做法：加入 `cmdk`。需要的只有上下選擇，多一個套件要在三個 app 之間維持同一份。

### D6：打開的動作沿用既有的導覽

選到一項後呼叫 `App.tsx` 既有的導覽：進入終端機、詳情堆疊、四頁。換專案時先換專案再推入那一份，所以左上角回到那個專案的清單。

⌘K 加進 `shortcuts.ts`；它在搜尋自己開著時也有作用，在其他對話框開著時沒有。

## Implementation Contract

**Tauri command**

- `search_entries`：參數是一個 `Channel`；每讀完一個專案送出 `{ project, entries: [{ kind, name, line, headings? }], failed: string | null }`，全部讀完時結束

`kind` 是 `change`、`discussion`、`spec`、`manual`、`archived`。手冊的 `name` 是檔名、`line` 是標題。

**失敗時**

- 一個專案讀不到：那一份的 `failed` 是原因，其他專案照常
- 沒有 Speclink 的專案：`entries` 是空的，不算失敗

**怎麼確認完成**

- `cargo test -p speclink-herd-core`：五種名單、需求標題、沒有 Speclink、讀不到、檔案沒改就不重新解析
- `npm test -w apps/herd`：比對與排序的每一種情況、3,000 項的比對時間、每條需求的情境，加 jest-axe

**範圍**

- 範圍內：搜尋的名單、比對、對話框、快捷鍵
- 範圍外：各頁自己的搜尋框、`speclink discuss search`、Desktop 的搜尋

## Risks / Trade-offs

- [規格很多，第一次讀得慢] → 一個專案一個專案送回，先用先到的
- [結果更新時選到的那一項跳走] → 以名稱記住選擇，不記位置
- [⌘K 和終端機裡的程式衝突] → ⌘ 的組合鍵本來就由 app 處理，不送進終端機
- [Windows 與 Linux] → 快捷鍵目前只在 macOS 有作用，和其他快捷鍵相同；按鈕在三個平台都能用
- [既有輸出的回歸] → 不碰 `speclink` 的輸出、golden 與 CLI 測試

## Open Questions

沒有未決的問題。
