# user-documentation Specification

## Purpose

面向使用者的文件集：以漸進揭露編排、每份文件單一責任，涵蓋完整工作流指南、本地與 remote 兩條 Getting Started、產品狀態與目標架構的邊界，以及帳號、PAT 與 membership 的操作邊界。本 capability 保證文件只寫已驗證可走的入口、產品狀態依證據分成目前能力與規劃能力，中英兩語版本在結構與事實上對等，且準確性有一份可重複執行的查核清單。

## Requirements

### Requirement: 使用者文件採漸進揭露與單一責任

Speclink 使用者文件 SHALL 以 README、getting-started、workflow、product-status 與 roadmap 形成漸進揭露入口。README 第一個 H2 之前 SHALL 呈現品牌圖片、標語（繁中版「讓 AI 寫的每個變更，都對得上規格、查得到證據」，英文版「Every AI-built change, checked against its spec」）、徽章、語言切換、定位段、雙路徑段，以及一張 desktop 看板截圖。定位段 SHALL 說明 Speclink 是以 Rust 實作的 SDD 引擎，並以可驗收為主軸：每個變更先寫一小份規格、交給 AI agent 實作，封存前由審查與驗證兩道品質關卡檢查並留下證據，規格是 repo 裡的純文字；定位段 SHALL NOT 出現 PM 與 PO。雙路徑段 SHALL 說明本機專案與遠端專案兩條路徑（英文版 local project 與 remote project）：一個人用本機專案即足夠，團隊要共用規格時用遠端專案——規格由一台 Server 持有；PM／PO／RD／AI Agent 共用 change／artifact／task／verify／archive 語意，以及 PM、PO 在團隊這一層參與討論與提案的說明，SHALL 放在雙路徑段。README SHALL 以 H2 提供：為什麼用 Speclink、快速開始、畫面一覽、特色、最短流程心智模型（工作流程）、安裝、把 Speclink 內嵌進你的系統、試用官方 server、文件地圖、由 product-status 校正的目前狀態摘要、參與貢獻、致謝與授權；快速開始 SHALL 位於安裝之前，並以安裝 CLI、`speclink init` 與請 Agent 執行 propose 三步呈現本機專案的開始入口。「把 Speclink 內嵌進你的系統」SHALL 位於「試用官方 server」之前，SHALL 列出宿主要做的四件事——實作三個儲存函式並通過合格測試、掛一條路由把請求交給入口、驗不出身分時傳空值、要支援瀏覽器登入時讓自己的登入服務提供標準的說明文件並接受本機回呼——並 SHALL 內嵌整體形態的圖、連到 Node SDK 文件與儲存接口範例的文件。「試用官方 server」SHALL 以官方 server 的定位句開頭，並保留三種跑法。設計之初以 Spectra App 2.3.1 CLI 為行為參考的歷史起源 SHALL 寫在致謝段，同段 SHALL 致謝 OpenSpec 的目錄結構；該起源 SHALL NOT 寫在第一個 H2 之前。getting-started SHALL 只承載可直接完成的本機專案第一輪，workflow SHALL 作為完整使用流程正典，product-status SHALL 作為目前能力狀態正典，roadmap SHALL 作為尚未完成的方向的唯一落點。各文件 SHALL 以連結導向下一層細節，SHALL NOT 在 README 或 getting-started 複製完整架構與狀態矩陣。

#### Scenario: README 保留專案定位與起源

- **WHEN** 使用者開啟繁體中文或英文 README 判斷 Speclink 是什麼及為何存在
- **THEN** 第一個 H2 之前可見品牌圖片、可驗收標語、語言切換、以 Rust 實作的 SDD 引擎與可驗收定位、本機專案與遠端專案的說明（含 PM、PO 參與的團隊情境）及 desktop 看板截圖；致謝段可見 Spectra App 2.3.1 行為參考起源與 OpenSpec；目前狀態段清楚區分已可運作與規劃中內容，並連到專案路線圖
- **AND** 文件整理只校正過時事實、術語與連結，不得將第一個 H2 之前的內容改成僅含導覽連結的入口

#### Scenario: 定位段以可驗收開場、團隊角色放在雙路徑段

- **WHEN** 讀者只讀繁體中文或英文 README 的標語與第一段
- **THEN** 標語為「讓 AI 寫的每個變更，都對得上規格、查得到證據」（英文版「Every AI-built change, checked against its spec」），第一段依序可見「先寫一小份規格」「交給 AI agent 實作」「封存前由審查與驗證兩道品質關卡檢查並留下證據」
- **AND** 第一段不出現 PM 與 PO；PM、PO 與共用語意的說明出現在緊接其後的雙路徑段，且與遠端專案的團隊情境寫在一起

#### Scenario: 首次使用者由 README 到完成第一輪

- **WHEN** 首次使用者從繁體中文或英文 README 尋找安裝與本機專案的第一輪操作
- **THEN** README 的快速開始段以三步呈現安裝 CLI、`speclink init` 與請 Agent 執行 propose，並提供可見的 getting-started 入口；getting-started 以目前存在的 CLI／skill 完成 init、提案、實作檢查與封存，遇到選用分支時可連到 workflow

#### Scenario: 進階使用者查詢目前能力與目標

- **WHEN** 使用者要判斷遠端專案或 Server 某項能力目前是否可用及最終目標
- **THEN** README 導向 product-status 取得目前狀態、證據與限制，並由該列導向專案路線圖取得之後的方向，兩者 SHALL NOT 混成同一狀態描述

#### Scenario: 整合者從 README 找到內嵌的四件事

- **WHEN** 整合者在繁體中文或英文 README 尋找怎麼把 Speclink 接進自己的系統
- **THEN** 「把 Speclink 內嵌進你的系統」一節排在「試用官方 server」之前，可見宿主要做的四件事、整體形態的圖，以及通往 Node SDK 文件與儲存接口範例文件的連結

#### Scenario: 試用的讀者先看到定位

- **WHEN** 讀者開啟 README 的「試用官方 server」一節
- **THEN** 第一句是官方 server 的定位句，之後才是三種跑法


<!-- @trace
source: docs-embedded-host
updated: 2026-11-18T10:56:03+08:00
-->

---
### Requirement: 完整工作流指南說明用途與使用時機

中英文 workflow SHALL 涵蓋 baseline、discuss、propose、apply、ingest、drift、analyze、validate、audit、commit、archive，以及目前可觀察的 verify／evidence 能力；每個階段 SHALL 說明目的、使用與跳過時機、輸入、產物、Agent skill 與底層 CLI／Host 的呼叫層級、完成判準、下一步與常見恢復方式。workflow SHALL 明確區分必經生命週期階段、條件式階段與 utility skill，並 SHALL 說明 skill 是工作流知識、CLI／Host 是執行引擎。

#### Scenario: 需求明確與需求模糊採不同入口

- **WHEN** 使用者比較一項已明確需求與一項仍需取捨的需求
- **THEN** workflow 指示前者直接 propose，後者先 discuss；若只是理解問題且沒有待決事項，SHALL 指示直接問答且不建立 discussion 記錄

#### Scenario: 續作與需求改變採不同入口

- **WHEN** 使用者要恢復一個閒置 change，或實作途中收到會改變 artifacts 的新需求
- **THEN** workflow 分別指示閒置 change 先 drift、需求改變走 ingest，且列出檢查結果如何回到 apply 或再次 ingest

#### Scenario: utility skill 不被誤列為生命週期必經步驟

- **WHEN** 使用者查詢 audit 或 commit 在流程中的位置
- **THEN** workflow 將 audit 說明為安全檢查、commit 說明為限定特定 change 檔案的 Git 工具，且 SHALL NOT 把兩者畫成每個 change 必經的狀態轉移


<!-- @trace
source: rename-onboard-to-baseline
updated: 2026-09-01
-->

---
### Requirement: 討論結論後的轉出與併入分流完整

workflow SHALL 以決策表說明 discussion 結論後至少四條路徑：以 `$speclink-propose --from-discussion <slug>` 直接建立完整新 change、以 `speclink discuss promote <slug>` 快速轉為變更後再由 propose 補齊必要 artifacts、以 `speclink discuss link <slug> <change>` 連結既有 change 後由 ingest 反映內容並以 seal 標記已轉出，以及決定不做時直接封存 discussion。文件 SHALL 說明 promote 只建立 change 骨架並預填 proposal 的 Why，SHALL NOT 宣稱其結果已可直接 apply；一份 discussion 可轉出多個 change，其最後一個存活 change 封存時 discussion 依現行生命週期共行封存。

#### Scenario: 快速轉為變更不被誤認為完整提案

- **WHEN** 使用者比較 `discuss promote` 與 `$speclink-propose --from-discussion`
- **THEN** workflow 顯示前者只建立連結與 proposal 骨架、仍須 propose 補齊必要 artifacts，後者直接執行完整 artifact workflow 並在完成後可交給 apply

#### Scenario: 結論併入既有 change

- **WHEN** discussion 的結論要修正或補充一個已存在 change，而非建立新 change
- **THEN** workflow 指示依序執行 link、ingest、seal，並說明 link 只建立 change 側來源鏈、seal 只在內容已反映後標記 discussion 已轉出

#### Scenario: 決定不實作

- **WHEN** discussion 結論是明確不進行任何 change
- **THEN** workflow 指示封存 discussion 並保留推理記錄，SHALL NOT 建立空 change 或留下 concluded discussion 無限期停在待收尾狀態


<!-- @trace
source: unify-user-documentation
updated: 2026-07-17
code:
  - README.en.md
  - README.md
  - docs/getting-started.md
  - docs/getting-started.zh-TW.md
  - docs/implementation-refactor-roadmap.zh-TW.md
  - docs/platform-architecture.zh-TW.md
  - docs/product-status.md
  - docs/product-status.zh-TW.md
  - docs/workflow.md
  - docs/workflow.zh-TW.md
  - packages/ui/src/__tests__/sonner.test.tsx
-->

---
### Requirement: Getting Started 僅使用已驗證入口

中英文 getting-started SHALL 提供一條可複製的 Local Repo 最短成功路徑；文件中的 CLI 子指令與旗標 SHALL 可由目前 `speclink --help` 或對應子指令 help 觀察，Agent skill 名 SHALL 存在於相應生成 surface。文件 SHALL 分別說明 Claude slash command、Codex `$skill`、Copilot slash command、pi `/skill:` 指令、Cursor slash command 與直接 CLI 的差異，並 SHALL 載明五個工具各自的技能目錄（`.claude/skills/`、`.agents/skills/`、`.github/skills/`、`.pi/skills/`、`.cursor/skills/`）；pi 的說明 SHALL 寫明 pi 要先信任專案才讀專案技能，以及同時選 codex 時 pi 會對同名技能顯示警告、使用的仍是 pi 版；SHALL NOT 將 optional artifact 寫成固定必產，SHALL NOT 將不存在的 skill 寫成可呼叫入口。結構檢查 SHALL 使用目前存在的 validate／analyze，實作驗證或 evidence 若無公開 skill 入口 SHALL 以目前限制標示並導向 product-status。

#### Scenario: Codex 使用者照入門文件操作

- **WHEN** Codex 使用者依 getting-started 建立並完成範例 change
- **THEN** 文件使用 `$speclink-*` skill 語法，底層 CLI 命令與旗標皆存在，且不要求呼叫未安裝的 `$speclink-verify`

#### Scenario: Claude 使用者照入門文件操作

- **WHEN** Claude 使用者依 getting-started 執行相同流程
- **THEN** 文件使用該 Host 生成的 slash command 語法，並與 Codex 版本產生相同 Speclink artifacts 與生命週期結果

#### Scenario: optional design 被正確說明

- **WHEN** 範例 change 不符合 design artifact 的建立條件
- **THEN** getting-started 說明 propose 只需完成 applyRequires 鏈上的必要 artifacts，design 可依指令條件跳過，SHALL NOT 宣稱每個 change 固定產出四份 artifact

#### Scenario: Copilot 使用者照入門文件操作

