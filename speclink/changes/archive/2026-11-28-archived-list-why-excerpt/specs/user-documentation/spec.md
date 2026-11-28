## ADDED Requirements

### Requirement: 動詞參考文件說明已封存清單的說明那一行

動詞參考文件（docs/verb-contract.md 與 docs/verb-contract.zh-TW.md，兩種語言內容一致）SHALL 在兩處說明 `whyExcerpt`：

- `speclink list --archived --json` 的欄位表 SHALL 多一列 `whyExcerpt`：出現的條件（提案的第一個 Why 段落有一行有內容）、內容（那一行的原文、不截斷），並寫明規則和 `speclink list --json --detail` 的同名鍵相同。同一節的輸出例子 SHALL 有一項帶 `whyExcerpt`。同一節 SHALL 寫明 metadata 解析不了的已封存變更照樣帶這個鍵，以及不送這個欄位的舊版 Server 時鍵不出現、指令不失敗。
- `GET /archived` 每一項的欄位說明 SHALL 把 `whyExcerpt` 列為選填欄位。

文件既有的「這份清單對儲存的成本是一次列出封存區加一次讀取」SHALL 保留。英文版 SHALL 遵守使用者文件既有的簡化技術英文寫作紀律。

#### Scenario: 兩種語言的文件都說明這個鍵

- **WHEN** 讀者在 docs/verb-contract.md 與 docs/verb-contract.zh-TW.md 找 `list --archived --json` 的欄位表
- **THEN** 兩份文件的表都有 `whyExcerpt` 這一列與它出現的條件，例子裡各有一項帶 `whyExcerpt`

#### Scenario: 回應欄位的說明列出這個鍵

- **WHEN** 讀者在兩份動詞參考文件找 `GET /archived` 每一項的欄位
- **THEN** 選填欄位的清單含 `whyExcerpt`

#### Scenario: 中英兩版對等

- **WHEN** 執行 `node --test scripts/*.test.mjs scripts/*/*.test.mjs`
- **THEN** 文件的中英對照、連結與詞彙檢查都通過

### Requirement: SDK 文件說明沒有識別的項目怎麼歸到人

Node SDK 文件（docs/sdk-node.md 與 docs/sdk-node.zh-TW.md，兩種語言內容一致）的「把引擎內嵌進你的後端」一節 SHALL 有一個小節，說明宿主怎麼把變更與討論歸到自己的使用者。小節 SHALL 寫明下列事實：

- `createdById` 只在建立變更或討論的那一次寫入，值是那次呼叫的身分的 `id`；引擎不回填，沒有任何動詞可以事後設定或修改它。
- 三種項目沒有 `createdById`：宿主開始傳入識別之前建立的、由本機 CLI 建立的、從 repo 匯入的（含匯入的已封存變更與已封存討論）。
- 歸人的順序：有 `createdById` 時用它；沒有時，`createdBy` 是「名字 <信箱>」的形式就取出信箱，和宿主自己的使用者名冊比對；只有名字時不比對名字（名字會重複，也會改），照原樣顯示名字。
- 比對在讀取時做，宿主 SHALL NOT 為此改寫文件；文件 SHALL 寫明理由：名冊會變，之後才有帳號的人也對得上，匯入的內容也維持和來源相同。
- 信箱來自文件的內容，寫得進文件的人就寫得了它，所以這個對應只用在顯示與篩選，SHALL NOT 當成權限判斷的依據。
- 要手動替一個只有名字的進行中項目指定使用者時，用不保留的自由欄位（`change field set` 與 `discuss field set`）；保留前綴的鍵在建立之後不能寫入，已封存的項目不能寫自由欄位。

小節 SHALL 附一段程式碼例子，示範用 `createdById`、再用信箱決定一個清單項屬於哪一個使用者。例子裡的名稱與信箱 SHALL 是虛構的（例如 `ann@example.com`）。英文版 SHALL 遵守使用者文件既有的簡化技術英文寫作紀律；中英兩版 SHALL 有相同的小節、相同的錨點與相同的事實。

#### Scenario: 整合者照文件把匯入的項目歸到人

- **WHEN** 整合者的「我建立的」篩選漏掉了匯入的已封存變更，讀任一語言的 Node SDK 文件
- **THEN** 文件寫明這些項目沒有 `createdById` 的原因與歸人的順序；整合者照例子取出 `createdBy` 的信箱比對自己的名冊，不需要改寫任何文件，也不會去找不存在的回填動詞

##### Example: 三種項目的歸屬

| 清單項 | 宿主的名冊 | 歸屬 |
| --- | --- | --- |
| `"createdById": "u_1"`、`"createdBy": "Ann"` | `u_1` 是 Ann | `u_1` |
| `"createdBy": "Ann <ann@example.com>"`，沒有 `createdById` | `ann@example.com` 是 `u_1` | `u_1` |
| `"createdBy": "Ann <ann@example.com>"`，沒有 `createdById` | 名冊沒有這個信箱 | 沒有對應的使用者，顯示 `Ann <ann@example.com>` |
| `"createdBy": "Ann"`，沒有 `createdById` | 有兩個使用者叫 Ann | 沒有對應的使用者，顯示 `Ann` |

#### Scenario: 文件寫明對應不能當成權限依據

- **WHEN** 整合者想用信箱的對應決定誰可以封存一個變更
- **THEN** 文件寫明信箱來自文件的內容、這個對應只用在顯示與篩選，權限要用呼叫當時的身分判斷

#### Scenario: 文件寫明自由欄位的限制

- **WHEN** 整合者想用保留前綴的自由欄位替舊項目記下建立者
- **THEN** 文件寫明保留前綴的鍵在建立之後不能寫入、已封存的項目不能寫自由欄位，並指出進行中的項目要用不保留的自由欄位

#### Scenario: 中英兩版對等

- **WHEN** 對照 docs/sdk-node.md 與 docs/sdk-node.zh-TW.md 的這個小節
- **THEN** 兩版有相同的錨點、相同的條列數與相同的事實；`node --test scripts/*.test.mjs scripts/*/*.test.mjs` 的文件對照測試通過
