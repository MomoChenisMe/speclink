## ADDED Requirements

### Requirement: 結論的刀可寫多個變更名稱並以 set-cut 修正

內嵌 speclink-discuss 技能（事實來源 crates/engine/speclink-core/assets/skills/discuss.md，經 init 與 update 渲染至各工具的技能目錄）SHALL 在結論的寫法說明（「Conclusion bullets over prose」那一段）寫明：一刀預計轉出成多個變更時，那一刀的粗體內 SHALL 寫入每一個變更名稱，各自以反引號包住（``**cut N `change-a` `change-b`**``）。技能檔 SHALL 說明原因：speclink plan 與看板以粗體內的名稱在不在 promoted_to 判斷這一刀有沒有轉出。

技能檔 SHALL 在分期轉出的說明（「Staged cuts」那一段）規定：轉出之後變更名稱和結論粗體內的名稱不同時（改名或拆開），SHALL 執行 speclink discuss set-cut <slug> "<cut>" <change>... 把那一刀的名單改成實際的名稱；SHALL NOT 為了改名稱重新下結論，並說明理由（重新下結論會把這份討論轉出、還在進行中的每一個變更標成待重新反映）。這段文字 SHALL NOT 依規格資料夾是否位於這個 checkout 分成兩種寫法。渲染產物內容由 speclink-core 的 render_golden 測試（cargo test）保護，golden 快照更新屬刻意變更。

#### Scenario: 結論範本說明多個名稱

- **WHEN** 檢視渲染產出的 speclink-discuss 技能檔（claude 與 codex 兩工具）的結論寫法說明
- **THEN** 內容 SHALL 寫明一刀轉出成多個變更時粗體內寫入每一個名稱，並含 ``**cut N `change-a` `change-b`**`` 這種寫法的例子；render golden SHALL 同步反映

#### Scenario: 名稱對不上時指示 set-cut

- **WHEN** 檢視同一份技能檔的分期轉出說明
- **THEN** 內容 SHALL 指示執行 speclink discuss set-cut 修正那一刀的名單；SHALL 規定不以重新下結論修正名稱；兩種渲染（規格在不在這個 checkout）的這段文字相同
