## ADDED Requirements

### Requirement: 正式規格清單回應的摘要欄位

線上的正式規格清單回應裡，`specs` 的每一項 SHALL 在 `id` 與 `path` 之外增列四個選填欄位（鍵名 camelCase）：`purposeExcerpt`（字串）、`requirementCount`（整數）、`lastChange`（字串）、`lastChangeDate`（字串 `YYYY-MM-DD`）。四個欄位的意義與規則 SHALL 與 `speclink list --specs --json --detail` 的同名鍵相同。沒有值的欄位 SHALL 缺席（不序列化），SHALL NOT 以 null 或空字串佔位。`id` 與 `path` SHALL 不變。讀取端 SHALL 容許四個欄位全部缺席：舊版 Server 的回應只有 `id` 與 `path`，解讀它 SHALL NOT 失敗。這是讀取的回應，沒有版本衝突；離線與認證失效時的錯誤 SHALL 與加入這些欄位之前相同。

桌面協定的規格清單項 SHALL 這樣取得 Purpose 摘要與需求數：

- 本機專案：`requirementCount` 與 `purposeExcerpt` SHALL 與引擎對同一份規格輸出的值相同（引擎不輸出 `purposeExcerpt` 時，桌面的值是 null）；桌面既有的 `purposeTbd`、`traceCount` 與 `modifiedAt` SHALL 不變。
- 遠端專案：清單項 SHALL 帶上回應裡的 `requirementCount` 與 `purposeExcerpt`，並增列 `purposeTbd`（布林）：`purposeExcerpt` 以封存流程的佔位前綴開頭時為 true，否則為 false。連到舊版 Server 時回應沒有這些欄位，清單項 SHALL 只有名稱，SHALL NOT 帶 `purposeTbd`，清單照常載入。

#### Scenario: 回應帶出四個欄位

- **WHEN** 範圍的正式規格 auth 有 Purpose「登入與工作階段的行為契約。」、兩條需求，最新的 `@trace` 是 `source: add-sso`、`updated: 2026-11-20T10:00:00+08:00`；讀取端取得正式規格清單回應
- **THEN** auth 這一項含 `"purposeExcerpt": "登入與工作階段的行為契約。"`、`"requirementCount": 2`、`"lastChange": "add-sso"`、`"lastChangeDate": "2026-11-20"`

#### Scenario: 沒有值的欄位缺席

- **WHEN** 正式規格 search 沒有 `## Purpose` 段也沒有任何 `@trace`，有三條需求
- **THEN** search 這一項有 `id`、`path` 與 `"requirementCount": 3`，沒有 `purposeExcerpt`、`lastChange`、`lastChangeDate` 這三個鍵

#### Scenario: 解讀舊版 Server 的回應

- **WHEN** 回應的每一項只有 `id` 與 `path`
- **THEN** 解讀成功，四個欄位都是沒有值

#### Scenario: 桌面的遠端規格清單項帶摘要與佔位標記

- **WHEN** Desktop 載入一個遠端專案的規格清單，回應裡 auth 的 `purposeExcerpt` 是「登入與工作階段的行為契約。」、`requirementCount` 是 2，legacy 的 `purposeExcerpt` 以封存流程的佔位前綴開頭
- **THEN** auth 的清單項帶 `purposeExcerpt`、`requirementCount` 2 與 `purposeTbd` false；legacy 的清單項的 `purposeTbd` 是 true

#### Scenario: 桌面本機的值與引擎相同

- **WHEN** 對同一個本機專案，Desktop 載入規格清單，並執行 `speclink list --specs --json --detail`
- **THEN** 每一份規格在兩邊的 `requirementCount` 相同；`purposeExcerpt` 在引擎有輸出時兩邊相同，引擎不輸出時桌面的值是 null
