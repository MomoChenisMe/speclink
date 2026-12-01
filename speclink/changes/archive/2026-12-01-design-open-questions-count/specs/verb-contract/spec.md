## ADDED Requirements

### Requirement: show 與清單的詳細輸出帶待決問題數

`speclink show <change> --json` 的輸出與 `speclink list --json --detail` 的 `changes` 每一項 SHALL 在既有的鍵之外增列選填的 `openQuestions`（整數，鍵名 camelCase）：這個變更的設計文件裡還沒決定的問題數。`show` 的這個鍵 SHALL 不限 `--detail`；`list` 的這個鍵 SHALL 只在帶 `--detail` 時出現。

判定規則：

- 段落：設計文件裡第一個不在圍欄程式碼區塊與 HTML 註解裡、行首沒有空白或 tab、去掉行尾空白之後等於 `## Open Questions` 的行開始這個段落；下一個以 `## ` 開頭的行或文件結尾結束它。後面再出現的 `## Open Questions` SHALL NOT 計入。
- 計數：段落裡每一個最上層的清單項目算 1。最上層的清單項目是行首沒有任何空白或 tab，並且以 `- `、`* `、`+ ` 開頭，或以一到九位數字接 `.` 或 `)` 再接一個空白開頭的行。
- 不算的行：行首有空白或 tab 的行（巢狀的子項目與續行）；圍欄程式碼區塊裡的行（以三個以上的反引號或波浪號開頭的行開始一個區塊，下一個以同一種符號三個以上開頭的行結束它；區塊裡以 `## ` 開頭的行 SHALL NOT 結束段落）；HTML 註解裡的行（從去掉行首空白之後以 `<!--` 開頭的行起，到第一個含 `-->` 的行為止）。圍欄程式碼區塊與 HTML 註解 SHALL 從設計文件的開頭判定，不是從段落的開頭：它們裡面的 `## Open Questions` SHALL NOT 開始段落。
- 引擎 SHALL NOT 判讀清單項目的文字：寫成清單項目的「無」「None」同樣算 1。寫成一句話（不是清單項目）的「無」算 0。

出現條件：設計文件不存在、設計文件沒有 `## Open Questions` 段落，或變更的 metadata 無法解析時，`openQuestions` 這個鍵 SHALL 不出現，SHALL NOT 以 null 或 0 佔位。有這個段落而沒有任何最上層的清單項目時值 SHALL 是 0。`show` 以名稱讀到已封存的變更時 SHALL 以同一規則對封存的設計文件計數。`show` 的對象是正式規格時 SHALL NOT 輸出這個鍵。

這是刻意的輸出變更：變更前兩個輸出都沒有 `openQuestions`；變更後設計文件有這個段落的變更多出它，既有的鍵與值不變。不帶 `--detail` 的 `speclink list --json` 與兩個動詞的人眼輸出 SHALL 維持既有的位元級輸出；`--no-color` 對 JSON 輸出沒有作用；輸出 SHALL 不隨 `locale`（`tw`、`ja`、`en` 或未設定）改變，引擎 SHALL NOT 認得翻譯過的標題。這條需求 SHALL NOT 新增子指令或旗標；兩個動詞都不讀 stdin，成功時 exit code 為 0、JSON 印到 stdout；找不到變更時 `show` SHALL 維持既有的非 0 exit code 與 stderr 訊息。兩個動詞只讀取，SHALL NOT 建立或修改任何檔案（提案、設計、規格差異、metadata 與 `.speclink/` 底下的檔都不動）。

三種執行方式（本機專案、連到遠端的 CLI、宿主套件）對相同的資料 SHALL 輸出相同的 `openQuestions`。連到遠端的 CLI 執行 `show` 時 SHALL 以既有讀到的設計文件算出它，SHALL NOT 另外發請求；執行 `list --json --detail` 時 SHALL 以變更清單的回應取得它，SHALL NOT 對每個變更另外發一次請求。連到不提供這個欄位的舊版 Server 時，清單的這個鍵 SHALL 不出現，指令 SHALL NOT 失敗。兩個動詞不帶 revision 前置條件，SHALL NOT 產生 revision 衝突；離線或認證失效時 SHALL 與加入這個鍵之前相同地失敗。

#### Scenario: 清單的詳細輸出與 show 回報相同的問題數

- **WHEN** 變更 add-demo 的設計文件有 `## Open Questions` 段落，底下是「- 匯出要不要分頁？」與「- 權限跟誰走？」兩行，執行 `speclink list --json --detail` 與 `speclink show add-demo --json`
- **THEN** 兩者 exit code 為 0；清單裡 add-demo 這一項與 `show` 的輸出都含 `"openQuestions": 2`；兩個輸出既有的鍵與值不變

#### Scenario: 依結構計數

- **WHEN** 變更的設計文件的 `## Open Questions` 段落是下表各列的內容，執行 `speclink show <change> --json`
- **THEN** `openQuestions` 如下表

##### Example: 段落內容與問題數

