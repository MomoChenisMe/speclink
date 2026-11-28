## ADDED Requirements

### Requirement: 已封存清單回應的說明欄位

線上的已封存清單回應裡，`archived` 的每一項 SHALL 增列一個選填欄位 `whyExcerpt`（字串，鍵名 camelCase）。它的意義與規則 SHALL 與 `speclink list --archived --json` 的同名鍵相同：已封存變更的提案第一個 Why 段落裡第一個有內容的行的原文，不截斷。沒有值時欄位 SHALL 缺席（不序列化），SHALL NOT 以 null 或空字串佔位。既有欄位的名稱、型別與出現條件 SHALL 不變。讀取端 SHALL 容許這個欄位缺席：舊版 Server 的回應沒有它，解讀 SHALL NOT 失敗，讀取端 SHALL NOT 偽造預設值；舊的讀取端收到這個欄位時 SHALL 能照常解析回應。這是讀取的回應，沒有版本衝突；離線與認證失效時的錯誤 SHALL 與加入這個欄位之前相同。

桌面協定的遠端已封存清單項 SHALL 把回應的 `whyExcerpt` 原樣帶到清單項，已封存卡片的描述列 SHALL 顯示它，與本機專案的卡片相同。回應沒有這個欄位時（舊版 Server，或該變更沒有 Why 內容），清單項 SHALL NOT 帶這個鍵，描述列缺席，清單照常載入。本機專案的已封存清單項 SHALL 不變。

#### Scenario: 回應帶出說明欄位

- **WHEN** 範圍有已封存變更 `2026-11-22-add-two`，它的提案 Why 段落第一行是「看板搜尋列缺席，跨卡找東西只能逐欄翻。」；讀取端取得已封存清單回應
- **THEN** 這一項含 `"whyExcerpt": "看板搜尋列缺席，跨卡找東西只能逐欄翻。"`，其餘欄位和加入這個欄位之前相同

#### Scenario: 沒有值時欄位缺席

- **WHEN** 已封存變更 `2026-11-10-old-one` 的封存文件裡沒有提案
- **THEN** 這一項序列化後沒有 `whyExcerpt` 這個鍵

#### Scenario: 解讀舊版 Server 的回應

- **WHEN** 回應的每一項都沒有 `whyExcerpt`
- **THEN** 解讀成功，每一項的這個欄位都是沒有值

#### Scenario: 桌面的遠端已封存卡片有描述列

- **WHEN** Desktop 連到提供 `whyExcerpt` 的 Server，載入已封存清單，其中 `2026-11-22-add-two` 的回應帶 `whyExcerpt`、`2026-11-10-old-one` 沒有
- **THEN** `2026-11-22-add-two` 的清單項帶同一個 `whyExcerpt`，卡片顯示描述列；`2026-11-10-old-one` 的清單項沒有這個鍵，卡片沒有描述列

#### Scenario: 桌面連到舊版 Server 時清單照常載入

- **WHEN** Desktop 連到不提供 `whyExcerpt` 的舊版 Server，載入已封存清單
- **THEN** 清單載入成功，每一張卡片都沒有描述列，名稱、日期與任務數照常顯示