- **WHEN** GitHub Copilot 使用者依 getting-started 以 `speclink init --tools copilot` 初始化並完成範例 change
- **THEN** 文件使用 `/speclink-*` skill 語法並說明技能位於 `.github/skills/`，底層 CLI 命令與旗標皆存在，不要求呼叫 Copilot 未生成的 `/speclink-analyze`，且與 Claude、Codex 版本產生相同 Speclink artifacts 與生命週期結果

#### Scenario: pi 使用者照入門文件操作

- **WHEN** pi 使用者依 getting-started 以 `speclink init --tools pi` 初始化並完成範例 change
- **THEN** 文件使用 `/skill:speclink-*` 語法並說明技能位於 `.pi/skills/`、要先信任專案，底層 CLI 命令與旗標皆存在，不要求呼叫 pi 未生成的 `/skill:speclink-analyze`，且與 Claude、Codex 版本產生相同 Speclink artifacts 與生命週期結果

#### Scenario: Cursor 使用者照入門文件操作

- **WHEN** Cursor 使用者依 getting-started 以 `speclink init --tools cursor` 初始化並完成範例 change
- **THEN** 文件使用 `/speclink-*` skill 語法並說明技能位於 `.cursor/skills/`，底層 CLI 命令與旗標皆存在，不要求呼叫 Cursor 未生成的 `/speclink-analyze`，且與 Claude、Codex 版本產生相同 Speclink artifacts 與生命週期結果


<!-- @trace
source: add-pi-cursor-tools
updated: 2026-11-10T21:23:31+08:00
-->

---
### Requirement: 產品狀態以證據分類目前與規劃能力

中英文 product-status SHALL 對 Local CLI／skills、Local Desktop、Node SDK 與宿主套件、儲存接口的範例、示範用 server、Speclink Desktop 的遠端專案、Agent／Protocol 整合與營運能力逐列標記 Available、Partial、Planned 或 Deprecated；繁體中文對應為可用、部分可用、規劃中、已棄用。每列 SHALL 包含使用者入口、至少兩項互相獨立的現行證據或一項可執行端到端證據、目前限制／下一步，以及最後查核日期。crate、canonical spec、已封存 change 或目標架構文字單獨存在 SHALL NOT 足以標記 Available。

#### Scenario: 已有底層實作但產品路徑未閉合

- **WHEN** 某能力已有 crate 與 canonical spec，但缺少完整使用者入口或端到端流程
- **THEN** product-status 將其標為 Partial 或 Planned，列出可用子集與缺少入口，SHALL NOT 僅因程式目錄存在寫成已完整交付

#### Scenario: 已棄用路徑仍存在

- **WHEN** legacy remote REST 路徑仍可在程式或歷史文件找到但已明確不是目標架構
- **THEN** product-status 將其標為 Deprecated，說明替代方向並連到目前目標架構，SHALL NOT 與新的 Remote Platform 混寫為同一可用能力

#### Scenario: 狀態查核可重做

- **WHEN** 維護者在之後的 checkout 重新更新 product-status
- **THEN** 文件提供查核日期與證據位置，使維護者可用當下 CLI help、skills、workspace members、tests／操作文件與正式規格重做判斷，而非沿用舊日期結論


<!-- @trace
source: docs-embedded-host
updated: 2026-11-18T10:56:03+08:00
-->

---
### Requirement: 中英文文件保持結構與事實對等

`README.zh-TW.md`／`README.md`（繁中／英文），以及 `docs/` 下每一組 `<名稱>.zh-TW.md`／`<名稱>.md`（getting-started、workflow、product-status、roadmap、remote-getting-started、development、configuration、verb-contract、sdk-node、server-deployment、server-store-drivers、server-backup）SHALL 分別保持相同的 H2 章節集合與順序、狀態矩陣列集合、命令語意、截圖檔名序列、圖解檔名序列及交叉連結。英文版 SHALL 為無語言後綴的檔名，繁中版 SHALL 帶 `.zh-TW` 後綴。每個 H2 SHALL 寫成 `## <a id="<錨點>"></a><標題>`，兩版的錨點序列 SHALL 逐項相同；標題文字 SHALL 各用該版的語言，SHALL NOT 在單一語言版本使用雙語標題。兩版 README SHALL 共用品牌圖片；截圖 SHALL 以相同檔名、各自引用該語言介面的那一組；圖解 SHALL 以相同檔名、各自引用該語言的那一組。兩版 README SHALL 保持標語、產品定位、共同流程語意、本機專案與遠端專案、Spectra App 2.3.1 行為參考起源及目前狀態摘要的概念對等。繁體中文散文 SHALL 使用 `speclink/LANGUAGE.md` 的正典詞彙；引擎動詞、CLI 命令、欄位名與程式識別符 SHALL 保留於 code span，不以避免詞取代使用者文案。

#### Scenario: 語言切換不遺失流程資訊

- **WHEN** 使用者在任一成對文件切換繁體中文與英文版本
- **THEN** 兩版呈現相同流程階段、決策分支、能力列與限制，只改變自然語言，不新增或遺漏事實

#### Scenario: 繁體中文採正典詞彙

- **WHEN** 繁體中文文件描述 discuss promote、promoted discussion 與 archive
- **THEN** 散文分別使用「轉為變更」「已轉出變更」「封存」，`promote`、`promoted`、`archive` 只在 CLI／欄位／code span 或必要的引擎動詞對照中出現

#### Scenario: 截圖引用兩版一致

- **WHEN** 並列比對任一組中英成對文件的截圖引用
- **THEN** 兩版引用相同的檔名序列與相同的引用數量，繁中版的每個引用都在 `docs/assets/screenshots/zh-TW/`、英文版的每個引用都在 `docs/assets/screenshots/en/`

#### Scenario: README 語言切換互指

- **WHEN** 使用者在 GitHub 開啟版本庫首頁
- **THEN** 顯示的 `README.md` 為英文版，頂部語言切換連到 `README.zh-TW.md`；`README.zh-TW.md` 的語言切換連回 `README.md`；README 與 docs 沒有任何連結指向根目錄的 `README.en.md`（品牌資產與外掛目錄各自的 `README.en.md` 不在此限）

#### Scenario: 圖解引用兩版一致

- **WHEN** 並列比對任一組中英成對文件的圖解引用
- **THEN** 兩版引用相同的檔名序列與相同的引用數量，繁中版的每個引用都在 `docs/assets/figures/zh-TW/`、英文版的每個引用都在 `docs/assets/figures/en/`


<!-- @trace
source: docs-embedded-host
updated: 2026-11-18T10:56:03+08:00
-->

---
### Requirement: 文件準確性具可重複驗證清單

版本庫 SHALL 提供可重複執行的文件查核（`node --test scripts/*.test.mjs scripts/*/*.test.mjs` 涵蓋的文件守門測試），改動使用者文件的變更 SHALL 在 tasks 中執行它：所有相對 Markdown 連結目標存在；中英文成對文件的 H2 錨點序列一致；product-status 成對矩陣列一致且每列有證據、限制／下一步與查核日期；getting-started／workflow 的 CLI 命令與旗標可由目前 help 觀察；skill 名存在於相應生成 surface；繁體中文散文遵循正典詞彙。已確認缺失且刻意延後的文件 SHALL 以純文字缺口呈現，SHALL NOT 建立失效連結或空白 placeholder。

#### Scenario: 文件連結與語言對等查核通過

- **WHEN** 維護者執行文件守門測試的相對連結與中英文 H2 錨點／矩陣結構查核
- **THEN** 所有實際連結目標存在、成對文件結構與狀態列一致，且查核以 exit code 0 完成

#### Scenario: 不存在的 skill 或旗標使查核失敗

- **WHEN** getting-started 或 workflow 把目前 help／生成 surface 不存在的 skill、CLI 子指令或旗標寫成可直接使用
- **THEN** 文件查核以非零結果指出該名稱，該文件 SHALL 在交付前修正為現行入口或明確的 Partial／Planned 限制

#### Scenario: 已知文件缺口不偽裝成完成

- **WHEN** 稽核發現一份已被引用但尚未撰寫的進階文件（例如「從零做一個客戶端」），且當下的變更明確不補其內容
- **THEN** 文件地圖或 product-status 以無超連結的缺口項目記錄並導向後續 change，SHALL NOT 產生空檔、失效連結或宣稱其已交付


<!-- @trace
source: sync-specs-after-docs-cleanup
updated: 2026-10-08T10:00:10+08:00
-->

---
### Requirement: Remote Getting Started 提供可重複的完整操作路徑

中英文 Remote Getting Started SHALL 以目前已交付的入口，提供從零到可操作 Remote Desktop 與 Remote CLI 的端到端流程，並以 npx 為最短路徑首選：文件 SHALL 依序涵蓋 `npx @speclink/server` 一行啟動與其資料目錄、stdout 的 `/setup?token=...`、healthz 確認、建立第一位 Admin 與第一組 Project／Repo、在 `/admin/users` 授予實際登入帳號 Project membership、以 `/account` 建立 PAT、Desktop device login 與 PAT fallback、Project／Repo scope 選擇、spec-only 與 checkout 分流、CLI `link`／`auth login`／讀寫 smoke test、一般重啟持久化、離線唯讀與恢復、完全重置。第一位 Admin 為自己授予所建 Project 的 membership SHALL 明示為必經步驟，不得僅以邀請他人的情境帶過。checkout 內開發的 `npm run dev:reset`／`npm run dev` 路徑 SHALL 保留為開發者路徑並連往開發環境文件。文件 SHALL 明確區分 Server base URL、瀏覽器帳號／管理頁 URL 與 project-scoped API URL，且 SHALL NOT 把架構目標或規劃中能力寫成現行操作。

#### Scenario: 第一位 Admin 完成 Desktop Remote Workspace

- **WHEN** 使用者在無任何既有資料的環境依繁體中文或英文教學以 npx 啟動 Server、完成 setup，並使用 setup 建立的 Admin 登入 Desktop
- **THEN** 教學指示使用者先在 `/admin/users` 為該 Admin 授予所建 Project 的 `editor` membership（明示為必經步驟），再重新載入 Desktop scope 清單，選到所建 Project／Repo 並開啟 spec-only 或 checkout workspace

#### Scenario: Remote CLI 使用 project-scoped URL

- **WHEN** 使用者依教學在獨立測試資料夾連接 setup 顯示的 Project 與 Repo
- **THEN** 教學使用 `speclink link http://localhost:8080/api/speclink/v1/projects/demo --repo backend`、`speclink auth login` 與目前存在的讀寫動詞完成 smoke test，並警告不得在產品 repo 根目錄誤寫測試 binding

#### Scenario: 持久化、失聯與重置行為可觀察

- **WHEN** 使用者依教學停止並重啟 server，再執行完全重置
- **THEN** 教學分別要求觀察一般重啟不重印 setup token且資料與 remote tab 保留、失聯期間 snapshot 僅可讀且寫入被拒、恢復後以 Query／ETag 收斂，以及 npx 路徑刪除資料目錄（或 checkout 路徑 `npm run dev:reset`）後重新出現全新 setup token


<!-- @trace
source: remote-docs-refresh
updated: 2026-08-27
-->

---
### Requirement: 帳號、PAT 與 membership 的操作邊界明確

Remote Getting Started SHALL 指示瀏覽器開啟 `/account` 管理自身 PAT，由該頁送出 POST `/api/speclink/v1/web/account/tokens`；文件 SHALL 明說以瀏覽器 GET 開啟 `/api/speclink/v1/web/account/tokens` 會得到 HTTP 405 Method Not Allowed。PAT 沒有專案範圍，權限等於帳號在各專案的 membership。文件 SHALL 說明建立 Project／Repo registry 不會授予 membership，Server Admin 身分不會繞過 Project membership；管理員 SHALL 由 `/admin/users` 對帳號授予或更新 `reader`／`editor`，Desktop scope 清單才顯示該 Project 及其 Repos。PAT 明文只顯示一次，文件 SHALL NOT 以 URL、repo 設定或帶值的 shell argument 示範保存 PAT。

#### Scenario: 使用者直接開啟 PAT action URL

