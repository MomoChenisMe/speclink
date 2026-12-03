## ADDED Requirements

### Requirement: 產出政策的對話用語選項

產出流程頁的產出政策卡 SHALL 在 spec_locale 列之後、tdd 列之前顯示「對話用語」列，列右側是下拉。local 專案與遠端專案 SHALL 都顯示這一列。

文案：

| 介面語言 | 列標籤 | 兩個選項 | 列說明 |
| -------- | ------ | -------- | ------ |
| zh-TW | 對話用語 | 白話、技術 | 說明 AI 在對話裡的說法：白話不講程式內部的名稱，技術照程式的名稱講；只影響對話，不影響文件 |
| en | Conversation wording | Plain、Technical | 同一段說明的英文 |

- 列標籤 SHALL 用概念名，SHALL NOT 顯示鍵名 conversation；鍵名只出現在頁標題下的等寬註記，該註記所列的鍵 SHALL 含 conversation。
- 下拉 SHALL 恰有「白話」與「技術」兩個可選的選項，SHALL NOT 另有「未設定」選項。
- 這一列 SHALL 只用中性色；只有儲存值無效時用既有的警示樣式。

載入：

- 設定的 conversation 未設定或為 plain 時，下拉 SHALL 選中「白話」。
- conversation 為 technical 時，下拉 SHALL 選中「技術」。
- 下拉 SHALL 顯示設定檔的正典值，SHALL NOT 套用 SPECLINK_CONVERSATION 環境變數。

存檔（與產出政策卡的其他列同一顆儲存鈕）：

- 選「技術」SHALL 寫入 conversation: technical。
- 選「白話」SHALL 移除 conversation 鍵（設回預設即移除鍵）；檔案原本明寫 conversation: plain 時同樣移除。
- 其他鍵（含 context、rules、review、subagent_model 與其他政策欄位）SHALL 逐字元不變。
- 存檔 SHALL NOT 觸發技能檔同步。

儲存值無效（conversation 是字串但不是 plain 也不是 technical）時，SHALL 沿用政策下拉未知值的既有呈現：下拉顯示該原始值並帶無效標註與警示樣式，列下方顯示引導改選的提示文字；SHALL NOT 呈現為空白，SHALL NOT 於讀取時自動改寫儲存值。使用者改選並儲存後 SHALL 以所選的值覆蓋，提示文字 SHALL 消失。

遠端專案：

- 值 SHALL 來自 server 的 policy 文件；儲存 SHALL 帶 expected revision。
- 收到 revision 衝突時，頁頂的逐欄位對照 SHALL 含「對話用語」一列（server 現值｜我的輸入），值以「白話」「技術」顯示；使用者的輸入 SHALL 原樣保留。
- policy 寫入權為假（reader）時這一列 SHALL 唯讀。
- 連線離線或認證失效時，儲存 SHALL 沿用產出政策卡既有的失敗浮出，下拉 SHALL 保留使用者的選擇，SHALL NOT 顯示為已儲存。

設定檔解析失敗時，這一列 SHALL 與產出政策卡的其他列一起停用。

#### Scenario: 產出政策卡顯示對話用語列

- **WHEN** 使用者於 local 專案開啟專案設定的產出流程頁，介面語言分別為 zh-TW 與 en
- **THEN** 產出政策卡在 spec_locale 列之後、tdd 列之前有一列下拉；zh-TW 的列標籤是「對話用語」、選項是「白話」與「技術」；en 的列標籤是 Conversation wording、選項是 Plain 與 Technical；頁標題下的等寬註記所列的鍵含 conversation

#### Scenario: 載入反映設定檔的值

- **WHEN** 設定檔的 conversation 依下表設定，使用者開啟產出流程頁
- **THEN** 下拉選中下表「選中的選項」欄的那一個，沒有無效標註

##### Example: 載入的對照

| speclink/config.yaml 的 conversation | 選中的選項 |
| ------------------------------------ | ---------- |
| 未寫 conversation | 白話 |
| conversation: plain | 白話 |
| conversation: technical | 技術 |

#### Scenario: 存檔的寫入效果

- **WHEN** 使用者依下表改選下拉並按儲存
- **THEN** 重新讀取 speclink/config.yaml 得到下表「寫入後」欄的結果，rules 與 context 的內容與寫入前逐字元一致，技能檔沒有被重新產生

##### Example: 存檔的對照

| 操作前檔案狀態 | 表單操作 | 寫入後 |
| -------------- | -------- | ------ |
| 無 conversation 鍵 | 選「技術」 | 新增 conversation: technical |
| conversation: technical | 選「白話」 | conversation 鍵被移除 |
| conversation: plain | 不改這一列，把 tdd 切開啟 | conversation 鍵被移除，新增 tdd: true |
| conversation: technical | 不改這一列，把 tdd 切開啟 | conversation: technical 逐字元不變，新增 tdd: true |

