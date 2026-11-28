## ADDED Requirements

### Requirement: 動詞參考文件說明正式規格清單的詳細輸出

動詞參考文件（docs/verb-contract.md 與 docs/verb-contract.zh-TW.md，兩種語言內容一致）SHALL 說明 `speclink list --specs --json --detail`：

- 列出 `specs` 每一項多出的四個鍵 `purposeExcerpt`、`requirementCount`、`lastChange`、`lastChangeDate`，各自的型別、來源與「沒有值就不出現」的條件；`requirementCount` 一定出現。
- 寫明 `lastChange` 與 `lastChangeDate` 取自規格內文的 `@trace`，不是儲存的修改時間，所以匯入、複製或 clone 之後不變；並寫明它的限制：只刪除需求的變更不留 `@trace`，不會成為 `lastChange`。
- 寫明 `purposeExcerpt` 是 Purpose 段第一個非空行、不截斷；封存流程留下的佔位文字會原樣出現。
- 寫明不帶 `--detail` 的輸出只有 `id` 與 `path`；連到舊版 Server 時四個鍵都不出現。
- 附一筆輸出的例子。

文件 SHALL NOT 再寫「`--detail` 不能和 `--specs` 一起用」；`--detail` 要和 `--json` 一起用、不能和 `--archived` 一起用的說明 SHALL 保留。英文版 SHALL 遵守使用者文件既有的簡化技術英文寫作紀律。

#### Scenario: 兩種語言的文件都說明四個鍵

- **WHEN** 讀者在 docs/verb-contract.md 與 docs/verb-contract.zh-TW.md 找 `list --specs --json --detail`
- **THEN** 兩份文件都列出 `purposeExcerpt`、`requirementCount`、`lastChange`、`lastChangeDate` 與各自不出現的條件，並各有一筆輸出的例子

#### Scenario: 文件不再說兩個旗標互斥

- **WHEN** 在兩份動詞參考文件裡找 `--detail` 的用法限制
- **THEN** 文件寫明 `--detail` 要和 `--json` 一起用、不能和 `--archived` 一起用，沒有「不能和 `--specs` 一起用」的句子

#### Scenario: 文件寫明最後變更的來源與限制

- **WHEN** 讀者想知道 `lastChangeDate` 為什麼和文件的修改時間不同
- **THEN** 文件寫明這兩個鍵取自規格內文的 `@trace`，並寫明只刪除需求的變更不會被算到