- **WHEN** 使用者在瀏覽器網址列開啟 `http://localhost:8080/api/speclink/v1/web/account/tokens`
- **THEN** 故障排除指出 405 代表該網址只接受 POST，並導向 `http://localhost:8080/account` 登入後由存取金鑰表單建立 PAT

#### Scenario: Desktop scopes 回傳空清單

- **WHEN** Desktop 顯示「此帳號目前沒有任何 Project／Repo membership」但 registry 已有 Project 與 Repo
- **THEN** 故障排除指示管理員到 `/admin/users` 對 Desktop 實際登入帳號授予該 Project 的 `reader` 或 `editor`，說明 Admin flag 不是 scope bypass，並要求回到 Desktop 重新載入 chooser

#### Scenario: PAT 不進入不安全載體

- **WHEN** 使用者選擇 Desktop PAT fallback 或 CLI `auth login`
- **THEN** 教學要求從 `/account` 複製只顯示一次的 PAT並貼入應用或 stdin，不把真實 PAT 放進 URL、`.speclink.yaml`、repo、文件範例或 shell history


<!-- @trace
source: sync-specs-after-docs-cleanup
updated: 2026-10-08T10:00:10+08:00
-->

---
### Requirement: Remote 教學具雙語導流與可重複查核

README 與產品能力狀態的中英文版本 SHALL 連到對應語言的 Remote Getting Started，既有繁中 Server 部署指南 SHALL 連到繁中 Remote Getting Started；兩份新教學 SHALL 維持相同 H2 集合與順序、命令語意、網址角色、membership 規則、故障排除症狀集合及目前能力邊界。文件查核 SHALL 驗證所有相對 Markdown 連結目標存在、現行 Server 路由與 CLI 指令可由 source／help 觀察、繁中與英文 H2 對等，並 SHALL 驗證關鍵字串涵蓋 `/account`、POST `/api/speclink/v1/web/account/tokens`、`/admin/users`、403、`permission_denied`、membership、project-scoped URL、spec-only、checkout、offline 與 `npm run dev:reset`。

#### Scenario: 使用者從既有文件找到 Remote 教學

- **WHEN** 使用者從任一語言 README、任一語言產品能力狀態或繁中 Server 部署指南尋找 Remote Server／Desktop／CLI 的首次操作方式
- **THEN** 文件提供有效連結到同語言 Remote Getting Started

#### Scenario: 雙語與入口查核阻止文件漂移

- **WHEN** 維護者執行 tasks 指定的雙語 H2、相對連結、路由、CLI surface 與關鍵流程檢查
- **THEN** 全部檢查以 exit code 0 完成；任一語言缺少步驟、連到不存在檔案、把 `/api/speclink/v1/web/account/tokens` 寫成可直接開啟的頁面或引用不存在指令時以非零結果指出缺口


<!-- @trace
source: sync-specs-after-docs-cleanup
updated: 2026-10-08T10:00:10+08:00
-->

---
### Requirement: 開發者入口文件雙語對

docs/development.md（英文）與 docs/development.zh-TW.md（繁體中文）SHALL 存在且章節結構與事實內容對等（僅語言不同），並受既有「中英文文件保持結構與事實對等」與「文件準確性具可重複驗證清單」需求約束。內容 SHALL 涵蓋：npm run dev、npm run dev:server、npm run dev:desktop、npm run dev:reset、npm run cli 五個入口各自的用途、前置條件與預期可觀察結果；下載安裝檔的未簽章放行步驟（macOS 系統設定放行、Windows SmartScreen 仍要執行），放行一節的產物名稱 SHALL 與 desktop-release 規格一致。文件中出現的指令 SHALL 全部為已驗證可執行的入口。README.md 與 README.zh-TW.md SHALL 各含一處指向對應語言 development 文件的連結。

#### Scenario: 一鍵入口涵蓋完整

- **WHEN** 檢視 development 文件任一語言版
- **THEN** 五個 npm 入口各有一節，敘明用途、前置條件與預期可觀察結果（如 dev:server 會印出 /setup 連結、dev:desktop 會開啟本地模式視窗）

#### Scenario: 雙語結構對等

- **WHEN** 對照 docs/development.md 與 docs/development.zh-TW.md 的章節骨架
- **THEN** 兩檔章節一一對應、事實一致，僅語言不同

#### Scenario: README 導流

- **WHEN** 檢視 README.md 與 README.zh-TW.md
- **THEN** README.md 含指向 docs/development.md 的連結、README.zh-TW.md 含指向 docs/development.zh-TW.md 的連結

#### Scenario: 未簽章放行教學可依循

- **WHEN** 使用者依放行一節在 macOS 開啟未簽章 dmg 安裝的 app、或在 Windows 執行未簽章安裝器
- **THEN** 文件步驟足以完成放行（macOS：系統設定 > 隱私權與安全性的強制打開；Windows：SmartScreen 其他資訊 > 仍要執行），且步驟中的產物名稱與實際 Release assets 相符


<!-- @trace
source: readme-open-source-refresh
updated: 2026-10-15T14:00:05+08:00
-->

---
### Requirement: 安裝通路文件與發布狀態誠實化

README（中英）SHALL 提供安裝區塊：桌面三平台安裝檔的下載入口（macOS 單一 universal dmg 並註明兩種晶片同一檔、Windows 安裝器、Linux AppImage 依架構各一）、CLI 的三條一行安裝指令（npm 全域安裝、安裝腳本 curl 一行、Homebrew tap），並 SHALL 註明 Windows 沒有安裝腳本（走 npm 或桌面安裝器）、無圖形介面的 Linux 走 CLI 一行安裝，將從原始碼建置的安裝方式降為開發者導向段落；getting-started（中英）的安裝節 SHALL 與 README 呈現的通路一致。文件 SHALL NOT 指示尚不存在的安裝入口；發布管線已接、只待首個 release 才上架的通路 SHALL 以「管線已接＋生效時點」表述，SHALL NOT 讓讀者誤以為現在就裝得到：@speclink/engine 的 sdk-node 文件（中英）SHALL 以 `npm install @speclink/engine` 為主路徑，同段 SHALL 寫明可從 npm 安裝的起始版本（0.2.0），並 SHALL 保留自 repo 建置作為替代路徑。中英兩語版本 SHALL 維持結構與事實對等。

#### Scenario: README 安裝區塊涵蓋桌面與 CLI 通路

- **WHEN** 使用者開啟任一語言的 README 尋找安裝方式
- **THEN** 安裝區塊列出桌面三平台的下載入口（macOS 單一 universal dmg、Windows 安裝器、Linux AppImage）與 CLI 的三條一行安裝指令（npm、安裝腳本、Homebrew tap），不出現 deb 與 PowerShell 安裝腳本，從原始碼建置位於開發者導向段落而非首選位置

#### Scenario: sdk-node 以 npm install 為主路徑並標注生效時點

- **WHEN** 讀者依任一語言的 sdk-node 文件嘗試取得 @speclink/engine
- **THEN** 文件以 `npm install @speclink/engine` 為主路徑，同段寫明自 0.2.0 起可從 npm 安裝，且自 repo 建置仍以替代路徑呈現


<!-- @trace
source: sync-specs-after-docs-cleanup
updated: 2026-10-08T10:00:10+08:00
-->

---
### Requirement: 使用者文件以截圖呈現實際介面

面向使用者的文件 SHALL 內嵌 desktop（含 macOS 系統匣面板）、server 後台與 Claude Code 外掛 speclink-skills 的截圖，使讀者在安裝前即可判斷產品樣貌。截圖 SHALL 分兩組存放於 `docs/assets/screenshots/en/`（英文介面）與 `docs/assets/screenshots/zh-TW/`（繁中介面），兩組檔名 SHALL 逐一相同；英文文件 SHALL 只引用英文介面的截圖，繁中文件 SHALL 只引用繁中介面的截圖。`README.md` 與 `README.zh-TW.md` SHALL 於第一個 H2 之前內嵌一張 desktop 看板截圖，並 SHALL 於畫面一覽段內嵌至少三張截圖，其中 SHALL 含 server 後台、系統匣面板與 Claude Code 外掛各至少一張。截圖 SHALL 以相對路徑內嵌於版本庫，SHALL NOT 依賴外部圖床。

截圖場景 SHALL 由版本庫內的腳本佈置為不含任何使用者真實資料的示範 workspace；該腳本 SHALL 在佈置前備份 desktop 的使用者狀態目錄，並在收尾或中斷時還原，SHALL 於 app 執行中時拒絕開始而不代為結束 app。示範 workspace 的 git 身分 SHALL 為腳本內建的示範身分，SHALL NOT 沿用使用者的全域 git 設定。截圖腳本 SHALL 列出每一個截圖檔名與兩個語言目錄；每個檔名在每個語言目錄的截圖 SHALL 至少被一份同語言的使用者文件引用，SHALL NOT 留下沒有文件使用的截圖。

截圖 SHALL 只含 app 視窗或瀏覽器頁面本身，SHALL NOT 含作業系統選單列、Dock、桌布、通知或其他 app。截圖畫面 SHALL NOT 出現使用者帳號名稱、含家目錄或系統暫存目錄的路徑、`example.com` 與 `speclink.invalid` 以外的信箱、主機名稱、使用者真實的專案或連線名稱、存取金鑰明文或前綴、setup token 與 server 資料目錄路徑。Claude Code 外掛的截圖 SHALL 只呈現 Claude Code 本身與 speclink-skills 的介面，SHALL NOT 出現使用者自行安裝的其他外掛或狀態列輸出（例如用量百分比），且拍攝過程 SHALL NOT 送出任何提示給模型。系統匣面板的截圖 SHALL 只含面板視窗。截圖檔 SHALL NOT 帶 PNG 文字中繼資料區塊（`tEXt`、`iTXt`、`zTXt`、`eXIf`）。

#### Scenario: README 可見產品畫面

- **WHEN** 讀者在 GitHub 上開啟任一語言的 README
- **THEN** 第一個 H2 之前可見一張該語言介面的 desktop 看板截圖，畫面一覽段可見至少三張該語言介面的截圖，其中含 server 後台、系統匣面板與 Claude Code 外掛各一張，圖片皆以版本庫內的相對路徑載入

#### Scenario: 英文文件顯示英文介面

- **WHEN** 讀者開啟任一英文文件中的截圖
- **THEN** 圖片路徑位於 `docs/assets/screenshots/en/`，畫面中的介面文字為英文；同一位置在繁中文件引用 `docs/assets/screenshots/zh-TW/` 的同名截圖，介面文字為繁體中文

#### Scenario: 沒有孤兒截圖

- **WHEN** 執行文件守門測試
- **THEN** 截圖腳本列出的每一個檔名，在兩個語言目錄的截圖都至少出現在一份同語言的 README 或 docs/ 文件中；任一張沒有被引用時測試以非零結果點名該檔

#### Scenario: 拍攝不損毀使用者既有狀態

- **WHEN** 執行截圖場景腳本並在拍攝中途以中斷訊號結束
- **THEN** 腳本仍還原使用者原本的 desktop 狀態目錄，使用者的 workspace 分頁與 Server 連線設定與執行前一致

#### Scenario: app 執行中拒絕開始

- **WHEN** desktop app 正在執行時啟動截圖場景腳本
- **THEN** 腳本以非零結束並說明須先關閉 app，不搬移任何目錄、不代為結束 app

#### Scenario: 截圖不含個人或機敏資訊

- **WHEN** 逐張檢視 `docs/assets/screenshots/en/` 與 `docs/assets/screenshots/zh-TW/` 的截圖並列出每個 PNG 的區塊清單
- **THEN** 畫面只有 app 視窗或瀏覽器頁面，不見使用者帳號名稱、家目錄或暫存目錄路徑、非示範信箱、主機名稱、真實專案名稱、存取金鑰、setup token 與資料目錄路徑；區塊清單不含 `tEXt`、`iTXt`、`zTXt`、`eXIf`

#### Scenario: Claude Code 外掛截圖只呈現 speclink-skills

- **WHEN** 檢視 `claude-code-panel.png`、`claude-code-quality.png` 與 `claude-code-hash-menu.png` 的中英兩組截圖
- **THEN** 畫面只有一個終端機視窗，內容是 Claude Code 與 speclink-skills 的技能列、側邊面板或 `#` 選單；不見使用者其他外掛的輸出、用量百分比、帳號名稱、信箱與家目錄路徑


