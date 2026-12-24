## ADDED Requirements

### Requirement: 已蓋章關卡的沿用時間

`speclink show <change> --json`（帶或不帶 `--detail`）與 `speclink list --json --detail` 的 `review` 與 `verify` 物件，在章曾於合併時沿用時 SHALL 增列選填的 `carriedAt`。

- 型別為字串，值 SHALL 是 metadata 記下的原樣：RFC 3339、帶時區。
- 章沒有沿用過時 SHALL 不出現，輸出維持既有的位元級內容。
- `state` 不是 `stamped` 時 SHALL 不出現。
- `stampedAt` 與 `stampedAtTime` SHALL 維持當初蓋章的時間。
- 本機專案、連到遠端的 CLI 與宿主套件對相同的資料 SHALL 輸出相同的值；連到不回報這個欄位的舊版 Server 時 SHALL 不出現，指令 SHALL NOT 失敗。
- 人眼輸出與不帶 `--detail` 的 `speclink list --json` SHALL 維持不變；`--no-color` 與 `locale` 不影響這個鍵。

#### Scenario: 沿用過的章帶出時間

- **WHEN** demo 的審查章記有 `reviewed_carried_at: 2026-12-24T10:00:00+08:00`，執行 `speclink show demo --json`
- **THEN** `review` 含 `"carriedAt": "2026-12-24T10:00:00+08:00"`，`stampedAt` 仍是當初蓋章的日期

#### Scenario: 沒有沿用過的章不變

- **WHEN** 章沒有沿用記錄，執行 `speclink show demo --json --detail`
- **THEN** `review` 沒有 `carriedAt`，輸出與新增這條需求前逐位元相同

#### Scenario: 舊版 Server 沒有這個欄位

- **WHEN** 連到不回報 `carriedAt` 的舊版 Server，執行 `speclink show demo --json`
- **THEN** exit code 是 0，`review` 沒有 `carriedAt`，其他鍵照常
