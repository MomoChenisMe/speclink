## ADDED Requirements

### Requirement: 以 set-cut 動詞改寫結論一刀的變更名稱

speclink discuss set-cut SHALL 接受三組位置參數：討論 slug、刀編號 `<cut>`、一個以上的變更名稱 `<change>...`，把該討論結論裡指定那一刀粗體內的變更名稱換成給定的完整名單。動詞 SHALL NOT 讀取 stdin。刀的解析 SHALL 沿用 change-plan「plan 列出討論結論中尚未轉出的刀」的規則（Decision 欄位內行首為 `- ` 的頂層列點、粗體開頭的刀編號）。`<cut>` 與結論裡某一刀的編號在去掉全部空白、英文字母轉成小寫之後相同時，SHALL 視為指定那一刀（`"cut 3"`、`"Cut 3"` 與 `cut3` 指同一刀）。名單內重複的名稱 SHALL 只保留第一次出現的那一個。

改寫 SHALL 只動那一刀列點首行的粗體：粗體內每一個不含空白的反引號片段（該刀原有的變更名稱）SHALL 被移除；新名單 SHALL 依給定的順序，各以一對反引號包住、彼此以一個空白分隔，接在粗體內剩餘文字的尾端，與剩餘文字之間隔一個空白。粗體內其餘文字（刀編號、範圍句、含空白的反引號片段）的內容與順序 SHALL 不變，只有一個例外：兩個被移除的片段之間的文字不含任何文字或數字字元（只有標點、符號與空白，例如 `、`）時，這段文字 SHALL 一併移除；但移除它會讓該刀的 `cut`、`title` 或 `note` 與執行前不同時，這段文字 SHALL 保留。該行粗體之外的文字（列點記號、粗體之後的說明）SHALL 逐位元不變。名稱原本寫在粗體之後、粗體內沒有名稱的刀 SHALL 同樣適用：執行後名稱在粗體內。執行後，該刀在討論詳情回應的 `cut`、`title`、`note` SHALL 與執行前相同，`changes` SHALL 是新名單，`changesInBold` SHALL 為 true。

記錄的其餘部分 SHALL 逐位元不變：frontmatter（含 `status`、`hold`、`promoted_to`）、Context、Rounds，以及 Conclusion 內其他每一行。動詞 SHALL NOT 寫入任何變更的 metadata，SHALL NOT 把任何變更標記為待重新反映（`restale_from` 不變）。動詞 SHALL NOT 要求名單內的名稱已在 `promoted_to`：名單內不在 `promoted_to` 的名稱，之後 SHALL 依既有規則被 `speclink plan` 與討論詳情列為尚未轉出。名單與粗體內現有的變更名稱（含順序）完全相同時，動詞 SHALL NOT 寫入記錄、SHALL NOT 發布事件，exit code SHALL 為 0。有寫入時 SHALL 發布事件 `discussion-cut-set`，歸到該討論。

拒絕條件（全部零寫入，訊息走 stderr，exit code 非零）：沒有給任何 `<change>` 時 SHALL 是用法錯誤；slug 不是單一名稱、或任何一個 `<change>` 不通過 speclink new change 的名稱檢查（kebab-case）時 SHALL 在任何讀寫之前拒絕；討論不存在時 SHALL 以 not-found 拒絕；討論已封存時 SHALL 拒絕，訊息 SHALL 含 `speclink discuss restore <slug>`；結論不存在、結論裡沒有刀、或沒有編號相符的刀時 SHALL 以 not-found 拒絕，訊息 SHALL 列出該結論裡現有的刀編號（沒有刀時 SHALL 指出結論裡沒有刀）；有兩把以上的刀編號相符時 SHALL 拒絕，訊息 SHALL 指出編號重複；那一刀的列點在結論原文裡出現不只一次（例如同一行另抄在 HTML 註解或圍欄裡）、該列點不是原文裡行首為 `- ` 的一行、或改寫後再解析不回同一把刀時 SHALL 拒絕，訊息 SHALL 指出那一行無法原地改寫。

輸出：有寫入時 stdout SHALL 是兩行——`✓ Set <cut> of discussion <slug>: <名單>` 與 `  Was: <原本的名單>`；名單以 `, ` 相接；`<cut>` 是結論裡那一刀編號的原文；粗體內原本沒有變更名稱時第二行 SHALL 是 `  Was: (none)`。沒有寫入時 stdout SHALL 只有一行 `✓ <cut> of discussion <slug> already lists: <名單>`。`--no-color` 下文字相同、不含色碼。`--json` SHALL 輸出一個物件：`slug`（字串）、`cut`（字串，刀編號的原文）、`changes`（字串陣列，新名單）、`previousChanges`（字串陣列，執行前粗體內的變更名稱，沒有時為空陣列）、`unpromoted`（字串陣列，`changes` 之中不在 `promoted_to` 的名稱，依 `changes` 的順序）、`changed`（布林，是否寫入）。人眼輸出 SHALL 不隨 `locale`（`tw`、`ja`、`en` 或未設定）改變。