#### Scenario: 環境變數不影響下拉

- **WHEN** 設定 SPECLINK_CONVERSATION=technical 後啟動 Desktop，設定檔未寫 conversation，使用者開啟產出流程頁並直接按儲存
- **THEN** 下拉選中「白話」；儲存後設定檔仍無 conversation 鍵

#### Scenario: 無效的儲存值顯性呈現且不被改寫

- **WHEN** 設定檔寫 conversation: casual，使用者開啟產出流程頁
- **THEN** 下拉顯示 casual 並帶無效標註與警示樣式，列下方出現改選「白話」或「技術」的提示文字；未執行任何儲存動作前，設定檔的值仍為 casual

#### Scenario: 改選合法值即修復

- **WHEN** 於上述狀態，使用者改選「技術」並儲存
- **THEN** 設定檔的 conversation 成為 technical，下拉正常顯示「技術」，無效標註與提示文字消失

#### Scenario: 遠端專案的儲存與衝突

- **WHEN** active 專案為遠端 workspace 且使用者具 policy 寫入權，把對話用語改選「技術」並儲存；另一位使用者在這之前已儲存過同一 scope 的 policy
- **THEN** 第一種情況（沒有別人先寫）儲存成功、revision 前進、server 端 config 含 conversation: technical；第二種情況收到 revision 衝突，下拉保留「技術」，頁頂的逐欄位對照含「對話用語」一列，顯示 server 現值與我的輸入

#### Scenario: 遠端專案的 reader 唯讀

- **WHEN** role 為 reader 的使用者於遠端專案開啟產出流程頁
- **THEN** 對話用語列呈現現值但下拉停用，儲存停用並附角色說明

#### Scenario: 遠端離線或認證失效時儲存失敗浮出

- **WHEN** 遠端專案的連線離線或認證失效，使用者把對話用語改選「技術」並儲存
- **THEN** 儲存失敗的訊息浮出，下拉保留「技術」，頁面不顯示為已儲存

#### Scenario: 設定檔解析失敗時停用

- **WHEN** config.yaml 被外部改壞為無法解析，使用者開啟產出流程頁
- **THEN** 頁內浮出解析失敗說明，對話用語列與產出政策卡的其他列一起停用

## MODIFIED Requirements

### Requirement: 產出流程頁
<!-- BEFORE: 產出政策卡只有 locale、spec_locale 兩列下拉與 tdd、audit、worktree 三列開關 -->

專案設定 SHALL 提供「產出流程」分類頁（分類標籤與頁標題皆為「產出流程」；原頁籤標籤直出「Schema」的例外隨頁籤消失而退場）。頁內第一張卡 SHALL 為「產出政策」，由上而下依序是：locale、spec_locale 與對話用語三列（列右側下拉）、tdd／audit／worktree 三列（列右側開關）、底部的儲存與訊息列（寫入語意見需求「設定頁圖形化讀寫兩層設定」「產出政策的 worktree 開關」「產出政策的對話用語選項」）。第二張卡 SHALL 為「產出流程」：列出每個可解析的 schema（顯示名稱、來源層級、artifact 圖），並可點入唯讀詳情——含每個 artifact 的 description、instruction 與 template 全文。詳情 SHALL 為唯讀；內建 schema 的內容不可在 desktop 編輯。清單資料 SHALL 由 desktop core 以引擎的解析函式在本地組裝，不經 server 端點。專案說明頁與產出規則頁 SHALL NOT 含產出流程內容。

#### Scenario: 產出流程自成一頁

- **WHEN** 使用者開啟專案設定（local 模式）並點分類欄「產出流程」
- **THEN** 頁標題為「產出流程」，頁內依序為產出政策卡（三列下拉、三列開關）與產出流程卡（schema 清單）；專案說明頁與產出規則頁內無此內容

#### Scenario: 清單列出可解析的 schema

- **WHEN** 使用者開啟產出流程頁（local 模式，專案有一個自訂 schema）
- **THEN** 產出流程卡顯示內建 spec-driven 與該自訂 schema，各自帶來源層級與 artifact 圖

#### Scenario: 詳情唯讀呈現內容

- **WHEN** 使用者點入 spec-driven 的詳情
- **THEN** 顯示四個 artifact 各自的 description、instruction 與 template 全文，無任何編輯入口

##### Example: 清單一列的形狀

| 欄位 | 值（內建為例） |
|------|----------------|
| 名稱 | spec-driven |
| 來源層級 | 內建 |
| artifact 圖 | proposal → design → specs → tasks |
