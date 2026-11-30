## ADDED Requirements

### Requirement: 已蓋章關卡的殘留發現數、蓋章時間與已不在的檔

`speclink show <change> --json` 與 `speclink list --json --detail` 輸出的 `review` 與 `verify` 物件，在 `state` 為 `stamped` 時 SHALL 增列兩個選填的鍵：

- `outstanding`（整數）：章記下的殘留必修發現數（見 review-station「審查蓋章記錄殘留的必修發現數與已不在的檔」與 verify-station 的對應需求）。章沒有這個記錄時 SHALL 不出現。大於 0 SHALL 代表這個章是帶 `--accept` 蓋的。
- `stampedAtTime`（字串）：蓋章的時間，RFC 3339、帶時區、到秒，值 SHALL 是 metadata 記下的原樣。metadata 的蓋章時間只有日期時 SHALL 不出現。既有的 `stampedAt` SHALL 維持 `YYYY-MM-DD` 的日期，SHALL NOT 因為這個鍵改變。

`speclink show <change> --json --detail` 的已蓋章關卡 SHALL 另外增列選填的 `missing`（字串陣列）：章記下的、蓋章時已不在的路徑，以 `/` 分隔，順序 SHALL 與 metadata 記下的順序相同。章沒有記下任何這種路徑時 SHALL 不出現（SHALL NOT 輸出空陣列）。不帶 `--detail` 的 `show --json` 與 `list --json --detail` SHALL NOT 含 `missing`，和 `scope` 同一條規則。

這是刻意的輸出變更：變更前已蓋章的關卡沒有這三個鍵；變更後有記錄的章多出它們，既有的鍵、值與順序規則不變。新增這條需求之前蓋的章沒有 `outstanding` 與 `missing` 的記錄，它們的輸出除了 `stampedAtTime`（metadata 本來就帶時間時）以外 SHALL 與變更前相同。`state` 為 `inProgress` 的關卡、沒有記錄而不輸出的關卡、`speclink list --json`（不帶 `--detail`）與所有人眼輸出 SHALL 維持既有的位元級輸出；`--no-color` 對 JSON 輸出沒有作用。輸出 SHALL 不隨 `locale`（`tw`、`ja`、`en` 或未設定）改變。這些鍵 SHALL NOT 使任何指令多寫檔案。

三種執行方式對相同的資料 SHALL 輸出相同的三個鍵：本機專案、連到遠端的 CLI、宿主套件（`host.dispatch`、掛鉤的 `read`、Node 的 `engine.dispatch`）。連到遠端的 CLI SHALL 以既有的變更回應組出它們，SHALL NOT 另外發請求；連到不回報這些欄位的舊版 Server 時，三個鍵 SHALL 不出現，指令 SHALL NOT 失敗。離線或認證失效時 SHALL 與現在的 `show`、`list` 相同地失敗。這些動詞只讀取，沒有 revision 衝突的情況。

#### Scenario: 帶保留的章輸出殘留數、時間與已不在的檔

- **WHEN** demo 的審查章是帶 `--accept` 蓋的，metadata 記下 `reviewed_at: 2026-11-30T10:15:00+08:00`、`reviewed_outstanding: 2`、`reviewed_missing` 只含 `src/old.rs`，執行 `speclink show demo --json --detail`
- **THEN** exit code 是 0；`review` 含 `"outstanding": 2`、`"stampedAt": "2026-11-30"`、`"stampedAtTime": "2026-11-30T10:15:00+08:00"` 與 `"missing": ["src/old.rs"]`

##### Example: 各種章在三個輸出裡的新鍵

| 章的 metadata | `show --json` | `show --json --detail` | `list --json --detail` |
| --- | --- | --- | --- |
| 殘留 0、時間帶時區、沒有已不在的檔 | `outstanding` 0、`stampedAtTime` | 同左，沒有 `missing` | `outstanding` 0、`stampedAtTime` |
| 殘留 2、時間帶時區、一條已不在的檔 | `outstanding` 2、`stampedAtTime` | 同左，加 `missing`（一項） | `outstanding` 2、`stampedAtTime` |
| 舊章：沒有殘留數的記錄、時間帶時區 | 只有 `stampedAtTime` | 只有 `stampedAtTime` | 只有 `stampedAtTime` |
| 舊章：沒有殘留數的記錄、時間只有日期 | 三個鍵都沒有 | 三個鍵都沒有 | 三個鍵都沒有 |

#### Scenario: 不帶 --detail 時沒有 missing

- **WHEN** 對同一個 demo 執行 `speclink show demo --json` 與 `speclink list --json --detail`
- **THEN** 兩者的 `review` 都有 `outstanding` 與 `stampedAtTime`，都沒有 `missing`

#### Scenario: 進行中的關卡不變

- **WHEN** demo 的驗證有未結的工單，執行 `speclink show demo --json --detail`
- **THEN** `verify` 是 `state` 為 `inProgress` 的物件，沒有 `outstanding`、`stampedAtTime` 與 `missing`

#### Scenario: 連到遠端的 CLI 輸出相同

- **WHEN** 同一份資料分別放在本機專案與 Server 上，各自執行 `speclink show demo --json --detail`
- **THEN** 兩邊的 `review` 與 `verify` 物件相同

#### Scenario: 舊版 Server 不回報時鍵不出現

- **WHEN** 連到一個關卡回應沒有 `outstanding`、`stampedAtTime` 與 `missing` 的舊版 Server，執行 `speclink show demo --json --detail`
- **THEN** exit code 是 0，`review` 沒有這三個鍵，其他鍵照常輸出