| 段落內容 | `openQuestions` | 說明 |
| --- | --- | --- |
| 一句話「無。」 | 0 | 一句話不是清單項目 |
| 一句話「(none)」 | 0 | 同上 |
| 只有範本的那一行 HTML 註解 | 0 | 註解裡的行不算 |
| 「- 無。」一個清單項目 | 1 | 引擎不判讀文字 |
| 「- 甲？」底下縮排兩格的「- 甲的補充」，再一行「- 乙？」 | 2 | 巢狀的子項目不算 |
| 「1. 甲？」「2. 乙？」「3) 丙？」 | 3 | 編號清單算 |
| 「* 甲？」「+ 乙？」 | 2 | 三種項目符號都算 |
| 一行「- 甲？」，接著一個圍欄程式碼區塊，區塊裡有「- 不是問題」與「## 不是標題」，區塊之後一行「- 乙？」 | 2 | 區塊裡的行不算，也不結束段落 |
| 一行「- 甲？」，下一行是 `## Notes`，再下一行「- 不屬於這一段」 | 1 | 下一個二級標題結束段落 |
| 一行「- 甲？」，接著一個以三個波浪號開始的圍欄程式碼區塊，區塊裡有一行三個反引號、「- 不是問題」與「- 也不是」，三個波浪號結束區塊之後一行「- 乙？」 | 2 | 另一種符號不結束區塊 |
| 一行「- 甲？」，接著一行縮排兩格、以 `<!--` 開頭而沒有結尾的註解，下一行「- 註解裡」，再一行 `-->`，之後一行「- 乙？」 | 2 | 註解的起點不看行首空白 |

#### Scenario: 沒有設計文件或沒有這個段落時鍵不出現

- **WHEN** 變更 add-other 沒有設計文件，變更 add-plain 的設計文件只有 `## Context` 與 `## Decisions`，執行 `speclink list --json --detail`、`speclink show add-other --json` 與 `speclink show add-plain --json`
- **THEN** 三個輸出裡這兩個變更都沒有 `openQuestions` 這個鍵；其他鍵照常輸出

#### Scenario: 只認英文的標題，只算第一個段落

- **WHEN** 變更 a 的設計文件把標題寫成「## 待決問題」並在底下列兩個清單項目；變更 b 的設計文件有兩個 `## Open Questions` 段落，第一個有 1 個清單項目、第二個有 3 個
- **THEN** `speclink show a --json` 沒有 `openQuestions`；`speclink show b --json` 含 `"openQuestions": 1`

#### Scenario: 圍欄與註解裡的標題不開始段落

- **WHEN** 變更 a 的設計文件先在一個圍欄程式碼區塊裡寫了 `## Open Questions` 與「- 範例」，區塊之後才是 `## Open Questions` 段落，底下是「- 甲？」與「- 乙？」；變更 b 的設計文件只在圍欄程式碼區塊裡有 `## Open Questions`；變更 c 的設計文件只在 HTML 註解裡有 `## Open Questions`
- **THEN** `speclink show a --json` 含 `"openQuestions": 2`；`speclink show b --json` 與 `speclink show c --json` 沒有 `openQuestions`

#### Scenario: 縮排的標題不開始段落

- **WHEN** 變更 a 的設計文件在一個清單項目底下有一個縮排兩格的圍欄程式碼區塊，區塊裡有一行縮排兩格的 `## Open Questions` 與「- 範例」，之後才是從行首開始的 `## Open Questions` 段落，底下是「- 甲？」；變更 b 的設計文件只有一行縮排兩格的 `## Open Questions`，底下是「- 甲？」
- **THEN** `speclink show a --json` 含 `"openQuestions": 1`；`speclink show b --json` 沒有 `openQuestions`

#### Scenario: metadata 無法解析時鍵不出現

- **WHEN** 變更 broken 的 metadata 無法解析，它的設計文件的 `## Open Questions` 有 2 個清單項目，執行 `speclink list --json --detail` 與 `speclink show broken --json`
- **THEN** 兩個輸出裡 broken 都沒有 `openQuestions`；清單照舊帶 `metaError`，指令不失敗

#### Scenario: 不帶 detail 的清單與人眼輸出不變

- **WHEN** 變更 add-demo 的設計文件有 2 個待決問題，執行 `speclink list --json`、`speclink list --no-color` 與 `speclink show add-demo --no-color`
- **THEN** `list --json` 的輸出沒有 `openQuestions`；三個輸出與這條需求加入之前逐位元相同

#### Scenario: 已封存的變更與正式規格

- **WHEN** 變更 add-demo 帶著 2 個待決問題封存，之後執行 `speclink show add-demo --json` 與 `speclink show auth --item-type spec --json`
- **THEN** 前者（讀到已封存的 add-demo）含 `"openQuestions": 2`；後者沒有 `openQuestions`，與這條需求加入之前逐位元相同

#### Scenario: 輸出不隨語言改變

- **WHEN** 專案的 `locale` 分別是 `tw`、`ja`、`en` 與未設定，對同一個有 2 個待決問題的變更各執行一次 `speclink show add-demo --json`
- **THEN** 四次的輸出逐位元相同，都含 `"openQuestions": 2`

#### Scenario: 三種執行方式輸出相同

- **WHEN** 同一份資料分別放在本機專案、一台 Server 與內嵌宿主的儲存裡，各自執行 `speclink list --json --detail` 與 `speclink show add-demo --json`（宿主經 `dispatch`）
- **THEN** 三個清單的 add-demo 都含 `"openQuestions": 2`，三個 `show` 也是；連到遠端的 CLI 執行 `show` 時發出的請求和這條需求加入之前相同

#### Scenario: 連到舊版 Server

- **WHEN** CLI 連到一台變更清單的回應沒有 `openQuestions` 的舊版 Server，執行 `speclink list --json --detail` 與 `speclink show add-demo --json`
- **THEN** 兩個指令都成功；清單的每一項都沒有 `openQuestions`，其他鍵照常輸出；`show` 以讀到的設計文件算出 `"openQuestions": 2`

#### Scenario: 找不到變更、離線與認證失效

- **WHEN** 執行 `speclink show missing --json`（沒有這個名稱）；另外在 Server 連不上、以及存取金鑰失效時各執行一次 `speclink list --json --detail`
- **THEN** 三個指令都以非 0 exit code 結束，錯誤訊息印到 stderr，訊息與 exit code 和這條需求加入之前相同；stdout 沒有 JSON
