## ADDED Requirements

### Requirement: 已封存變更清單的說明那一行

`speclink list --archived --json` 的 `archived` 每一項 SHALL 在既有的鍵之外增列 `whyExcerpt`（字串，鍵名 camelCase）：該已封存變更的提案第一個 `## Why` 段落裡第一個有內容的行的原文（去掉前後空白），SHALL NOT 截斷。規則 SHALL 與「清單的詳細輸出與 show 帶說明、階段與時間」的 `whyExcerpt` 完全相同：空行、`#` 開頭的行（例如 `### 子標題`）與 HTML 註解（從 `<!--` 開頭的行起，到第一個含 `-->` 的行為止）SHALL NOT 算內容；`## ` 開頭的行結束段落；後面的 `## Why` 段落 SHALL NOT 遞補。封存的文件沒有提案、提案沒有 `## Why` 段落或第一個 Why 段落裡沒有內容時 SHALL 不輸出這個鍵，SHALL NOT 輸出 null 或空字串。同一個變更在封存之前於 `speclink list --json --detail` 的 `whyExcerpt`，與封存之後在這份清單的 `whyExcerpt` SHALL 相同。

這個鍵只取自提案：metadata 無法解析的已封存變更，提案有內容時 SHALL 照樣帶 `whyExcerpt`。這一點刻意與進行中變更的清單不同（那裡 metadata 損壞的變更不帶詳細輸出的鍵），因為已封存清單的每一項本來就只依封存的文件各自判定。

這是刻意變更：先前這份輸出沒有 `whyExcerpt`。既有的鍵、值、項目的順序，以及沒有已封存變更時的 `{ "archived": [] }` SHALL 不變。這條需求 SHALL NOT 新增子指令或旗標，指令不讀 stdin；`--archived` 既有的限制（要和 `--json` 並用，不能和 `--specs`、`--changes`、`--detail` 並用）與違反時的非零 exit code、stderr 訊息、stdout 沒有輸出 SHALL 不變。`--archived` 沒有人眼輸出，`--no-color` 對 JSON 輸出沒有作用。輸出 SHALL 不隨 `locale`（`tw`、`ja`、`en` 或未設定）改變：`whyExcerpt` 是提案的原文，不翻譯。指令只讀取，SHALL NOT 寫入任何檔案，`.meta.yaml` 與 `.speclink/` 底下的檔案 SHALL 不變。不帶 `--archived` 的 `speclink list` 的人眼輸出與 `--json` 輸出 SHALL 維持既有的位元級輸出。

三種執行方式對相同的資料 SHALL 輸出相同的 `whyExcerpt`：本機專案、連到遠端的 CLI、宿主套件。連到遠端的 CLI SHALL 以既有的已封存清單回應取得它，SHALL NOT 對每個已封存的變更另外發一次請求。連到不提供這個欄位的舊版 Server 時，鍵 SHALL 不出現，指令 SHALL NOT 失敗。離線或認證失效時 SHALL 與加入這個鍵之前相同地失敗。這個動詞只讀取，沒有 revision 衝突的情況。經宿主套件執行時，執行前掛鉤收到的命令名稱（`list`）與參數（`archived` 是 true）SHALL 不變；全部已封存變更的提案 SHALL 與清單原本讀的文件在同一次批次讀取裡取得，對儲存的呼叫 SHALL 維持一次列出封存區加一次讀取。

#### Scenario: 有 Why 內容的項目帶出說明

- **WHEN** 專案有兩個已封存的變更：`2026-11-22-add-two` 的提案 Why 段落第一行是「看板搜尋列缺席，跨卡找東西只能逐欄翻。」，`2026-11-10-old-one` 的封存文件裡沒有提案；執行 `speclink list --archived --json`
- **THEN** exit code 是 0；`2026-11-22-add-two` 這一項有 `"whyExcerpt": "看板搜尋列缺席，跨卡找東西只能逐欄翻。"`；`2026-11-10-old-one` 這一項沒有 `whyExcerpt` 這個鍵；兩項既有的鍵與值和加入這個鍵之前相同