<!-- @trace
source: docs-tray-and-mod-screenshots
updated: 2026-10-15T17:06:52+08:00
-->

---
### Requirement: 工作流正典逐站列出技能與完成判準

`docs/workflow.zh-TW.md` 與 `docs/workflow.md` SHALL 以單一結構列出 SDD 全部站別——baseline、discuss、improve、propose、apply、ingest、quality、review、verify、archive 與 worktree 流程——每站 SHALL 載明用途、對應的 `/speclink-*` 技能名稱、完成判準與下一站。讀者 SHALL NOT 需要跨文件拼湊任一站的上述四項資訊。baseline 站 SHALL 於兩語言載明舊稱 onboard，使循舊名而來的讀者可對上新站名。

#### Scenario: 逐站資訊完整

- **WHEN** 讀者在任一語言的工作流文件查找任一站
- **THEN** 該站的用途、對應技能名稱、完成判準與下一站四項均可在該文件內找到

#### Scenario: 循舊名可找到 baseline 站

- **WHEN** 讀者以舊稱 onboard 在任一語言的工作流文件搜尋
- **THEN** baseline 站的段落含「舊稱 onboard」字樣，讀者由此對上新站名


<!-- @trace
source: rename-onboard-to-baseline
updated: 2026-09-01
-->

---
### Requirement: 本地與遠端能力對照集中呈現

`docs/product-status.zh-TW.md` 與 `docs/product-status.md` SHALL 提供本地與遠端兩條路徑的能力對照，逐項標示各路徑的可用狀態，作為兩者差異的單一入口。查核日期 SHALL 反映最近一次查核，且文件 SHALL NOT 記載已不成立的文件缺口。

#### Scenario: 差異可一次讀完

- **WHEN** 讀者想知道某項能力在本地與遠端是否都可用
- **THEN** 於產品能力狀態文件的對照中可同時看到該能力在兩條路徑的狀態，無須開啟其他文件

#### Scenario: 缺口記載與現況一致

- **WHEN** 檢視文件中記載的已知文件缺口
- **THEN** 每一條缺口所指的文件確實不存在於版本庫

<!-- @trace
source: user-docs-overhaul
updated: 2026-08-14
-->

---
### Requirement: 使用者面路線圖與內部交付順序分列

版本庫 SHALL 提供面向使用者的路線圖文件 `docs/roadmap.zh-TW.md` 與 `docs/roadmap.md`，涵蓋 SDK 發布、以引擎自建用戶端與內嵌宿主（使用者以引擎自行開發桌面、其他前端，或把引擎內嵌進自己的系統）、遠端協作完整化、agent 工具整合與系統整合五條方向，每條載明要解決的問題、目前進度與可觀察的下一步。該文件 SHALL NOT 出現版本號或日期承諾。尚未完成的方向 SHALL 集中寫在路線圖；product-status 的規劃中列 SHALL 只連到路線圖，SHALL NOT 另行敘述規劃內容。

#### Scenario: 對外方向不含時程承諾

- **WHEN** 讀者開啟任一語言的使用者面路線圖
- **THEN** 五條方向各自可見問題、進度與下一步，且全文不含版本號或日期形式的交付承諾


<!-- @trace
source: docs-embedded-host
updated: 2026-11-18T10:56:03+08:00
-->

---
### Requirement: 文件內部連結全部可解析

全部使用者文件的相對連結與圖片路徑 SHALL 指向版本庫中存在的檔案，且此性質 SHALL 可由一道可重複執行的檢查驗證。

#### Scenario: 連結掃描零斷鏈

- **WHEN** 掃描全部使用者文件的相對連結與圖片路徑
- **THEN** 每一個路徑都對應到版本庫中存在的檔案

<!-- @trace
source: user-docs-overhaul
updated: 2026-08-14
-->

---
### Requirement: 使用者文件採簡化技術英文的寫作紀律

全部使用者文件的散文 SHALL 依 ASD-STE100（Simplified Technical English）的紀律撰寫：一句只講一件事、句子短、用主動語態並點名動作者、同一個動作固定用同一個動詞而不輪換近義詞、三個以上的步驟或並列條件改用清單而不埋進一句話裡、段落先講結果再講細節。英文版 SHALL NOT 使用完成式。專案動詞名與站別名（`validate`、`verify`、`review`、`archive` 等）SHALL 保留原字，不因換詞規則被改寫——它們是識別符而非用語選擇。程式碼區塊、行內程式碼、路徑、識別符與引用原文 SHALL 維持原樣。

此紀律 SHALL 以逐份文件的人工通讀落實，SHALL NOT 以正則式腳本代行——句子是否只講一件事、動詞是否輪換、段落是否先講結果，都不是機器判得準的性質。

#### Scenario: 逐份通讀後無長句與被動堆疊

- **WHEN** 逐份通讀任一使用者文件的散文
- **THEN** 句子各只講一件事、動作者可辨識，且三個以上的並列項以清單而非單句呈現

#### Scenario: 同一動作不輪換動詞

- **WHEN** 同一份文件多次描述同一個動作
- **THEN** 該動作每次都用同一個動詞，近義詞不交替出現

<!-- @trace
source: user-docs-overhaul
updated: 2026-08-14
-->

---
### Requirement: 安裝章節載明桌面 app 與 CLI 的佈署衝突

getting-started（中英）的安裝節 SHALL 載明桌面 app 與 CLI 共用同一個佈署位置所造成的覆蓋行為：macOS 上桌面 app 於每次啟動檢查該位置，未安裝或版本與 app 不同時刪除原有檔案並換為指向內建 CLI 的 symlink，Linux AppImage 僅於版本不符時覆蓋，Windows 由安裝器管理而不動該位置。說明 SHALL 一併給出保留自有 CLI 的做法（改安裝目錄並調整 PATH 順序），SHALL 指出釘選版本會一併失效，SHALL 列出安裝腳本可用的環境變數（安裝位置、釘選版本、npm registry），並 SHALL 為既有 deb 安裝者註明遷移方式（移除 deb 套件後改裝 AppImage）。README（中英）的安裝段 SHALL 以連結導向該節，SHALL NOT 重複上述覆蓋表、環境變數表與 deb 遷移說明。

#### Scenario: 先裝 CLI 再裝桌面 app 的人讀得到後果

- **WHEN** 讀者在 README 的安裝段比較桌面 app 與 CLI 兩條路
- **THEN** README 提供連到 getting-started 安裝節的連結，該節可見覆蓋行為的逐平台差異、對釘選版本的影響，以及保留自有 CLI 的具體做法

#### Scenario: deb 安裝者讀得到遷移方式

- **WHEN** 既有 deb 安裝者在任一語言的 getting-started 安裝節尋找升級方式
- **THEN** 可見「移除 deb 套件後改裝 AppImage」的說明，且 README 與 getting-started 的安裝入口都不再列 deb


<!-- @trace
source: readme-open-source-refresh
updated: 2026-10-15T14:00:05+08:00
-->

---
### Requirement: 開源社群檔案引導貢獻與漏洞回報

版本庫根目錄 SHALL 提供英文的 `CONTRIBUTING.md` 與 `SECURITY.md`；`.github/ISSUE_TEMPLATE/` SHALL 提供 bug 回報與功能建議兩份 YAML issue form 及一份 `config.yml`；`.github/` SHALL 提供 `PULL_REQUEST_TEMPLATE.md`。

`CONTRIBUTING.md` SHALL 涵蓋：開發環境入口（連到 `docs/development.md`）、送出 PR 前要執行的測試指令、Conventional Commits 規範、以 Speclink 變更（`speclink/changes/`）描述行為改動的做法，以及 issue 與 PR 可用英文或繁體中文撰寫。

`SECURITY.md` SHALL 指示以 GitHub 私下漏洞回報（Security 分頁的 Report a vulnerability）回報漏洞，SHALL 載明受支援的版本為最新發布版本，SHALL NOT 要求在公開 issue 揭露漏洞細節，SHALL NOT 列出任何個人信箱。

bug 回報表單 SHALL 以必填欄位要求 Speclink 版本、作業系統、使用模式（Local 或 Remote）、重現步驟、預期結果與實際結果，並 SHALL 提醒回報者不要貼上存取金鑰、setup token 或內部網址。`config.yml` SHALL 提供一個指向 SECURITY 私下回報的聯絡連結。兩版 README 的參與貢獻段 SHALL 連到 `CONTRIBUTING.md` 與 `SECURITY.md`。

#### Scenario: 外部貢獻者找到送 PR 的方式

- **WHEN** 外部貢獻者從任一語言 README 的參與貢獻段開啟 `CONTRIBUTING.md`
- **THEN** 可見開發環境入口連結、送出 PR 前要執行的測試指令、Conventional Commits 規範，以及可用英文或繁體中文撰寫 issue 與 PR 的說明

#### Scenario: 漏洞回報者被導向私下管道

- **WHEN** 發現漏洞的人開啟 `SECURITY.md`，或在新增 issue 的選單中尋找漏洞回報方式
- **THEN** 文件與選單都指向 GitHub 私下漏洞回報，不要求公開 issue，且全文不含個人信箱

#### Scenario: bug 回報表單要求必要資訊

- **WHEN** 使用者以 bug 回報表單新增 issue 而未填 Speclink 版本或重現步驟
- **THEN** GitHub 依表單的必填設定拒絕送出；表單說明可見「不要貼上存取金鑰、setup token 或內部網址」的提醒


<!-- @trace
source: spec-dir-path-rewrite
updated: 2026-10-25T21:44:20+08:00
-->

---
### Requirement: 品質關卡蓋章效果與非成員錯誤碼的文件揭露

中英文 workflow 文件 SHALL 說明品質關卡蓋章的工單消耗效果：蓋章於同一原子寫入內寫入章欄位並刪除工單（review.md 與 verify.md）、封存的已蓋章 change 不含工單檔、僅未結工單經 carry 旗標隨封存移動、fs 模式的工單文字僅存於 git 歷史、remote 模式蓋章後工單文字不可回讀。中英文 remote-getting-started SHALL 以 403（permission_denied）描述已登入非成員讀取專案資源的結果，SHALL NOT 寫成 404。中英文 verb-contract 參考文件的本質本機動詞列 SHALL 與 CLI 的實際宣告一致：SHALL 含 demo，SHALL NOT 含 trace、change rank 與 plan --strict-overlap（三者在遠端專案可用）。

#### Scenario: 讀者可自 workflow 查得蓋章後工單去向

- **WHEN** 讀者於 workflow 文件的品質關卡段落查詢蓋章效果
- **THEN** 文件說明蓋章刪除工單、封存不含工單檔、remote 模式工單文字不可回讀，讀者不需翻正式規格即可得知 show 於蓋章後回報無工單為預期行為

#### Scenario: 非成員錯誤碼敘述與正式規格一致

- **WHEN** 讀者依 remote-getting-started 的 membership 段落驗證非成員讀取行為
- **THEN** 文件敘述的狀態碼為 403，與 server-identity 正式規格及實際 server 行為一致

#### Scenario: 本質本機動詞列表完整

- **WHEN** 讀者於 verb-contract 參考文件查閱動詞模式分岔表
- **THEN** FsOnly 列含 demo、不含 trace，且與 CLI dispatch 的實際宣告一致


<!-- @trace
source: docs-embedded-host
updated: 2026-11-18T10:56:03+08:00
-->

---
### Requirement: 使用者文件載明本地產物的純文字可攜性

