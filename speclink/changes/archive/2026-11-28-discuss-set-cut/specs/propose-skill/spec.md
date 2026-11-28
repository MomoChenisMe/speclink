## ADDED Requirements

### Requirement: 從討論建立變更前對照結論各刀的名稱

內嵌 speclink-propose 技能（事實來源 crates/engine/speclink-core/assets/skills/propose.md，經 init 與 update 渲染至各工具的技能目錄）SHALL 於「以 --from-discussion 建立變更」那一步、在最後一刀的判定之前，規定名稱對照：代理人 SHALL 讀取討論記錄 Conclusion 的 Decision 段各刀粗體內的變更名稱，與本次要建立的變更名稱比對，並依下列情況處理：

- 名稱在某一刀的粗體內：SHALL 直接建立變更。
- 名稱取代某一刀原訂的名稱，或這一刀被拆成多個變更：SHALL 先執行 speclink discuss set-cut <slug> "<cut>" <change>...，把那一刀的完整名單（拆開時是全部要建立的名稱）寫進結論的粗體，再建立變更；拆開時 SHALL 只在最後一個帶 --last（沿用「從討論轉出最後一刀時帶 --last」的規定）。
- 名稱不屬於結論的任何一刀：SHALL 照常建立變更，並在收尾摘要寫明這個變更是結論以外的變更、不算任何一刀。
- 結論沒有分刀：SHALL NOT 做這項比對。

技能檔 SHALL 說明原因：speclink plan 與看板只看粗體內的名稱在不在 promoted_to，名稱對不上的那一刀會一直被列為尚未轉出。技能檔 SHALL 規定名稱對不上時 SHALL NOT 以重新下結論修正，並說明理由（重新下結論會把這份討論轉出、還在進行中的每一個變更標成待重新反映）。技能檔 SHALL 說明先前已經以其他名稱轉出的刀也用同一個動詞把名單改成實際的名稱。技能檔 SHALL 含 speclink discuss set-cut 的指令範例。這段文字 SHALL NOT 依規格資料夾是否位於這個 checkout 分成兩種寫法。渲染產物內容由 speclink-core 的 render_golden 測試（cargo test）保護，golden 快照更新屬刻意變更。

#### Scenario: 技能檔規定名稱對照

- **WHEN** 檢視渲染產出的 speclink-propose 技能檔（claude 與 codex 兩工具）的 --from-discussion 建變更段落
- **THEN** 內容 SHALL 在最後一刀的判定之前規定比對變更名稱與各刀粗體內的名稱；SHALL 列出在粗體內、取代或拆開、不屬於任何一刀三種情況的做法；SHALL 含 speclink discuss set-cut 的指令範例；SHALL 規定不以重新下結論修正名稱；render golden SHALL 同步反映

##### Example: 四種情況的做法

| 結論的刀 | 本次要建立的變更 | 做法 |
| -------- | ---------------- | ---- |
| cut 3 粗體內為 name-a | name-a | 直接建立 |
| cut 3 粗體內為 name-a，是最後一刀 | b、c、d（拆開 cut 3） | 先執行 set-cut 把 cut 3 改成 b、c、d，再依序建立，只有 d 帶 --last |
| cut 1、cut 2 | fix-typo（不屬於任何一刀） | 直接建立，收尾摘要寫明這是結論以外的變更 |
| 沒有分刀 | 任何名稱 | 不比對 |

#### Scenario: 兩種渲染的文字相同

- **WHEN** 分別以「規格在這個 checkout」與「規格不在這個 checkout」兩種設定渲染 speclink-propose 技能檔
- **THEN** 名稱對照這一段的文字在兩種渲染裡相同，都指示執行 speclink discuss set-cut；都不含直接編輯討論記錄檔的指示
