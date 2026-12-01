## ADDED Requirements

### Requirement: 設計範本含 Open Questions 段落，提案與設計的說明寫明二級標題不翻譯

內建 schema `spec-driven` 與 `no-spec-change` 共用的設計範本 SHALL 以 `## Open Questions` 作為最後一個二級標題，排在 `## Risks / Trade-offs` 之後。這個標題底下 SHALL 只有一行 HTML 註解，內容為 `<!-- One "- " list item per question that is still open. When no question is open, write one sentence, not a list item. -->`。範本既有的五個二級標題（`## Context`、`## Goals / Non-Goals`、`## Decisions`、`## Implementation Contract`、`## Risks / Trade-offs`）與它們底下的內容 SHALL 不變。

兩個內建 schema 的 proposal instruction 與 design instruction SHALL 各含同一句指引：`Keep each "##" section heading in English, exactly as given: do not translate it. Write the content under the heading in the artifact language.`。這句指引 SHALL 是 instruction 的固定文字，SHALL NOT 隨 `locale`（`tw`、`ja`、`en` 或未設定）改變；instructions JSON 的 `locale` 欄位 SHALL 照舊回報這份文件的語言。specs instruction 與 tasks instruction SHALL NOT 含這句指引，兩者的 `instruction` 與 `template` SHALL 維持既有的位元級輸出。

這是刻意的輸出變更：變更前 `speclink instructions design` 的範本沒有 `## Open Questions`，proposal 與 design 的 instruction 沒有這句指引；變更後多出它們，其餘文字不變。人眼輸出（不帶 `--json`）SHALL 印出同一份範本與同一份 instruction；`--no-color` SHALL NOT 改變範本與 instruction 的文字。`speclink schema fork` 對兩個內建 schema 的輸出 SHALL 帶著新的範本與新的 instruction（與正典逐位元組相同的既有規則不變）。已經 fork 出去的自訂 schema SHALL NOT 被改寫。

這條需求是給寫文件的人與 agent 的指引，不是寫入時的檢查：`speclink new artifact design` 與 `speclink new artifact proposal` SHALL NOT 因為文件缺少 `## Open Questions`、或二級標題不是英文而拒絕寫入；`speclink validate` 與 `speclink analyze` SHALL NOT 為此回報任何訊息。既有的寫入檢查（設計文件要有 `## Context`，提案要有 `## Why`、`## Problem` 或 `## Summary`）SHALL 維持不變，這條需求 SHALL NOT 新增其他檢查。這條需求 SHALL NOT 新增子指令或旗標；`speclink instructions` 不讀 stdin，成功時 exit code 為 0、內容印到 stdout，失敗時（例如找不到變更）SHALL 維持既有的非 0 exit code 與 stderr 訊息。它只讀取，SHALL NOT 建立或修改任何檔案。

#### Scenario: spec-driven 的設計範本以 Open Questions 結尾

- **WHEN** 對 spec-driven 的變更 demo 執行 `speclink instructions design --change demo --json`
- **THEN** exit code 為 0；`template` 的二級標題依序是 `## Context`、`## Goals / Non-Goals`、`## Decisions`、`## Implementation Contract`、`## Risks / Trade-offs`、`## Open Questions`；`## Open Questions` 底下只有那一行 HTML 註解；`instruction` 含 `Keep each "##" section heading in English, exactly as given: do not translate it. Write the content under the heading in the artifact language.`

#### Scenario: no-spec-change 的設計範本與說明相同

- **WHEN** 對 no-spec-change 的變更 chore 執行 `speclink instructions design --change chore --json`
- **THEN** exit code 為 0；`template` 與 spec-driven 的設計範本逐字相同；`instruction` 含同一句指引

#### Scenario: 提案的說明含同一句指引，範本不變

- **WHEN** 分別對 spec-driven 的變更 demo 與 no-spec-change 的變更 chore 執行 `speclink instructions proposal --change <名稱> --json`
- **THEN** 兩者 exit code 為 0；兩者的 `instruction` 都含那一句指引；兩者的 `template` 與這條需求加入之前逐位元相同

#### Scenario: specs 與 tasks 的說明不變

- **WHEN** 對 spec-driven 的變更 demo 執行 `speclink instructions specs --change demo --json` 與 `speclink instructions tasks --change demo --json`
- **THEN** 兩者的 `instruction` 都不含那一句指引，`instruction` 與 `template` 和這條需求加入之前逐位元相同

#### Scenario: 指引不隨語言改變

- **WHEN** 專案的 `locale` 分別是 `tw`、`ja`、`en` 與未設定，各執行一次 `speclink instructions design --change demo --json`
- **THEN** 四次的 `template` 逐字相同，四次的 `instruction` 都含同一句英文指引；`locale` 欄位分別回報繁體中文、日文、英文與英文

#### Scenario: 人眼輸出帶同一份範本

- **WHEN** 執行 `speclink instructions design --change demo --no-color`
- **THEN** exit code 為 0；stdout 含 `## Open Questions` 與那一行 HTML 註解，也含那一句指引；輸出沒有 ANSI 控制碼

#### Scenario: fork 的輸出帶新的範本與說明

- **WHEN** 執行 `speclink schema fork spec-driven my-flow`
- **THEN** exit code 為 0；產出的設計範本含 `## Open Questions` 與那一行 HTML 註解；產出的 schema YAML 的 proposal 與 design 的 instruction 含那一句指引

#### Scenario: 寫入不檢查標題與段落

- **WHEN** 以 `speclink new artifact design --change demo --stdin` 寫入一份有 `## Context`、沒有 `## Open Questions`、而且把 `## Decisions` 寫成「## 決策」的設計文件，再執行 `speclink validate demo`
- **THEN** 寫入的 exit code 為 0；`validate` 的輸出沒有任何一條訊息提到 Open Questions 或標題的語言

#### Scenario: 找不到變更時照既有方式失敗

- **WHEN** 沒有名為 missing 的變更，執行 `speclink instructions design --change missing --json`
- **THEN** exit code 不是 0，錯誤訊息印到 stderr，與這條需求加入之前相同；stdout 沒有範本
