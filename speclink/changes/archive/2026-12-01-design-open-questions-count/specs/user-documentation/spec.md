## ADDED Requirements

### Requirement: 文件說明待決問題數，以及文件的歷史由宿主保存

動詞參考文件（中英兩版）SHALL 在 `list --json --detail` 的欄位表與 `show` 一節寫明 `openQuestions`：它是設計文件第一個 `## Open Questions` 段落裡最上層清單項目的數量；巢狀的子項目、圍欄程式碼區塊與 HTML 註解裡的行不算；引擎不判讀項目的文字，所以寫成清單項目的「無」算 1、寫成一句話的「無」算 0；沒有設計文件、沒有這個段落或 metadata 無法解析時鍵不出現；只回數量，問題的文字從 `show --json` 的 `design` 鍵讀。同一處 SHALL 寫明連到舊版 Server 時清單的這個鍵不出現、指令不失敗，以及 `show` 不必等 Server 升級。

Node SDK 文件（中英兩版）說明「在提交函式記下最後一次寫入」的段落 SHALL 補一句：要回答「誰在什麼時候改了哪份文件、改了什麼」時，在同一個提交函式、同一次交易裡存每一版的內容、`actor`、`command` 與時間；引擎不提供文件的歷史，也不回報規格差異被誰改過。中英兩版 SHALL 在結構與事實上對等。

#### Scenario: 讀者照文件判讀問題數

- **WHEN** 讀者查動詞參考文件，要知道 `openQuestions` 是 0 與這個鍵不出現的差別
- **THEN** 文件說明 0 表示設計文件有 `## Open Questions` 段落而沒有清單項目，鍵不出現表示沒有設計文件、沒有這個段落或 metadata 無法解析

#### Scenario: 整合者照文件自己保存每一版

- **WHEN** 整合者讀 Node SDK 文件，要在自己的畫面顯示一份規格差異被誰改過與前後的內容
- **THEN** 文件說明引擎不提供這份資料，並說明在提交函式存每一版的內容、`actor`、`command` 與時間的做法

#### Scenario: 中英兩版對等

- **WHEN** 執行文件的中英對照檢查（`node --test scripts/*.test.mjs scripts/*/*.test.mjs`）
- **THEN** 檢查通過