使用者文件 SHALL 說明 **Local 模式**的產物位置——規格資料夾（預設 `speclink/`）下的 `specs/<capability>/spec.md`、`changes/<名稱>/`、`changes/archive/` 與 `config.yaml`——並說明內容為純 Markdown 與 YAML、可不經 Speclink 讀寫、每次變動皆呈現於 Git diff；說明 SHALL 明示此可攜性不適用遠端模式（遠端專案的正式規格由 Server 持有，checkout 裡沒有規格檔）。說明 SHALL 一併載明 Speclink 在這些產物上的兩項擴充：`discussions/` 與各變更目錄的 `.meta.yaml`。此說明 SHALL 出現於 README 中英兩版與入門教學中英兩版。這些說明 SHALL NOT 宣稱與 OpenSpec 相容或沿用 OpenSpec 的目錄結構；README 特色段與入門教學 SHALL 寫明可從 OpenSpec 專案匯入、且相容為單向：在 OpenSpec 專案執行 `speclink init` 會把 `openspec/` 搬到 `speclink/`，之後 OpenSpec CLI 讀不到這個專案。README 致謝段對 OpenSpec 目錄結構的致謝不受此限。

#### Scenario: 讀者判斷得出資料可攜

- **WHEN** 讀者在 README 或入門教學（中英任一版）讀到本地產物的說明
- **THEN** 可見產物位於 `speclink/` 下的目錄位置、純文字格式、不裝 Speclink 也能讀寫、Git diff 可見的事實，以及 Speclink 額外新增的兩樣東西（`discussions/` 與 `.meta.yaml`），並可見此說明只適用 Local 模式

#### Scenario: 本地產物說明寫明單向匯入

- **WHEN** 讀者在 README 特色段或入門教學中，尋找 speclink 與 OpenSpec 的關係
- **THEN** 說明寫出在 OpenSpec 專案執行 `speclink init` 即可匯入、資料夾會搬到 `speclink/`、之後 OpenSpec CLI 讀不到這個專案；沒有「相容 OpenSpec」或「沿用 OpenSpec 的目錄結構」的宣稱（英文版同樣沒有 OpenSpec-compatible 或 OpenSpec folder layout 的宣稱）


<!-- @trace
source: docs-embedded-host
updated: 2026-11-18T10:56:03+08:00
-->

---
### Requirement: workflow 文件載明蓋章前的預防規矩

中英文 workflow 文件的「品質關卡的共同規則」SHALL 載明兩條蓋章前的預防規矩，並各自寫出原因：先把最新的主分支合進來（rebase 或合併）再跑品質關卡——主分支前進時改到變更範圍內的檔，即使合併沒有衝突也會讓章失效；例外是 worktree：以 worktree-merge 技能合併時會核對並沿用章，SHALL 寫明沿用的三種結果（內容沒變、只複查有衝突的檔、不沿用而要重跑）；專案有 CI 時先等 CI 在所有平台通過再蓋章——章凍結範圍內檔案的內容指紋，蓋章後為了 CI 再修任何一行都會讓章失效。同一節 SHALL 說明章失效後重新蓋章要從首輪重跑兩道關卡（工單在蓋章時已刪除），SHALL NOT 寫成只要「再跑一輪」。

#### Scenario: 讀者在共同規則看到兩條預防規矩

- **WHEN** 讀者打開 docs/workflow.zh-TW.md 或 docs/workflow.md 的「品質關卡的共同規則」
- **THEN** 可見「先合進主分支再跑關卡」與「先等 CI 綠再蓋章」兩條規矩，各自附原因，且中英兩版一一對應

#### Scenario: 重蓋成本寫實

- **WHEN** 讀者在同一節查「蓋章後檔案又被改」怎麼辦
- **THEN** 說明寫出重新蓋章要從首輪重跑兩道關卡、原因是工單在蓋章時已刪除，沒有「再跑一輪」的說法

#### Scenario: 讀者查到 worktree 合併後章的去向

- **WHEN** 讀者在 docs/workflow.zh-TW.md 或 docs/workflow.md 查「worktree 內蓋的章合併後還算不算數」
- **THEN** 可見三種結果各自的條件，以及連到遠端的專案不核對的原因，且中英兩版一一對應


<!-- @trace
source: stamp-survives-merge
updated: 2026-12-24T23:36:02+08:00
-->

---
### Requirement: 入門教學與設定說明載明規格資料夾的遷移

入門教學（中英）SHALL 說明：新專案的規格資料夾是 `speclink/`；舊版建立的 `openspec/` 專案在升級後執行 `speclink update` 會自動搬到 `speclink/`，有其他 worktree 或未提交修改時會暫緩並說明原因，搬完要自己 commit，團隊成員要先升級再 pull。設定說明（中英）的 `spec_dir` 欄位 SHALL 寫明預設值為 `speclink`、遷移與匯入都不會寫入此欄位，以及明寫 `spec_dir` 時不會自動遷移。

#### Scenario: 舊專案使用者查得到遷移方式

- **WHEN** 讀者在 docs/getting-started.zh-TW.md 或 docs/getting-started.md 查舊專案升級後要做什麼
- **THEN** 可見執行 `speclink update` 自動遷移、暫緩的兩個條件、要自己 commit 與團隊先升級再 pull 的說明，且中英兩版一一對應

#### Scenario: 設定說明的 spec_dir 預設值

- **WHEN** 讀者在 docs/configuration.zh-TW.md 或 docs/configuration.md 查 `spec_dir`
- **THEN** 預設值為 `speclink`，並說明遷移與匯入都不寫入此欄位、明寫時不自動遷移

<!-- @trace
source: spec-dir-migration
updated: 2026-10-23T23:15:21+08:00
-->

---
### Requirement: 官方 server 定位為示範與試用

使用者文件描述遠端專案時 SHALL 說明 `speclink-server` 是示範與試用用的，並 SHALL 把正式使用導向把引擎內嵌進自己的系統。定位句 SHALL 逐字出現：繁體中文版是「官方 server 是示範與試用用的。它讓你不寫程式就能試遠端專案。正式使用請把引擎內嵌進自己的系統。」，英文版是「The official server is for demonstration and trial. It lets you try remote projects without writing code. For production use, embed the engine in your own system.」。定位句 SHALL 出現於 README 中英兩版的「試用官方 server」一節的開頭、Remote 入門教學中英兩版、Server 部署文件中英兩版的開頭，以及 Server 備份與還原文件中英兩版的開頭。文件 SHALL 說明官方 server 與內嵌的宿主用同一套宿主套件與同一份儲存契約組成，CLI 與 Speclink Desktop 對兩者同樣可用。文件 SHALL NOT 把官方 server 稱為參考實作，SHALL NOT 把它寫成正式環境的建議做法。

#### Scenario: 讀者判斷得出正式使用的路徑

- **WHEN** 讀者在 README 或 Remote 入門教學（中英任一版）讀到官方 server
- **THEN** 可見定位句，以及通往「把 Speclink 內嵌進你的系統」的連結

#### Scenario: 營運文件開頭標明定位

- **WHEN** 讀者開啟 Server 部署或 Server 備份與還原文件（中英任一版）
- **THEN** 第一個 H2 之前可見定位句

#### Scenario: 能力對照表標明量測對象

- **WHEN** 讀者查閱本地與遠端能力對照表
- **THEN** 表格載明遠端一欄以官方的示範用 server 為量測對象，並說明內嵌的宿主行為相同、差異列在已知缺口

<!-- @trace
source: docs-embedded-host
updated: 2026-11-18T10:56:03+08:00
-->

---
### Requirement: 使用者文件採用本機專案與遠端專案的用詞

README 與 docs SHALL 用下列用詞描述兩條路徑與整合的概念：使用者看到的是本機專案、遠端專案、Server（英文版 local project、remote project、Server）；整合者看到的是宿主、內嵌、SDK、宿主套件、儲存接口、入口、合格測試（英文版 host、embed、SDK、host kit、store port、entry point、conformance tests）。SDK SHALL 只指 npm 套件 `@speclink/engine` 這個工具箱，SHALL NOT 用來統稱整塊遠端功能。README 與 docs 的中英兩版 SHALL NOT 出現「Remote Store」「Self-hosting」「自架 server」「團隊模式」「主機套件」。`speclink/LANGUAGE.md` SHALL 有本機專案、遠端專案、宿主、內嵌、SDK、宿主套件、儲存接口、入口、合格測試的詞條；遠端專案的 avoid SHALL 含「團隊模式」，宿主套件的 avoid SHALL 含「主機套件」；「儲存後端」詞條的定義 SHALL 指示範用 server 的儲存（三個儲存接口範例之一）與它的狀態，SHALL NOT 提到 TeamStore。

#### Scenario: 舊的說法不再出現

- **WHEN** 在 README 與 docs 的中英兩版搜尋 Remote Store、Self-hosting、自架 server、團隊模式、主機套件
- **THEN** 沒有命中

#### Scenario: 詞彙表有新的詞條

- **WHEN** 檢視 `speclink/LANGUAGE.md`
- **THEN** 可見九個新詞條各自的定義、avoid 與理由；儲存後端的定義不含 TeamStore

#### Scenario: 詞彙守門涵蓋新的 avoid 詞

- **WHEN** 在任一份繁體中文的使用者文件、介面文案或技能原稿寫入「團隊模式」後執行詞彙守門
- **THEN** 守門失敗並指出該檔與該詞

<!-- @trace
source: docs-embedded-host
updated: 2026-11-18T10:56:03+08:00
-->

---
### Requirement: 內嵌宿主的文件涵蓋宿主套件的對外介面

Node SDK 文件（中英兩版）SHALL 以宿主套件為主線，並 SHALL 涵蓋：`createHost` 與它的輸入；三個儲存函式（列出、讀取、提交）的輸入輸出與三項保證；用套件裡的合格測試檢查自己的實作；兩個掛鉤（執行前可拒絕、提交後只能旁觀且不保證送達）；`host.dispatch` 與 Agent 工具定義的匯出；`host.handleRequest`（宿主只掛一條路由，驗不出身分時傳空值）；登入方式的宣告；技能清單的設定；呼叫時附上自由欄位；匯出與匯入的方法與大小上限（含宿主框架的本文上限要不小於它、壓縮由路由層做）。文件 SHALL 說明 `createEngine` 接受本機資料夾與 Server 兩種規格位置，SHALL 有連到 Server 的兩種寫法各一段完整範例（`send` 與網址加 token），並寫明登入由宿主負責、每次呼叫都會握手與失敗時的 `code`；SHALL NOT 含 Store 物件與它的方法表。文件 SHALL 內嵌 SDK 的組成圖與一個動詞的四個步驟圖。文件裡每一段範例程式用到的匯出名稱 SHALL 存在於套件的型別宣告。

#### Scenario: 整合者照文件接上自己的儲存

- **WHEN** 整合者照 Node SDK 文件實作三個儲存函式、執行合格測試、建立宿主套件並掛一條路由
- **THEN** 文件提供每一步的範例程式與預期結果，不需要翻正式規格

#### Scenario: 文件不含已移除的介面

- **WHEN** 在 Node SDK 文件的中英兩版搜尋 Store 物件的方法名稱（例如 listChanges、writeArtifact）與「31」個方法的說法
- **THEN** 沒有命中

#### Scenario: 範例用到的名稱存在

- **WHEN** 取出 Node SDK 文件範例程式裡從 `@speclink/engine` 取用的名稱，對照套件的型別宣告
- **THEN** 每個名稱都在型別宣告裡

#### Scenario: 整合者在程式碼旁邊連到自己的 Server

- **WHEN** 規格在 Server 的整合者讀 Node SDK 文件（中英任一版）的「規格在 Server、程式碼在本機」一節
- **THEN** 該節寫明 `createHost` 與 `createEngine` 各用在哪裡，並有 `send` 直接呼叫 `host.handleRequest` 與網址加 token 兩段可以執行的範例


<!-- @trace
source: engine-remote-store
updated: 2026-12-26T18:14:33+08:00
-->

---
### Requirement: 儲存接口的範例有專文說明

Server 儲存後端文件（中英兩版，檔名不變）SHALL 改以儲存接口的範例為主題，並 SHALL 說明：三個範例（SQLite、PostgreSQL、檔案系統）的位置與它們也是示範用 server 的儲存；每個範例的資料表或檔案配置；一次提交怎麼做到全部成功或全部不做、版本比對，以及事件與寫入同一次交易；事件記錄與它的序號；範例不做的事（連線池、TLS、配置版本之間的遷移、多個實例之間的事件傳遞）。文件 SHALL NOT 含契約版本、等級、能力清單與資料結構遷移的說明。

