## ADDED Requirements

### Requirement: 正式規格清單回應攜帶摘要欄位

`GET /specs` 回應的 `specs` 每一項 SHALL 帶 `requirementCount`，並在有值時帶 `purposeExcerpt`、`lastChange` 與 `lastChangeDate`；值 SHALL 與引擎對同一份儲存執行 `speclink list --specs --json --detail` 的同名鍵相同。回應 SHALL 一律帶這些欄位，SHALL NOT 需要查詢參數。`id`、`path`、項目的順序、狀態碼、ETag 與 `If-None-Match` 的行為、以及角色與範圍的檢查 SHALL 不變。

入口問執行前掛鉤時，命令名稱 SHALL 仍是 `list`、參數 `specs` SHALL 是 true；參數 `detail` SHALL 是 true（刻意變更：先前是 false）。掛鉤拒絕時回應 SHALL 與之前相同（409、reason 為 refused），儲存 SHALL 連讀取都沒有收到。沒有身分（401）與範圍清單對不到專案或 repo（404）的回應 SHALL 不變。

全部規格文件的內容 SHALL 以一次批次讀取取得，SHALL NOT 每一份規格各讀一次。這條路由只讀取，沒有版本衝突的情況。

#### Scenario: 回應帶出摘要欄位

- **WHEN** 範圍有正式規格 auth（Purpose「登入與工作階段的行為契約。」、兩條需求、最新的 `@trace` 是 `source: add-sso`、`updated: 2026-11-20T10:00:00+08:00`），有讀取權限的呼叫者送出 `GET /specs`
- **THEN** 回應是 200，auth 這一項含 `"purposeExcerpt": "登入與工作階段的行為契約。"`、`"requirementCount": 2`、`"lastChange": "add-sso"`、`"lastChangeDate": "2026-11-20"`，與經宿主套件執行 `speclink list --specs --json --detail` 的同一項相同

#### Scenario: 用回應的 ETag 輪詢時照舊回 304

- **WHEN** 呼叫者拿上一次 `GET /specs` 回應的 ETag，以 `If-None-Match` 送出 `GET /sync-state`，範圍沒有變動
- **THEN** 回應是 304，沒有本文；儲存沒有收到任何文件讀取

#### Scenario: 掛鉤看到詳細清單的參數

- **WHEN** 執行前掛鉤記下每次收到的命令名稱與參數並一律放行，把 `GET /specs` 交給入口
- **THEN** 掛鉤被問正好一次，命令名稱是 `list`，參數裡 `specs` 是 true、`detail` 是 true

#### Scenario: 掛鉤拒絕時不讀取

- **WHEN** 執行前掛鉤對命令 `list` 回答拒絕，把 `GET /specs` 交給入口
- **THEN** 回應是 409、reason 為 refused；儲存沒有收到任何列出或讀取

#### Scenario: 沒有身分時被拒絕

- **WHEN** 沒有帶憑證的請求送出 `GET /specs`
- **THEN** 回應是 401，與加入這些欄位之前相同
