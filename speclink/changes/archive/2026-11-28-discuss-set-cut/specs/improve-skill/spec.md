## ADDED Requirements

### Requirement: 結論的刀可寫多個變更名稱

內嵌 speclink-improve 技能（事實來源 crates/engine/speclink-core/assets/skills/improve.md，經 init 與 update 渲染至各工具的技能目錄）SHALL 在結論範本的說明寫明：一刀預計轉出成多個變更時，那一刀的粗體內 SHALL 寫入每一個變更名稱，各自以反引號包住（``**cut N `change-a` `change-b`**``）。這句說明 SHALL 與 speclink-discuss 技能的同一句規定一致。渲染產物內容由 speclink-core 的 render_golden 測試（cargo test）保護，golden 快照更新屬刻意變更。

#### Scenario: improve 的結論範本說明多個名稱

- **WHEN** 檢視渲染產出的 speclink-improve 技能檔（claude 與 codex 兩工具）的結論範本
- **THEN** 內容 SHALL 寫明一刀轉出成多個變更時粗體內寫入每一個名稱，並含 ``**cut N `change-a` `change-b`**`` 這種寫法的例子；render golden SHALL 同步反映
