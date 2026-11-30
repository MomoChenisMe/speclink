## ADDED Requirements

### Requirement: SDK 文件說明掛鉤放行封存時回傳的欄位

Node SDK 文件（中英兩版）的掛鉤段落 SHALL 說明 beforeCommand 的放行回答接受選填的 `fields`，並 SHALL 寫明：它只在命令是 `archive` 時寫入，其他命令忽略；寫入和封存同一次提交，蓋過變更既有的同名鍵；保留前綴底下的鍵可以寫；欄位要符合自由欄位的規則，不符合時呼叫以 `internal` 結束、變更不封存；欄位合規則但變更容不下時（例如變更已經有 32 個鍵）呼叫以 `refused` 結束、變更不封存，訊息說明要修什麼；封存之後從已封存清單的 `fields` 讀回；不要放秘密，讀得到變更的人都讀得到。文件 SHALL 寫明它和 `dispatch`、`handleRequest` 的 `fields` 的差別：那兩個只在建立變更或討論時寫入，放行回答的 `fields` 只在封存時寫入。

文件的封存掛鉤範例 SHALL 示範在放行時記下通過的依據（例如指紋相符、commit 已在正式分支、或人寫的原因各回不同的值）。範例 SHALL 是可以單獨貼上的函式宣告。Node 套件的 README 列出掛鉤回答形狀的地方 SHALL 同步。中英兩版 SHALL 在結構與事實上對等。

#### Scenario: 整合者照文件記下封存的依據

- **WHEN** 整合者照 Node SDK 文件的封存範例寫 beforeCommand，在指紋相符時回 `{ allow: true, fields: { 'host.archive-basis': 'fingerprint' } }`
- **THEN** 封存之後已封存清單這一筆的 `fields` 有那個鍵；文件說明了讀回的方式，不需要翻正式規格

#### Scenario: 文件說明兩種 fields 的差別

- **WHEN** 整合者查閱文件，想知道為什麼 `dispatch` 的 `fields` 在封存時沒有寫入
- **THEN** 文件說明 `dispatch` 的 `fields` 只在建立時寫入，封存時要用放行回答的 `fields`

#### Scenario: 文件說明兩種失敗

- **WHEN** 整合者的使用者封存時得到 `refused`，訊息說變更的自由欄位太多，整合者查閱文件
- **THEN** 文件說明這是變更容不下掛鉤附上的欄位、不是掛鉤的程式有錯，以及使用者要怎麼修（移除用不到的鍵）；掛鉤給的欄位自己不合規則時才是 `internal`

#### Scenario: 中英兩版對等

- **WHEN** 執行文件的中英對照檢查（`node --test scripts/*.test.mjs scripts/*/*.test.mjs`）
- **THEN** 檢查通過
