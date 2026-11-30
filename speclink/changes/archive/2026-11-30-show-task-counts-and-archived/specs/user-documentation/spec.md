## ADDED Requirements

### Requirement: 文件說明 show 的任務數與已封存變更的讀取

動詞參考文件（中英兩版）的 `show` 一節 SHALL 寫明：`show <change> --json` 帶 `completedTasks` 與 `totalTasks`；`show` 找名稱的順序（進行中的變更、正式規格、已封存的變更）與已封存名稱的兩種給法；已封存變更的輸出多 `archivedAs`、`archivedAt`、`archivedBy`，沒有 `stage`；已封存變更的關卡 `state` 是 `stamped` 或 `notPassed`；名稱同時是正式規格時加 `--item-type change` 才讀到已封存的變更。HTTP 路由的列表 SHALL 列出 `GET /archived/{name}` 與它的回應欄位。

Node SDK 文件（中英兩版）說明執行前掛鉤的段落 SHALL 寫明：掛鉤的 `read(['show', <變更>, '--json', '--detail'])` 一次給齊任務數、兩個關卡的章與自由欄位，判斷封存不需要另外讀清單；封存之後以 `show <封存名稱> --json` 讀回已封存變更的自由欄位、章與落地記錄。中英兩版 SHALL 在結構與事實上對等。

#### Scenario: 整合者照文件在掛鉤裡讀任務數

- **WHEN** 整合者讀 Node SDK 文件的掛鉤段落，要判斷一個變更的任務是否全部完成
- **THEN** 文件說明從 `show --json` 的 `completedTasks` 與 `totalTasks` 判斷，並寫明不需要另外讀 `list --json --detail`

#### Scenario: 讀者照文件讀已封存的變更

- **WHEN** 讀者查動詞參考文件，要讀一個已封存變更的自由欄位
- **THEN** 文件說明以封存名稱或原本的名稱執行 `show --json`，並列出三個封存鍵與關卡的兩種 `state`

#### Scenario: 中英兩版對等

- **WHEN** 執行文件的中英對照檢查（`node --test scripts/*.test.mjs scripts/*/*.test.mjs`）
- **THEN** 檢查通過