#### Scenario: 整合者找得到同類儲存的範例

- **WHEN** 用 PostgreSQL 的整合者開啟這份文件
- **THEN** 可見 PostgreSQL 範例的位置、資料表、一次提交的步驟與它的限制

#### Scenario: 管理者選擇示範用 server 的儲存

- **WHEN** 示範用 server 的管理者要在三種儲存之間選擇
- **THEN** 文件說明各自適合的情況與設定方式，並連到 Server 部署文件

<!-- @trace
source: docs-embedded-host
updated: 2026-11-18T10:56:03+08:00
-->

---
### Requirement: 遠端專案的登入與技能來源有說明

Remote 入門教學（中英兩版）SHALL 說明：三種登入方式（瀏覽器登入、裝置登入、存取金鑰）與用戶端選擇的順序；Server 沒有宣告登入方式時的行為；存取金鑰存放在哪裡；連上遠端專案之後執行 `speclink update` 取得技能；遠端專案的技能由 Server 提供，版本跟著 Server；連到一台 Server 等於信任它提供的技能。設定說明（中英兩版）SHALL 說明 CLI 的技能版本提醒（什麼時候出現、同一台 Server 一天最多一次、不擋操作）與它的狀態檔位置。「動詞在遠端的差異」一節 SHALL 與 CLI 的實際行為一致。

#### Scenario: 讀者知道技能從哪裡來

- **WHEN** 讀者在 Remote 入門教學讀到連上遠端專案之後的步驟
- **THEN** 可見執行 `speclink update` 的指示、技能來自 Server 的說明，以及信任的說明

#### Scenario: 讀者知道會用哪一種登入方式

- **WHEN** 讀者要連到一台宣告了瀏覽器登入的 Server
- **THEN** 文件說明用戶端會先用瀏覽器登入，以及怎麼改用另外兩種

<!-- @trace
source: docs-embedded-host
updated: 2026-11-18T10:56:03+08:00
-->

---
### Requirement: 動詞參考文件涵蓋遠端可用的動詞與新增的路由

動詞與旗標的參考文件（中英兩版）SHALL 列出本系列新增的動詞與旗標：`evidence show`、`change landed`、`change field set`、`change field unset`、`discuss field set`、`discuss field unset`，以及 `new change` 與 `discuss new` 的 `--field`。文件 SHALL 列出 `list --json` 新增的 `created` 與 `modifiedAt`，與 `show --json` 新增的審查、驗證、分支與落地欄位。端點一節 SHALL 列出新增的路由：溯源、嚴格重疊的 plan、技能、匯出、自由欄位的寫入，以及不用登入就能查的登入方式；並說明審查與驗證的事件歸到變更。文件列出的每個動詞與旗標 SHALL 存在於 CLI 的說明輸出。

#### Scenario: 讀者查得到新的動詞

- **WHEN** 讀者在動詞參考文件查 `change landed`
- **THEN** 可見它的用法、旗標與它只記錄不檢查的說明

#### Scenario: 文件與 CLI 一致

- **WHEN** 取出動詞參考文件列出的動詞與旗標，對照已建置的 CLI 的說明輸出
- **THEN** 每一個都存在

<!-- @trace
source: docs-embedded-host
updated: 2026-11-18T10:56:03+08:00
-->

---
### Requirement: 已知缺口逐項列出

專案能力狀態（中英兩版）SHALL 有「已知缺口」一節，逐項列出這個系列刻意延後或不做的項目，每項 SHALL 說明影響誰與目前的替代做法。清單 SHALL 至少含：`task done` 不替宿主收集改了哪些檔；用 Node 內嵌的宿主沒有推送事件；baseline 與 manual 兩支技能在遠端專案被拒絕；連到沒有宣告技能的舊版 Server 時用本機的範本；已封存的文件不能改自由欄位，也沒有依欄位查詢的動詞；CLI 沒有匯入匯出的動詞；沒有 JavaScript 寫的儲存接口範例；示範用 server 只支援單一實例；規格放在 checkout 之外的本機位置（`spec_dir` 不檢查絕對路徑與 `../`，行為未定義）；唯讀引用另一套規格；遠端專案的自訂產出流程；嚴格一致的讀取快照；多個宿主實例之間的推送事件。已經由後面的變更解決的缺口 SHALL 從這一節的表格移到表格下方列出已解決缺口的清單，每項 SHALL 寫明它已經解決與現在的做法，SHALL NOT 直接刪除，也 SHALL NOT 留在表格裡。「沒有把封存的討論記錄搬回來的動詞」與「沒有寫入詞彙表的動詞」兩項已經由 speclink discuss restore 與 speclink language replace 解決；「沒有本機規格檔的內嵌宿主不能用需要 checkout 的動詞」已經由 createEngine 連到 Server 的形式解決。這三項 SHALL 列在表格下方的那份清單，SHALL NOT 列在表格。README 的「目前狀態」SHALL 用一行連到這一節，SHALL NOT 複製清單。路線圖 SHALL 為其中屬於之後方向的項目提供落點。

#### Scenario: 整合者在採用前看得到缺口

- **WHEN** 整合者開啟專案能力狀態的已知缺口一節
- **THEN** 可見每一項缺口、它影響誰，以及目前的替代做法

#### Scenario: 缺口與提案一致

- **WHEN** 把前二十個變更封存後的提案裡寫的「已知缺口」與討論結論的延後項目，逐項對照這一節
- **THEN** 每一項都在這一節，或在文件裡註明已經由後面的變更解決

#### Scenario: 已經解決的缺口留在表格下方的清單

- **WHEN** 讀者在專案能力狀態（中英任一版）的已知缺口一節找「把封存的討論記錄搬回來」與「寫入詞彙表」
- **THEN** 表格裡沒有這兩項；表格下方的清單各有一條，寫明已經解決，並分別指出 speclink discuss restore 與 speclink language replace

#### Scenario: 需要 checkout 的動詞已經解決

- **WHEN** 規格在 Server 的宿主開發者在專案能力狀態（中英任一版）的已知缺口一節找「需要 checkout 的動詞」
- **THEN** 表格裡沒有「沒有本機規格檔的內嵌宿主不能用」這一項；表格下方的清單有一條，寫明在有程式碼的地方用 createEngine 連到 Server，並說明 host.dispatch 仍然拒絕這些動詞


<!-- @trace
source: engine-remote-store
updated: 2026-12-26T18:14:33+08:00
-->

---
### Requirement: 圖解以自帶樣式的 SVG 呈現

使用者文件 SHALL 內嵌五張圖解：整體形態（README 的「把 Speclink 內嵌進你的系統」）、SDK 的組成與一個動詞的四個步驟（Node SDK 文件）、你的系統與官方 server 共用宿主套件（Server 部署文件）、技能用路徑讀與用動詞讀（工作流程文件）。圖檔 SHALL 是 SVG，放在 `docs/assets/figures/zh-TW/` 與 `docs/assets/figures/en/`，兩組檔名 SHALL 逐一相同，圖裡的文字各用該語言。每個 SVG SHALL 自己帶樣式與不透明的背景，SHALL NOT 依賴頁面的樣式表、外部字型、外部圖片或 script。每張圖 SHALL 至少被一份同語言的使用者文件引用，引用處 SHALL 有說明圖意的替代文字，並在圖的前後以文字說明同一件事。圖的內容 SHALL 與實作一致。

#### Scenario: 圖在深色與淺色頁面都看得清楚

- **WHEN** 在 GitHub 的淺色與深色主題開啟含圖的文件
- **THEN** 每張圖都有自己的背景，文字與線條清楚可讀

#### Scenario: 兩組圖檔對等

- **WHEN** 比對兩個語言資料夾的圖檔
- **THEN** 檔名逐一相同；中英成對的文件引用相同的圖檔名序列，各自指向自己語言的資料夾

#### Scenario: 圖檔不帶外部資源

- **WHEN** 檢查任一張圖的原始內容
- **THEN** 沒有 script、沒有外部的樣式表、字型與圖片連結

<!-- @trace
source: docs-embedded-host
updated: 2026-11-18T10:56:03+08:00
-->

---
### Requirement: 示範用 server 的升級步驟有說明

Server 部署文件（中英兩版）的升級一節 SHALL 說明從 0.12.0 以前的版本升級的步驟：以舊版執行備份、把設定指向空的儲存位置與空的 identity 資料庫、以新版執行還原並確認驗證報告；並 SHALL 說明新版遇到舊資料時會拒絕啟動且不改動它，以及回退的方式（換回舊版並指回原本的位置）。Server 備份與還原文件 SHALL 說明備份格式第 2 版、新版能檢查與還原第 1 版的備份，以及舊版讀不了第 2 版的備份。

#### Scenario: 管理者照文件完成升級

- **WHEN** 0.12.0 的示範用 server 的管理者照 Server 部署文件的升級一節操作
- **THEN** 文件給出三個步驟各自的指令與預期的輸出，以及失敗時怎麼回退

#### Scenario: 管理者直接換版本啟動

- **WHEN** 管理者沒有先備份就用新版啟動
- **THEN** 文件說明 server 會拒絕啟動、資料沒有被改動，以及接下來要做的事

<!-- @trace
source: docs-embedded-host
updated: 2026-11-18T10:56:03+08:00
-->

---
### Requirement: SDK 文件說明伺服端匯入、釋放認領的掛鉤與蓋章指紋

Node SDK 文件（中英兩版）SHALL 有一段「在伺服端匯入」，接在匯出本機專案的說明之後，並 SHALL 寫明：後端只下載規格資料夾時，`createEngine` 的 `root` 指到它的上一層、`store.specDir` 給資料夾名稱，不給 `specDir` 時讀 `root/.speclink.yaml` 的 `spec_dir`；`root` 底下沒有規格資料夾時 `exportScope` 以 `no spec folder:` 開頭的訊息拒絕；`limits.importBytes` 也管程序內呼叫的 `host.importScope`（預設 32 MiB），匯出沒有上限；匯入是一次性的搬遷，不是同步；要重新匯入，宿主以取代模式呼叫 `host.importScope`（`mode: 'replace'`），先以 `dryRun: true` 試跑；文件 SHALL 寫明取代讓範圍的內容等於匯入包，會刪掉匯入後在宿主裡做的全部改動（變更、討論、蓋章），流程設定會變成 repo 的版本；文件 SHALL 提供一段範例：取代前以 `workflow-config show --json` 讀出目前的流程政策，試跑並把 `removed` 給管理者確認，取代，再以 `workflow-config set` 把宿主管理的政策鍵寫回去，並 SHALL 寫明「先調政策、再匯入」用同一段範例。文件 SHALL NOT 再要求宿主自己清空儲存。

Node SDK 文件的「匯出與匯入」一節 SHALL 說明 `mode` 與 `dryRun`、回報的 `added`、`changed`、`removed`、內容相同的文件不重寫、空的匯入包不能取代、取代期間另一方的寫入有哪些不會被察覺以及宿主怎麼擋住；匯入的原因代碼表 SHALL 有五列，含 `empty_bundle` 與 `scope_changed`。文件 SHALL 寫明取代模式只在程序內的呼叫提供，HTTP 入口的 `POST /import` 只收空的範圍；動詞參考文件（中英兩版）的匯入一節 SHALL 寫同一件事。Node SDK 文件的掛鉤段落 SHALL 寫明 `scope-import` 的參數是 `documents`、`bytes`、`mode`、`dryRun`。

Node SDK 文件的掛鉤段落 SHALL 在封存的範例之後提供「只讓認領的人與管理者釋放認領」的範例：命令名稱是 `claim-release`、變更名稱在 `params.name`；以 `read` 讀 `show --json` 的 `claimed`，有 `byId` 時比對身分的 `id`，沒有時比對名稱；`read` 以 `code` 為 `not_found` 拒絕時放行，由釋放本身回報找不到變更；`read` 的其他錯誤 SHALL 往外拋，這時掛鉤失敗，這次呼叫 SHALL NOT 放行，儲存 SHALL NOT 收到寫入；管理者由宿主自己的函式判斷。範例 SHALL 是可以單獨貼上的函式宣告（`async function beforeCommand(...)`），SHALL NOT 用只在物件字面值裡成立的方法寫法。文件 SHALL 寫明 Speclink 不限定誰可以釋放認領，並 SHALL 寫明掛鉤給的 `reason` 會出現在哪裡：CLI 原文印到 stderr；Speclink Desktop 沒有釋放認領的操作，認領被拒時失敗提示帶出原因。動詞參考文件（中英兩版）的釋放認領一節 SHALL 只保留命令名稱的說明並連到這個範例，SHALL NOT 另留一份範例程式。

