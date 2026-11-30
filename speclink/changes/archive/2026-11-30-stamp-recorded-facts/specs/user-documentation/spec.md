## ADDED Requirements

### Requirement: 文件說明章的殘留發現數、已不在的檔、蓋章時間與 commit 何時出現

動詞參考文件（中英兩版）列出關卡物件欄位的每一處（`show --json` 的欄位表、變更清單與單筆變更回應的欄位表）SHALL 列出 `outstanding`、`stampedAtTime` 與 `missing`，並 SHALL 寫明：`outstanding` 大於 0 代表章是帶 `--accept` 蓋的；`stampedAt` 是日期、`stampedAtTime` 帶時間與時區；`missing` 只在 `show --json --detail` 與單筆變更的回應出現；三個鍵在章沒有對應的記錄時不出現。文件裡關卡物件的範例 SHALL 與實際輸出一致：`stampedAt` SHALL 寫成 `YYYY-MM-DD` 的日期，SHALL NOT 寫成帶時間的值。`commit` 的說明 SHALL 寫明：CLI 只在工單 Scope 聯集的內容和 HEAD 相同時才記下它，所以先蓋章、之後才 commit 的章沒有 `commit`。

Node SDK 文件（中英兩版）說明封存前比對蓋章檔案的那一段 SHALL 寫明：

- 章的 `commit` 出現時，代表那個 commit 上 Scope 聯集的內容等於蓋章時的內容；沒有 `commit` 代表蓋章的內容當時沒有對應的 commit。
- 新增這個規則之前蓋的章，`commit` 是當時 checkout 的 HEAD，不保證含有蓋章的內容；有 `outstanding` 的章一定是照新規則蓋的。要確定時比對 `scope` 的指紋。
- 用 `missing` 確認蓋章時已刪除的檔在正式分支上也不存在。
- 用 `outstanding` 決定帶保留的章算不算通過；用 `stampedAtTime` 判斷兩個關卡的章哪一個比較新。
- 內嵌的宿主自己蓋章時，只在那個 commit 含有蓋章的內容時才在 stdin 的 JSON 給 `headCommit`。
- `change landed` 記下的 commit 是回報的人給的值，引擎不檢查它含有哪些內容；要確定時比對檔案的內容。

中英兩版 SHALL 在結構與事實上對等。

#### Scenario: 整合者照文件判斷帶保留的章

- **WHEN** 整合者讀 Node SDK 文件說明封存前比對的那一段，要在執行前掛鉤裡拒絕帶保留的章
- **THEN** 文件說明讀 `review.outstanding` 與 `verify.outstanding`、大於 0 代表帶 `--accept`，不需要翻正式規格

#### Scenario: 動詞參考文件的範例和實際輸出一致

- **WHEN** 比對動詞參考文件（中英兩版）裡每一個關卡物件的範例與 `speclink show <change> --json --detail` 對同樣資料的實際輸出
- **THEN** 範例的 `stampedAt` 是日期，帶時間的值在 `stampedAtTime`；範例沒有實際輸出不會有的鍵

#### Scenario: 文件說明沒有 commit 的章

- **WHEN** 整合者讀到一個有 `scope`、沒有 `commit` 的章，查閱 Node SDK 文件
- **THEN** 文件說明這代表蓋章時 Scope 聯集的內容和 HEAD 不同，並指引改用 `scope` 的指紋比對

#### Scenario: 中英兩版對等

- **WHEN** 執行文件的中英對照檢查（`node --test scripts/*.test.mjs scripts/*/*.test.mjs`）
- **THEN** 檢查通過，兩版的章節結構與新增的欄位說明一致