動詞 SHALL 於本機、remote 與宿主套件三種執行方式同語意，人眼輸出 SHALL 逐位元一致：本機專案改寫 speclink/discussions/<slug>.md；remote 模式經契約端點；宿主套件經引擎命令（穩定名稱 `discuss-set-cut`），執行前 SHALL 先問執行前掛鉤。remote 路徑撞上 revision 衝突、離線或認證失效時 SHALL 與其他討論寫入動詞相同地失敗；連到不支援這個動詞的舊版 Server 時 SHALL 以非零 exit code 結束，stderr SHALL 指出這台 Server 不支援這個動詞。

#### Scenario: 拆開的一刀改成實際的名稱

- **WHEN** 討論 talk-a 的結論 Decision 含 ``- **cut 3 `name-a`**: 第三刀``，promoted_to 為 b, c, d，執行 `speclink discuss set-cut talk-a "cut 3" b c d`
- **THEN** exit code 0，stdout 是 `✓ Set cut 3 of discussion talk-a: b, c, d` 與 `  Was: name-a` 兩行；記錄裡那一行變成 ``- **cut 3 `b` `c` `d`**: 第三刀``，其餘每一行逐位元不變；之後 `speclink plan --json` 的 unpromotedCuts 沒有 talk-a 的 cut 3

#### Scenario: 先宣告名單再逐一建立

- **WHEN** 上例的 promoted_to 只有 b，執行 `speclink discuss set-cut talk-a "cut 3" b c d --json`
- **THEN** stdout 的物件是 `{"slug":"talk-a","cut":"cut 3","changes":["b","c","d"],"previousChanges":["name-a"],"unpromoted":["c","d"],"changed":true}`（鍵的順序不拘）；之後 `speclink plan --json` 的 unpromotedCuts 含 talk-a 的 cut 3，其 changes 為 ["b","c","d"]、unpromoted 為 ["c","d"]

#### Scenario: 進行中的變更不被標成待重新反映

- **WHEN** 討論 talk-a 的 promoted_to 含兩個進行中的變更 b 與 c，執行 `speclink discuss set-cut talk-a "cut 3" b c`
- **THEN** b 與 c 的 metadata 逐位元不變；`speclink show b --json` 與 `speclink show c --json` 的 restaleFrom 都是空的；記錄 frontmatter 的 status、hold、promoted_to 三行逐位元不變

#### Scenario: 名單相同時不寫入

- **WHEN** 那一刀的粗體已經是 ``**cut 3 `b` `c` `d`**``，執行 `speclink discuss set-cut talk-a "cut 3" b c d`
- **THEN** exit code 0，stdout 只有一行 `✓ cut 3 of discussion talk-a already lists: b, c, d`；記錄逐位元不變；沒有 discussion-cut-set 事件；帶 `--json` 時物件的 changed 為 false

#### Scenario: 找不到那一刀

- **WHEN** 討論 talk-a 的結論只有 cut 1 與 cut 2，執行 `speclink discuss set-cut talk-a "cut 9" add-x`
- **THEN** 指令以非零 exit code 結束，stderr 指出 talk-a 的結論沒有 cut 9，並列出 cut 1 與 cut 2；記錄逐位元不變

#### Scenario: 已封存的討論與不合格的名稱

- **WHEN** 對已封存的討論 old-talk 執行 `speclink discuss set-cut old-talk "cut 1" add-x`，以及對進行中的討論 talk-a 執行 `speclink discuss set-cut talk-a "cut 1" "Add X"`
- **THEN** 兩者都以非零 exit code 結束且零寫入；前者的 stderr 含 `speclink discuss restore old-talk`；後者的 stderr 指出變更名稱不合格

#### Scenario: remote 模式與宿主套件同語意

- **WHEN** Server 上的討論 talk-a 的結論含 ``- **cut 3 `name-a`**: 第三刀``，分別以連到該 Server 的 CLI 執行 `speclink discuss set-cut talk-a "cut 3" b c d`，以及在另一個內容相同的範圍經宿主套件執行同一個動詞
- **THEN** 兩者的 stdout 逐位元相同；兩邊的記錄都只有那一行改變；各有一筆 discussion-cut-set 事件；宿主套件的執行前掛鉤收到命令名稱 discuss-set-cut

##### Example: 粗體的改寫

| 執行前的列點首行 | 名單 | 執行後的列點首行 |
| ---------------- | ---- | ---------------- |
| ``**cut 3 `name-a`**: 第三刀`` | b c d | ``**cut 3 `b` `c` `d`**: 第三刀`` |
| ``**刀二 收尾 `add-z`**`` | add-y | ``**刀二 收尾 `add-y`**`` |
| ``**cut 2 外殼**（拆兩個 change：`x` 外殼、`y` 選單）`` | x y | ``**cut 2 外殼 `x` `y`**（拆兩個 change：`x` 外殼、`y` 選單）`` |
| ``**cut 1 `speclink plan` `add-w`**: 說明`` | add-v | ``**cut 1 `speclink plan` `add-v`**: 說明`` |
| ``**第 2 刀 `add-y` `add-y2`**`` | add-y | ``**第 2 刀 `add-y`**`` |
| ``**cut 2 `a`、`b`**: 說明`` | x y | ``**cut 2 `x` `y`**: 說明`` |
| ``**cut 2 `a`, `b`**: 說明`` | x y | ``**cut 2 , `x` `y`**: 說明`` |
| ``**cut 2 `a` 與 `b`**`` | x y | ``**cut 2 與 `x` `y`**`` |