#### Scenario: 各種提案內文對應的輸出

- **WHEN** 已封存變更的提案是下表的各種內文，執行 `speclink list --archived --json`
- **THEN** 每一項的 `whyExcerpt` 如下表

##### Example: 提案內文與輸出

| 提案內文 | `whyExcerpt` |
| --- | --- |
| `## Why` 之後第一個非空行是「登入需要第二道規則。」 | `登入需要第二道規則。` |
| `## Why` 之後先是 `### 背景`，再是「舊的清單太慢。」 | `舊的清單太慢。` |
| `## Why` 之後先是一段三行的 HTML 註解，再是「匯出會漏檔。」 | `匯出會漏檔。` |
| `## Why` 的第一行有 200 個字元 | 完整的 200 個字元，不截斷 |
| 第一行前後有空白：`  修正排序。  ` | `修正排序。` |
| 沒有 `## Why` 段落 | 鍵不出現 |
| 第一個 `## Why` 段落沒有內容，後面另有一個有內容的 `## Why` | 鍵不出現 |
| 封存的文件裡沒有提案 | 鍵不出現 |

#### Scenario: 封存前後的值相同

- **WHEN** 進行中的變更 demo 在 `speclink list --json --detail` 的 `whyExcerpt` 是「Demo 需要一行說明。」，把它封存之後執行 `speclink list --archived --json`
- **THEN** demo 封存後的那一項 `whyExcerpt` 是「Demo 需要一行說明。」

#### Scenario: metadata 無法解析時照樣帶出

- **WHEN** 已封存變更 `2026-11-01-broken` 的 metadata 無法解析，它的提案 Why 段落第一行是「修正登入重複送出。」，執行 `speclink list --archived --json`
- **THEN** 指令成功；這一項有 `"whyExcerpt": "修正登入重複送出。"`，沒有 `createdBy`、`fromDiscussions`、`fields`，兩個結局都是 `none`

#### Scenario: 三種執行方式輸出相同

- **WHEN** 本機專案、一台 Server 與一個宿主套件的儲存含相同的已封存變更（其中至少一個的提案有 Why 內容、一個沒有提案），分別執行 `speclink list --archived --json`、連到該 Server 執行同一個指令、以及經 `host.dispatch` 執行同一個 argv
- **THEN** 三個結果的 `archived` 深度相等，有 Why 內容的那一項在三個結果裡都有相同的 `whyExcerpt`

#### Scenario: 連到舊版 Server 時鍵不出現

- **WHEN** CLI 連到一台已封存清單的項目沒有 `whyExcerpt` 的 Server，執行 `speclink list --archived --json`
- **THEN** 指令成功，每一項都沒有 `whyExcerpt`，其餘的鍵照常輸出

#### Scenario: 宿主套件對儲存的呼叫數不變

- **WHEN** 宿主的儲存有三個已封存的變更，每一個都有提案；經 `host.dispatch` 執行 `['list', '--archived', '--json']`，並記錄儲存收到的呼叫
- **THEN** 儲存收到一次列出封存區與一次讀取，沒有收到寫入；三項都有 `whyExcerpt`；執行前掛鉤被問一次，命令名稱是 `list`、參數裡 `archived` 是 true

#### Scenario: 旗標的限制不變

- **WHEN** 分別執行 `speclink list --archived` 與 `speclink list --archived --json --detail`
- **THEN** 兩次都以非零 exit code 結束，stderr 的訊息與加入這個鍵之前相同，stdout 沒有輸出

#### Scenario: 離線時與之前相同地失敗

- **WHEN** CLI 連到的 Server 無法連線，執行 `speclink list --archived --json`
- **THEN** exit code 與 stderr 訊息與執行 `speclink list --json` 時相同，stdout 沒有輸出
