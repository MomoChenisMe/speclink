## ADDED Requirements

### Requirement: 已封存清單回應攜帶說明欄位

`GET /archived` 回應的 `archived` 每一項 SHALL 在有值時帶 `whyExcerpt`；值 SHALL 與引擎對同一份儲存執行 `speclink list --archived --json` 的同名鍵相同，SHALL 由引擎的同一個實作算出，server 路由 SHALL NOT 另寫一份判斷。回應 SHALL 一律帶這個欄位，SHALL NOT 需要查詢參數。既有的欄位、項目的順序、狀態碼、ETag 與 `If-None-Match` 的行為、以及角色與範圍的檢查 SHALL 不變。

回填 SHALL NOT 多發儲存呼叫：全部已封存變更的提案 SHALL 與清單原本讀的文件在同一次批次讀取裡取得，這條路由對儲存的呼叫 SHALL 維持一次列出封存區加一次讀取。入口問執行前掛鉤時，命令名稱（`list`）與參數（`archived` 是 true）SHALL 不變；掛鉤拒絕時回應 SHALL 與之前相同（409、reason 為 refused），儲存 SHALL 連讀取都沒有收到。沒有身分（401）與範圍清單對不到專案或 repo（404）的回應 SHALL 不變。這條路由只讀取，沒有版本衝突的情況。

#### Scenario: 回應帶出說明欄位

- **WHEN** 範圍有已封存變更 `2026-11-22-add-two`（提案 Why 段落第一行是「看板搜尋列缺席，跨卡找東西只能逐欄翻。」）與 `2026-11-10-old-one`（沒有提案），有讀取權限的呼叫者送出 `GET /archived`
- **THEN** 回應是 200；`2026-11-22-add-two` 這一項含 `"whyExcerpt": "看板搜尋列缺席，跨卡找東西只能逐欄翻。"`，與經宿主套件執行 `speclink list --archived --json` 的同一項相同；`2026-11-10-old-one` 這一項沒有 `whyExcerpt` 這個鍵

#### Scenario: 對儲存的呼叫數不變

- **WHEN** 範圍有三個已封存的變更，每一個都有提案；記錄儲存收到的呼叫，送出 `GET /archived`
- **THEN** 儲存收到一次列出封存區與一次讀取，那一次讀取含三份提案；沒有收到寫入

#### Scenario: 掛鉤看到的命令不變

- **WHEN** 執行前掛鉤記下每次收到的命令名稱與參數並一律放行，把 `GET /archived` 交給入口
- **THEN** 掛鉤被問正好一次，命令名稱是 `list`，參數裡 `archived` 是 true

#### Scenario: 掛鉤拒絕時不讀取

- **WHEN** 執行前掛鉤對命令 `list` 回答拒絕，把 `GET /archived` 交給入口
- **THEN** 回應是 409、reason 為 refused；儲存沒有收到任何列出或讀取

#### Scenario: 沒有身分時被拒絕

- **WHEN** 沒有帶憑證的請求送出 `GET /archived`
- **THEN** 回應是 401，與加入這個欄位之前相同