Node SDK 文件的掛鉤段落 SHALL 說明如何在封存前比對蓋章時的檔案：以 `read(['show', <變更>, '--json', '--detail'])` 讀 `review.scope` 與 `verify.scope`，逐項比對宿主自己算出的指紋。指紋的算法 SHALL 寫成：能以 UTF-8 解讀的檔，把 CRLF 換成 LF 後取 SHA-256（小寫十六進位）；不能以 UTF-8 解讀的檔，取原始位元組的 SHA-256；開頭的 BOM 保留。文件 SHALL 寫明蓋章時已不存在的檔不在 `scope` 裡。文件裡算指紋的範例程式對同一個檔 SHALL 得到與引擎蓋章時相同的值。動詞參考文件（中英兩版）SHALL 列出 `show` 的 `--detail` 與 `scope` 的形狀。

#### Scenario: 整合者照文件在伺服端匯入

- **WHEN** 整合者照 Node SDK 文件的「在伺服端匯入」，把只含規格資料夾的下載內容交給 `createEngine` 與 `exportScope`，再交給 `host.importScope`
- **THEN** 文件提供 `root` 與 `specDir` 的寫法、放錯位置時的錯誤訊息開頭、大小上限與重新匯入的步驟，不需要翻正式規格

#### Scenario: 釋放範例在讀取失敗時不放行

- **WHEN** 宿主以 Node SDK 文件的釋放範例當 `beforeCommand`，以不是認領的人、也不是管理者的身分執行 `claim --release`，而範例裡的 `read` 因儲存出錯而失敗（錯誤代碼不是 `not_found`）
- **THEN** 這次呼叫失敗，認領沒有被釋放，儲存沒有收到寫入

##### Example: 釋放範例對各種情況的結果

| 情況 | 結果 |
| --- | --- |
| 認領的人釋放 | 釋放成功 |
| 管理者釋放別人的認領 | 釋放成功 |
| 不是認領的人，也不是管理者 | 以 `refused` 拒絕，訊息是範例給的 `reason` |
| 變更不存在 | 以 `not_found` 拒絕，由釋放本身回報 |
| 範例裡的 `read` 因儲存出錯而失敗 | 呼叫失敗，不釋放，儲存沒有收到寫入 |

#### Scenario: 釋放的範例只有一份

- **WHEN** 在中英兩版的動詞參考文件與 Node SDK 文件搜尋 `claim-release` 的範例程式
- **THEN** 範例程式只出現在 Node SDK 文件的掛鉤段落，動詞參考文件只有命令名稱的說明與連結

#### Scenario: 文件的指紋範例與引擎一致

- **WHEN** 以文件的指紋範例程式，對一個開頭有 BOM 的 UTF-8 檔、一個行尾是 CRLF 的檔與一個不是 UTF-8 的檔算出指紋，再以引擎蓋章時用的指紋規則對同樣三份內容算出指紋
- **THEN** 兩邊的三個值逐一相同

#### Scenario: 參考文件列出 show 的 --detail

- **WHEN** 在中英兩版的動詞參考文件搜尋 `show` 的 `--detail`
- **THEN** 兩版都說明它只能和 `--json` 一起用、`scope` 只在已蓋章的關卡出現，並附輸出範例

#### Scenario: 整合者照文件重新匯入並保住流程政策

- **WHEN** 整合者照 Node SDK 文件「在伺服端匯入」的重新匯入範例，對一個管理者設了 `tdd` 為 true 的範圍執行：讀出流程政策、試跑、取代、把 `tdd` 寫回去；匯入包的流程設定沒有 `tdd`
- **THEN** 試跑的 `changed` 含 `config.yaml`，範圍在試跑後不變；取代之後範圍的文件等於匯入包；範例跑完之後 `workflow-config show --json` 的 `tdd` 是 true

#### Scenario: 文件不再要求宿主清空儲存

- **WHEN** 在中英兩版的 Node SDK 文件搜尋重新匯入的步驟
- **THEN** 步驟是取代模式與試跑；文件沒有要求宿主在自己的儲存裡刪除這個範圍的文件

#### Scenario: 文件寫明取代模式不經 HTTP 入口

- **WHEN** 讀者在中英兩版的 Node SDK 文件與動詞參考文件查匯入
- **THEN** 兩份文件都寫明 `POST /import` 只收空的範圍，取代模式只在宿主的程式呼叫 `host.importScope` 時提供


<!-- @trace
source: import-replace-mode
updated: 2026-11-22T10:01:56+08:00
-->

---
### Requirement: SDK 文件說明匯出失敗的位置、鍵的契約、範圍摘要與匯出匯入的耗時

Node SDK 文件（中英兩版）的「匯出本機專案」一節 SHALL 列出 `engine.exportScope()` 帶 `reason` 的六種失敗，含 `change_schema_unusable`，並 SHALL 寫明 `reason` 是 `invalid_change_metadata` 或 `change_schema_unusable` 時 Error 另有 `change`（變更的資料夾名稱）與 `path`（metadata 檔相對於專案根目錄的路徑）兩個屬性，其他失敗沒有這兩個屬性。文件 SHALL NOT 再把「變更指定的產出流程找不到」舉為沒有 `reason` 的失敗。

Node SDK 文件說明儲存函式的一節 SHALL 寫明鍵的對照表是契約：既有的鍵不會改，宿主可以依它在自己的儲存裡統計；文件 SHALL NOT 讓讀者以為鍵的命名是引擎的內部細節。同一節之後 SHALL 有一小節「範圍的摘要」，寫明三樣資料的來源：各類文件的數量用鍵的前綴在宿主自己的儲存裡計算；最後寫入的人與時間取自 `commit` 函式收到的 `actor` 與 `at`；各階段的變更數用每個範圍一次 `host.dispatch` 的 `list --json`，這個呼叫會經過 `beforeCommand`。文件 SHALL 寫明 Speclink 不提供另外的摘要呼叫。

Node SDK 文件的「在伺服端匯入」一節 SHALL 寫明匯出與匯入的耗時量級與進度的位置：`engine.exportScope()` 與 `host.importScope()` 沒有進度回呼；一個約 1,600 份文件、約 19 MB 的規格資料夾，兩步各在數秒內完成；匯入只呼叫宿主的 `list` 一次與 `commit` 一次，寫入的時間在宿主自己的 `commit` 函式裡；下載規格資料夾是宿主自己的工作，進度由宿主提供。

中英兩版的這三處 SHALL 結構與事實對等。套件的型別說明（`index.d.ts`）裡 `exportScope` 的說明 SHALL 與文件一致：六個代碼與 `change`、`path` 兩個屬性。

#### Scenario: 整合者照文件處理產出流程造成的匯出失敗

- **WHEN** 整合者讀任一語言的 Node SDK 文件的「匯出本機專案」一節，要替 `engine.exportScope()` 的失敗顯示自己的說明
- **THEN** 文件的表列出六個 `reason`，含 `change_schema_unusable`；文件寫明哪兩個 `reason` 帶 `change` 與 `path`，整合者不需要比對訊息的文字就能指出是哪一個變更

#### Scenario: 整合者照文件計算範圍的摘要

- **WHEN** 整合者要在自己的管理頁顯示一個範圍有幾份正式規格、幾個進行中的變更、幾份討論，以及最後寫入的人與時間
- **THEN** 文件的「範圍的摘要」一節寫明每一樣資料的來源，並寫明鍵的對照表是契約；整合者不需要翻正式規格，也不會去找不存在的摘要呼叫

##### Example: 摘要的三樣資料與來源

| 資料 | 來源 |
| --- | --- |
| 正式規格的數量 | 自己的儲存裡以 `specs/` 開頭的鍵 |
| 進行中變更的數量 | 自己的儲存裡以 `changes/` 開頭的鍵，取第二段不重複的名稱 |
| 已封存變更的數量 | 以 `archive/changes/` 開頭的鍵，取第三段不重複的名稱 |
| 討論的數量 | 以 `discussions/` 與 `archive/discussions/` 開頭的鍵 |
| 最後寫入的人與時間 | `commit` 函式收到的 `actor` 與 `at` |
| 各階段的變更數 | 每個範圍一次 `host.dispatch` 的 `list --json` |

#### Scenario: 整合者從文件得知進度由誰提供

- **WHEN** 整合者要在匯入大的規格資料夾時顯示進度，讀 Node SDK 文件的「在伺服端匯入」一節
- **THEN** 文件寫明引擎的兩步沒有進度回呼、各在數秒內完成，並寫明進度在宿主自己的下載與 `commit` 函式裡

#### Scenario: 中英兩版對等

- **WHEN** 對照 `docs/sdk-node.md` 與 `docs/sdk-node.zh-TW.md` 的這三處
- **THEN** 兩版有相同的小節、相同的表列數與相同的事實；`node --test scripts/*.test.mjs scripts/*/*.test.mjs` 的文件對照測試通過

<!-- @trace
source: export-failure-reason-and-location
updated: 2026-11-21T23:50:24+08:00
-->

---
### Requirement: 動詞參考文件載明任務行的切分規則

動詞參考文件（docs/verb-contract 的中英兩版）SHALL 各有一節說明讀取端怎麼把 tasks.md 的一個任務行切成序號、標題、內文與驗證，錨點 SHALL 為 `task-line-shape`。這一節 SHALL 寫明：行首的勾選框與選用的 `[M]` 標記；行尾的 stable ID 註解在切分前先移除；三個驗證標記依「驗證：」「検証：」「Verify: 」的順序取第一個有出現的，在它首次出現的位置切；有全形「：」時以首個全形「：」切標題與內文，沒有時才以首個「半形冒號後接一個空白」切；「Verify: 」與半形冒號在行內程式碼內不算標記；切不到時整段為標題。這一節 SHALL 附一張含繁體中文、日文、英文各一個任務的例子表，並 SHALL 說明這個形狀是 tasks 指示給寫入端的建議、既有的任務不保證符合。文件寫的規則 SHALL 與 packages/ui 的任務切分結果一致。

#### Scenario: 讀者查得到切分規則

- **WHEN** 自己畫任務頁的讀者在動詞參考文件查 `show --json` 的 `tasks` 怎麼解析
- **THEN** 可見連到 `task-line-shape` 這一節的連結；該節列出三個驗證標記與它們的優先序、兩種冒號的優先序、行內程式碼的例外與行尾 stable ID 註解的處理，並有三種語言的例子表

#### Scenario: 中英兩版都有這一節

- **WHEN** 分別開啟 docs/verb-contract.md 與 docs/verb-contract.zh-TW.md
- **THEN** 兩份都有錨點為 `task-line-shape` 的一節，例子表的列數相同，標記的寫法逐字相同

<!-- @trace
source: task-title-convention
updated: 2026-11-26T09:46:44+08:00
-->

---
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

<!-- @trace
source: spec-list-detail-fields
updated: 2026-11-28T15:40:51+08:00
-->

---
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

<!-- @trace
source: archived-list-why-excerpt
updated: 2026-11-28T16:42:25+08:00
-->

---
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

<!-- @trace
source: archived-list-why-excerpt
updated: 2026-11-28T16:42:25+08:00
-->

---
### Requirement: 文件說明章的殘留發現數、已不在的檔、蓋章時間與 commit 何時出現

