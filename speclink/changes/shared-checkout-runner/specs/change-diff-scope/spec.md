## ADDED Requirements

### Requirement: review carry 遇到同時的寫入

`speclink review carry` 更新章之前 SHALL 再讀一次變更的 metadata，以及有章那一站的工單。和前置檢查時讀到的不同時，SHALL 以非零結束、stdout 為空、stderr 說明變更在核對期間被寫入並要求重跑，且零寫入：這段期間別人寫入的章、欄位與工單輪次 SHALL 保留。

結果是 `unchanged` 或 `needsRecheck` 時本來就不寫入，SHALL NOT 因為同時的寫入而拒絕。

#### Scenario: 核對期間落下另一站的章

- **WHEN** 變更 demo 只有審查章，review carry 讀完變更之後、寫入之前，另一個程序蓋了驗證章
- **THEN** 非零結束，stdout 為空，stderr 說明 demo 在核對期間被寫入並要求重跑；metadata 留有驗證章，審查章不變

#### Scenario: 核對期間多了一輪工單

- **WHEN** 審查站有章與未結的工單，review carry 讀完工單之後、寫入之前，另一個程序替工單加了一輪
- **THEN** 非零結束，零寫入；工單還在，而且有新加的那一輪