動詞參考文件（中英兩版）列出關卡物件欄位的每一處（`show --json` 的欄位表、變更清單與單筆變更回應的欄位表）SHALL 列出 `outstanding`、`stampedAtTime` 與 `missing`，並 SHALL 寫明：`outstanding` 大於 0 代表章是帶 `--accept` 蓋的；`stampedAt` 是日期、`stampedAtTime` 帶時間與時區；`missing` 只在 `show --json --detail` 與單筆變更的回應出現；三個鍵在章沒有對應的記錄時不出現。文件裡關卡物件的範例 SHALL 與實際輸出一致：`stampedAt` SHALL 寫成 `YYYY-MM-DD` 的日期，SHALL NOT 寫成帶時間的值。`commit` 的說明 SHALL 寫明：CLI 只在工單 Scope 聯集的內容和 HEAD 相同時才記下它，所以先蓋章、之後才 commit 的章沒有 `commit`。

Node SDK 文件（中英兩版）說明封存前比對蓋章檔案的那一段 SHALL 寫明：

- 章的 `commit` 出現時，代表那個 commit 上 Scope 聯集的內容等於蓋章時的內容；沒有 `commit` 代表蓋章的內容當時沒有對應的 commit。
- 新增這個規則之前蓋的章，`commit` 是當時 checkout 的 HEAD，不保證含有蓋章的內容；有 `outstanding` 的章一定是照新規則蓋的。要確定時比對 `scope` 的指紋。
- 用 `missing` 確認蓋章時已刪除的檔在正式分支上也不存在。
- 用 `outstanding` 決定帶保留的章算不算通過；用 `stampedAtTime` 判斷兩個關卡的章哪一個比較新。
- 內嵌的宿主自己蓋章時，只在那個 commit 含有蓋章的內容時才在 stdin 的 JSON 給 `headCommit`。
- `change landed` 記下的 commit 是回報的人給的值，引擎不檢查它含有哪些內容；要確定時比對檔案的內容。

中英兩版 SHALL 在結構與事實上對等。

#### Scenario: 整合者照文件判斷帶保留的章

- **WHEN** 整合者讀 Node SDK 文件說明封存前比對的那一段，要在執行前掛鉤裡拒絕帶保留的章
- **THEN** 文件說明讀 `review.outstanding` 與 `verify.outstanding`、大於 0 代表帶 `--accept`，不需要翻正式規格

#### Scenario: 動詞參考文件的範例和實際輸出一致

- **WHEN** 比對動詞參考文件（中英兩版）裡每一個關卡物件的範例與 `speclink show <change> --json --detail` 對同樣資料的實際輸出
- **THEN** 範例的 `stampedAt` 是日期，帶時間的值在 `stampedAtTime`；範例沒有實際輸出不會有的鍵

#### Scenario: 文件說明沒有 commit 的章

- **WHEN** 整合者讀到一個有 `scope`、沒有 `commit` 的章，查閱 Node SDK 文件
- **THEN** 文件說明這代表蓋章時 Scope 聯集的內容和 HEAD 不同，並指引改用 `scope` 的指紋比對

#### Scenario: 中英兩版對等

- **WHEN** 執行文件的中英對照檢查（`node --test scripts/*.test.mjs scripts/*/*.test.mjs`）
- **THEN** 檢查通過，兩版的章節結構與新增的欄位說明一致

<!-- @trace
source: stamp-recorded-facts
updated: 2026-11-30T11:37:36+08:00
-->

---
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

<!-- @trace
source: show-task-counts-and-archived
updated: 2026-11-30T13:17:39+08:00
-->

---
### Requirement: 動詞參考文件說明 status 的必要標示

動詞參考文件（中英兩版）的 `status` 一節與單筆變更回應的欄位表 SHALL 列出文件項目的 `required`，並 SHALL 寫明：它是布林值；文件在 `applyRequires` 裡或是其中某一份的前置時為 `true`；它只由流程定義決定、不隨文件是否已寫而改變；內建的兩個流程裡 design 是 `false`；舊版 Server 不回報時這個鍵不出現。文件裡 `status --json` 的範例 SHALL 與實際輸出一致，含 `required` 與鍵的順序。中英兩版 SHALL 在結構與事實上對等。

#### Scenario: 讀者照文件判斷文件是否必要

- **WHEN** 讀者查動詞參考文件，要知道一個變更沒有寫 design 能不能封存
- **THEN** 文件說明 design 的 `required` 是 `false`，並說明 `required` 的算法

#### Scenario: 範例與實際輸出一致

- **WHEN** 比對動詞參考文件（中英兩版）的 `status --json` 範例與實際輸出
- **THEN** 範例的每份文件都有 `required`，鍵的順序與實際輸出相同

#### Scenario: 中英兩版對等

- **WHEN** 執行文件的中英對照檢查（`node --test scripts/*.test.mjs scripts/*/*.test.mjs`）
- **THEN** 檢查通過

<!-- @trace
source: archive-skill-refusal-and-required-docs
updated: 2026-11-30T14:14:13+08:00
-->

---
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

<!-- @trace
source: before-command-archive-fields
updated: 2026-11-30T15:56:39+08:00
-->

---
### Requirement: 文件說明待決問題數，以及文件的歷史由宿主保存

動詞參考文件（中英兩版）SHALL 在 `list --json --detail` 的欄位表與 `show` 一節寫明 `openQuestions`：它是設計文件第一個 `## Open Questions` 段落裡最上層清單項目的數量；巢狀的子項目、圍欄程式碼區塊與 HTML 註解裡的行不算；引擎不判讀項目的文字，所以寫成清單項目的「無」算 1、寫成一句話的「無」算 0；沒有設計文件、沒有這個段落或 metadata 無法解析時鍵不出現；只回數量，問題的文字從 `show --json` 的 `design` 鍵讀。同一處 SHALL 寫明連到舊版 Server 時清單的這個鍵不出現、指令不失敗，以及 `show` 不必等 Server 升級。

Node SDK 文件（中英兩版）說明「在提交函式記下最後一次寫入」的段落 SHALL 補一句：要回答「誰在什麼時候改了哪份文件、改了什麼」時，在同一個提交函式、同一次交易裡存每一版的內容、`actor`、`command` 與時間；引擎不提供文件的歷史，也不回報規格差異被誰改過。中英兩版 SHALL 在結構與事實上對等。

#### Scenario: 讀者照文件判讀問題數

- **WHEN** 讀者查動詞參考文件，要知道 `openQuestions` 是 0 與這個鍵不出現的差別
- **THEN** 文件說明 0 表示設計文件有 `## Open Questions` 段落而沒有清單項目，鍵不出現表示沒有設計文件、沒有這個段落或 metadata 無法解析

#### Scenario: 整合者照文件自己保存每一版

- **WHEN** 整合者讀 Node SDK 文件，要在自己的畫面顯示一份規格差異被誰改過與前後的內容
- **THEN** 文件說明引擎不提供這份資料，並說明在提交函式存每一版的內容、`actor`、`command` 與時間的做法

#### Scenario: 中英兩版對等

- **WHEN** 執行文件的中英對照檢查（`node --test scripts/*.test.mjs scripts/*/*.test.mjs`）
- **THEN** 檢查通過

<!-- @trace
source: design-open-questions-count
updated: 2026-12-01T13:56:51+08:00
-->

---
### Requirement: 文件說明伺服器掛在路徑前綴底下的用法與限制

使用者文件（中英兩版）SHALL 說明 Server 掛在共用主機名的路徑前綴底下時，用戶端怎麼連線、哪些部分不支援。各份文件的內容：

- Node SDK 文件的 HTTP 入口段落 SHALL 寫明：入口收到的路徑要是 `/api/speclink/v1/…`；宿主可以放在會移除路徑前綴的反向代理後面；給 CLI 與 Speclink Desktop 的網址要帶那個前綴。「不能掛到別的前綴」這一句 SHALL 移除。
- Node SDK 文件的瀏覽器登入段落 SHALL 寫明用戶端讀取登入服務文件的順序：發行者網址帶路徑時先讀 `<發行者網址>/.well-known/openid-configuration`，回 404 才讀 RFC 8414 的位置；發行者網址沒有路徑時先讀 RFC 8414 的位置。
- 設定文件說明憑證的段落 SHALL 寫明憑證以伺服器根區分：同一主機、不同路徑前綴的兩台 Server 各自登入。
- 遠端入門文件 SHALL 各給一個帶路徑前綴的 `speclink link` 網址與 Desktop 新增連線位址的例子，並寫明 Desktop 的位址要填 Server 的位址，不是瀏覽器裡某一頁的網址。
- 動詞參考文件說明事件串流網址的段落 SHALL 把 `{origin}/api/speclink/v1/…` 的寫法改成以伺服器根開頭；完整網址只接受同一個 origin 的規則 SHALL 照舊。
- 部署文件 SHALL 寫明示範用 server 與它的網頁只支援掛在網域根。
- 產品現況的已知缺口 SHALL 新增一項：示範用 server 與它的網頁不能掛在路徑前綴底下，寫明影響誰與目前的替代做法；能力清單裡「HTTP 入口固定掛在 `/api/speclink/v1/` 底下」那一格 SHALL 改成和 SDK 文件一致的說法。

中英兩版 SHALL 在結構與事實上對等。

#### Scenario: 整合者照文件把宿主放在路徑前綴底下

- **WHEN** 整合者讀 Node SDK 文件，要把宿主部署在 `https://host.example.com/team` 而反向代理移除 `/team`
- **THEN** 文件說明入口收到的路徑仍是 `/api/speclink/v1/…`、使用者要用帶 `/team` 的網址連線，並說明發行者網址帶路徑時用戶端先讀哪一個位置；文件裡沒有「不能掛到別的前綴」這一句

#### Scenario: 使用者照文件在前綴底下連線

- **WHEN** 使用者讀遠端入門文件，要連到掛在路徑前綴底下的 Server
- **THEN** 文件有帶前綴的 `speclink link` 網址與 Desktop 新增連線位址的例子，並說明 Desktop 的位址不能填頁面的網址

#### Scenario: 讀者知道示範用 server 的限制

- **WHEN** 讀者查部署文件與產品現況，要把示範用 server 放在共用主機名的路徑前綴底下
- **THEN** 兩份文件都寫明不支援；產品現況的已知缺口寫出影響誰與替代做法

#### Scenario: 中英兩版對等

- **WHEN** 執行文件的中英對照檢查（`node --test scripts/*.test.mjs scripts/*/*.test.mjs`）
- **THEN** 檢查通過

<!-- @trace
source: server-root-path-prefix
updated: 2026-12-07T17:20:41+08:00
-->

---
### Requirement: Node SDK 文件說明兩種角色的技能與工具定義

Node SDK 文件（中英兩版）SHALL 以一張表並排說明兩種角色各用哪一組技能與工具定義：

- 在程式碼旁邊、有 `createEngine` 引擎的 Agent：`engine.skills()` 與 `engine.agentTool()`，動詞交給 `engine.dispatch`；
- Server 端、沒有程式碼的 Agent：`skills.render`（`checkout: false`）與 `agentTool`、`agentToolDescription`，動詞交給 `host.dispatch`。

文件 SHALL 有一個完整範例：以 `createEngine` 連到 Server、取得技能與工具定義、把模型的工具輸入交給 `engine.dispatch`。文件 SHALL 說明：兩個入口的 `invocation` 預設不同；`source` 與 `version` 的意義；SDK 不快取也不安裝技能；技能的內容來自你指定的 Server；Server 比套件新時要更新套件；`exclude` 只影響工具說明、不會禁止動詞。文件 SHALL 列出 `dispatch` 沒有的動詞，並說明 `validate` 查出錯誤時照樣回傳報告、不以 Error 拒絕。

#### Scenario: 整合者選對入口

- **WHEN** Agent 與程式碼在使用者電腦、規格在 Server 的整合者，讀 Node SDK 文件（中英任一版）關於 Agent 的段落
- **THEN** 表格指向 `engine.skills()` 與 `engine.agentTool()`，並說明 `agentTool` 沒有需要 checkout 的動詞

#### Scenario: 範例可以執行

- **WHEN** 整合者照貼完整範例，換上自己的程式碼資料夾、網址與 token
- **THEN** 程式取得技能與工具定義，並執行一個動詞成功

<!-- @trace
source: engine-skills-and-tool-text
updated: 2026-12-26T19:03:29+08:00
-->