---
title: 本手冊的來源
section: 附錄
order: 900
keywords: [來源, 矛盾, 限制, 編纂日期, 規格]
sources: []
generated: 2026-12-04T09:19:15+08:00
---

# 本手冊的來源

## 取材範圍

本手冊全部內容只取材自 `speclink/specs/` 底下的正式規格。README、`docs/` 與原始碼都不是來源。規格沒寫的，手冊就不寫，或在該處標明「規格未載」。每一頁的最後一行列出它取材的能力名稱。

正式規格共 92 個能力。其中 64 個是使用者會操作或看到的東西（畫面、指令、技能、輸出、檔案），已入冊。其餘 28 個是引擎內部（儲存契約、wire 契約、宿主套件與 host 執行期、測試骨架、建置與發布管線、本 repo 自用的發版技能、更新日誌的資料契約、技能原稿的寫法規範、回報給終端機程式的狀態），不入冊：

`client-protocol`、`command-runtime`、`delivery-baseline`、`desktop-release`、`dev-harness`、`host-kit`、`host-runtime`、`node-sdk`、`node-sdk-release`、`phase2-acceptance`、`phase3-acceptance`、`reference-server`、`release-notes`、`release-skill`、`remote-board-order`、`remote-workspace-data`、`server-context-api`、`server-drift-api`、`server-event-stream`、`server-read-api`、`server-verb-api`、`skill-authoring`、`store-abstraction`、`store-port-contract`、`store-port-examples`、`terminal-activity-report`、`ui-copy-vocabulary`、`workspace-session`。

2026-12-04 這次與 2026-12-01 那次、2026-12-01 那次與 2026-11-30 那次、2026-11-30 那次與 2026-11-28 那次相比，能力都沒有增減。2026-11-28 那次與 2026-11-26 那次相比，能力也沒有增減。2026-11-26 這次與 2026-11-24 第二次相比，新增一個能力 `terminal-activity-report`：speclink CLI 在 Herdr 終端機裡執行時，把正在做的變更或討論回報給那個終端機。回報的對象是 Herdr 這個程式，Herdr 的畫面怎麼用這些資料不在這個能力的範圍內；speclink 這一側的輸出、結束碼與速度都不變，所以照下面「只給宿主的程式或 Agent 讀的輸出不入冊」不入冊。要關掉回報，把環境變數 `SPECLINK_TERMINAL_REPORT` 設成 `false`。2026-11-24 第二次與同日第一次相比，能力沒有增減。2026-11-24 第一次與 2026-11-23 那次相比，能力沒有增減。2026-11-23 這次與 2026-11-22 那次相比，能力沒有增減。2026-11-22 這次與 2026-11-21 那次相比，能力也沒有增減。2026-11-19 那次與更早一次相比：舊的儲存層四個能力（`postgres-team-store`、`serverfs-team-store`、`sqlite-team-store`、`teamstore-contract`）已從正式規格移除。新增的五個能力裡，`change-landing` 與 `free-fields` 有使用者會打的指令，各寫成一頁：[分支與落地記錄](landing.md)與[自由欄位](free-fields.md)。`host-kit`、`store-port-contract`、`store-port-examples` 是給「把引擎內嵌進自己系統」的整合者看的契約（宿主套件、三個儲存函式與它們的範例），屬於宿主執行期與儲存契約，不入冊。

`release-notes` 定義的更新日誌，使用者看得到的那一面（桌面 app 的更新日誌）由 `desktop-app` 載明，寫在[自動更新、CLI、技能檔過期與關於頁](desktop-update.md)。`store-abstraction` 規定的變更資料檔讀取順序（先讀 `.meta.yaml`、沒有才讀 `.openspec.yaml`），使用者看得到的那一面由 `spec-dir-migration` 載明，寫在[規格資料夾與舊佈局遷移](spec-folder.md)。`desktop-app` 裡有兩段需求講前端元件怎麼共用（「前端元件庫與資料源解耦」「共用元件唯一來源」），屬於內部結構，沒有任何一頁取材。「看板欄位以清單帶的階段為準」只規定階段從哪裡來，並寫明各畫面的外觀不因它改變，也沒有頁取材。

## 旅程主幹

手冊的章節順序轉寫自兩份驗收劇本規格：

- `phase2-acceptance`：setup 開箱 → 邀請與存取金鑰 → 提案 → 政策 → 完成任務 → 規格投影 → 漂移 → 封存。
- `phase3-acceptance`：PM 無 checkout → RD 有 checkout → 多 server → 多分頁 → 失聯與恢復。

劇本沒有涵蓋的站（基準盤點、討論、審查、驗證、品質關卡合跑、提交、worktree、操作手冊），順序依 `skill-routing` 的入口情境與交棒邊表補齊：基準盤點放在 SDD 工作流最前，操作手冊放在工具技能之末。「開始使用」與「桌面 app」兩章依功能領域排列，沒有對應的劇本；[規格資料夾與舊佈局遷移](spec-folder.md)放在「建立工作區」之後、「認識資料」之前。[分支與落地記錄](landing.md)放在「提交」之後，因為落地是提交與合併之後才回報的；[自由欄位](free-fields.md)放在「工作流政策與設定」之後，與其他工具頁並列。

## 規格內的矛盾

以下是規格之間、或同一規格內新舊說法不一致的地方。內文原則上採 `@trace updated` 時戳較晚的說法；沒有照這個原則寫的，下面會寫明理由。這裡照實記錄，實際行為以產品為準。

> [!NOTE]
> 2026-10-25T21:44:20+08:00 那次封存（spec-dir-path-rewrite）把正式規格裡的 `openspec/` 路徑改成 `speclink/`，順帶替大量需求重新蓋了時戳；2026-10-21T22:05:05+08:00 那次（quality-gate-wording-in-specs）把「品質站」改成「品質關卡」，也是一樣。這兩次只改了路徑與用詞，沒有改到下面任何一條矛盾的字句。所以下面引的時戳雖然是現值，判定「哪一邊較晚」時，看的是這兩次重蓋之前的時戳；會因為重蓋而翻盤的條目，各自寫出重蓋之前的時戳。
>
> 2026-11-10 之後又有幾次封存替下面引用的需求換了時戳：add-pi-cursor-tools（2026-11-10T21:23:31+08:00，內建工具從三個變五個）、desktop-subagent-model-page（2026-11-10T23:06:26+08:00）、remote-skill-delivery（2026-11-13T14:35:20+08:00）與 server-on-port-examples（2026-11-16T23:24:33+08:00）。它們改的是工具清單、設定頁分類、技能來源與儲存的用詞，沒有改到第 2、4、5、8、27 條矛盾的字句，所以這幾條的裁定不變，條目裡寫的仍是那幾次封存之前的時戳。第 3 條與第 30 條的字句有被改到，已經改寫。
>
> 2026-11-21 的 project-whoami-and-denied-state（2026-11-21T17:43:14+08:00）也替第 2、3 條引用的「remote 初始化與連接指令」換了時戳。它加上的是多個 repo 的查驗，Claude／Codex 選集與不建立指令檔的字句都沒有改，所以這兩條的裁定不變。

1. **政策解析層數**：`workflow-config` 的 Purpose 寫「四層解析：環境變數 ＞ .speclink.yaml 舊鍵 ＞ 正典檔 ＞ 內建預設」且舊鍵命中會出警告；同規格的需求「工作流政策的正典歸屬與三層解析順序」（2026-10-25T21:44:20+08:00）改為三層，.speclink.yaml 的同名鍵一律不生效、不出警告。內文採三層。
2. **綁定 checkout 後產生什麼**：`remote-connection`「Remote Workspace bootstrap 跨入口一致性」寫 CLI 的 remote init 與桌面綁定會產生 AGENTS.md／CLAUDE.md 的 Speclink 區塊；`workspace-chooser`「checkout 綁定驗證與 marker 寫入」、`workspace-tools`「built-in tools 權威收斂」（2026-10-08T11:52:22+08:00），以及 `remote-connection` 自己的「remote 初始化與連接指令」，都寫只生成技能檔、並剝除指令檔裡遺留的 SPECLINK 區塊。四段的時戳後來都被沒有改到這些字句的封存重蓋過（路徑重蓋，以及上方附註列的幾次）；重蓋之前，「Remote Workspace bootstrap 跨入口一致性」是 2026-07-24，「checkout 綁定驗證與 marker 寫入」是 2026-10-08T11:52:22+08:00，「remote 初始化與連接指令」是 2026-08-23，只生成技能檔的一方較晚。內文採只生成技能檔。
3. **可選的 AI 工具有幾個**：`remote-connection`「remote 初始化與連接指令」（現為 2026-11-21T17:43:14+08:00，見上方附註；2026-10-25 路徑重蓋之前是 2026-08-23）寫 remote init 要一個 Claude／Codex 的選集，非互動終端只指引 `--tools claude`、`codex` 或 `claude,codex`；同規格「Remote Workspace bootstrap 跨入口一致性」也寫「相同 Claude／Codex 選集」。`workspace-tools`「init 內建 Agent 工具選擇」（2026-11-10T21:23:31+08:00）寫所有 `speclink init`（含遠端專案）都接受 claude、codex、copilot、pi、cursor 五個，`workspace-chooser` 與 `desktop-config` 的勾選框也已是五個。內文採五個，[CLI 連接 remote](cli-remote.md) 以附註指出差異。同族還有一處：`desktop-app`「表單控制項與按鈕以主題化元件呈現」（2026-10-11T21:42:42+08:00）的情境寫初始化對話框的工具多選只有 claude 與 codex 兩個；`desktop-config`「未初始化目錄經確認後自動初始化」（2026-11-10T21:23:31+08:00）寫五個。[認識桌面 app](desktop-overview.md)採五個。
4. **技能檔過期怎麼判**：`desktop-app`「指令檔過期提示」（2026-10-25T21:44:20+08:00）的情境仍以「CLAUDE.md 不存在就提示安裝」「指令檔的 SPECLINK 標記被移除不提示」舉例；`workspace-tools`「技能檔過期探測」（2026-10-08T11:52:22+08:00）以 skills 目錄下的 speclink- 技能檔與版號判定。`desktop-app` 時戳較晚，但它的需求本文只說「執行指令檔過期探測」，不定義判定方式。內文照探測規格寫。
5. **唯讀角色叫什麼**：`server-policy-write`（2026-07-20）、`user-documentation`「帳號、PAT 與 membership 的操作邊界明確」（2026-10-08T10:00:10+08:00）、`desktop-config`「設定頁圖形化讀寫兩層設定」（2026-10-25T21:44:20+08:00）與 `server-web-console`「管理列表以詳情頁與對話框承載檢視與建立」（2026-10-15T10:20:04+08:00）寫 reader；`server-identity`「帳號 browser API 保持憑證祕密邊界」的一條 scenario（2026-07-28）與 `server-verb-api`「task done 消費 touchedFiles 且 evidence 有唯讀端點」（2026-08-25）寫 viewer。內文採 reader。
6. **server 的官方發布物**：`server-release`「Server 交付物內嵌同版本 SPA 資產」（2026-07-25）寫 release binary 與「tag 觸發 server binary 與 Docker image 發布」；同規格「release 產物含 server 與部署文件」（2026-08-14）寫 server binary 不上傳 GitHub Release，官方通路只有 Docker 映像與 npm 套件。內文採後者。
7. **討論結論後的路**：`user-documentation`「討論結論後的轉出與併入分流完整」（2026-07-17）把 `speclink discuss promote` 列為結論後四條路之一；`discuss-skill`「結論後交棒單推 propose 入口」（2026-08-27）與 `skill-routing`「出口交棒由技能結尾承載」的交棒邊表（2026-10-25T21:44:20+08:00）寫結論後只建議 `/speclink-propose --from-discussion`，promote 留給中途轉出。內文採後者。
8. **verify 是不是可呼叫的站**：`user-documentation`「Getting Started 僅使用已驗證入口」（2026-10-08T11:52:22+08:00）的 Codex 情境仍寫入門文件不要求呼叫未安裝的 `$speclink-verify`；`skill-routing`「出口交棒由技能結尾承載」（2026-10-25T21:44:20+08:00）把 verify 列為流程鏈上的技能，`workspace-tools`「update 清除孤兒技能目錄」（2026-10-25T21:44:20+08:00）寫 Codex 拿到 analyze 以外的全部技能。內文採 verify 是可呼叫的站。
9. **討論隨變更封存的條件**：`user-documentation`（2026-07-17）寫最後一個存活變更封存時討論一併封存；`discussion-docs`「討論以 link 動詞併入既有變更」（2026-10-25T21:44:20+08:00）加了前提：討論的結論必須已寫入、記錄沒有 `hold: true`，且判定「無其他變更引用」時壞掉的狀態檔視為仍在引用。內文採有前提的版本。
10. **封存時未結工單的第一個選項叫什麼**：`desktop-app`「封存入口的未結工單三選項」（2026-10-10T15:55:28+08:00）描述為「前往完成蓋章」；同規格「變更與討論詳情頁的宿主為看板」（2026-10-14T13:25:41+08:00）稱同一個按鈕為「去蓋章」。內文以「去蓋章」為按鈕字面。驗證那一組的第一個選項，「封存入口三選項擴及驗證工單」（2026-08-06）寫「前往完成驗證蓋章」，規格沒有別處給出字面，內文照抄。
11. **propose 收尾盤點的母體與做法**：`skill-routing`「出口交棒由技能結尾承載」的交棒邊表 propose 列寫「提案中變更 ≥2 時先盤點執行順序，worktree 政策開啟時分可平行／須依序」；`propose-skill`「收尾盤點提案中變更的執行順序」（2026-09-24T22:20:29+08:00）寫以「作用中變更」為母體、對本次建立的變更判定軟依賴並以 `speclink change depends` 落檔，再判定插隊、以 `speclink plan` 的波次呈現。`skill-routing` 那段的時戳現為 2026-10-25T21:44:20+08:00，重蓋之前是 2026-10-14T21:31:03+08:00，都比 `propose-skill` 晚；但 2026-10-14 那次只改了表中 worktree 兩列，2026-10-25 那次只改了路徑，propose 列的文字都沒動。這一條沒有照較晚者寫。2026-10-27 那次[提案](propose.md)整頁重生，收尾一段仍照 `propose-skill` 寫；[工作流總覽](workflow-overview.md)照 `skill-routing` 的摘要寫，兩頁互相指路。
12. **delta 重疊還算不算阻擋**：`change-plan` 的 Purpose 寫「以宣告依賴與 delta capability 重疊做拓樸修正，算出波次與每個 change 的阻擋清單」；同規格「執行順序的基底與拓樸修正」（2026-09-24T22:20:29+08:00）改為 delta 重疊不推後波次、不構成有向邊、不進阻擋清單，改以同名 requirement 重疊算封存順序，只有 `speclink plan --strict-overlap` 退回舊算法。Purpose 也沒有提到 `speclink change rank`。內文採需求段的說法。
13. **拖排時被拖的卡缺順序鍵要不要整欄補章**：`board-card-order` 的 Purpose 寫「欄內出現缺 rank 的卡時整欄補章」；同規格「欄內存在缺 rank 卡時整欄補章」（2026-10-25T21:44:20+08:00）排除被拖的卡本身：只有它缺鍵時只寫它一檔。內文採需求段的說法。
14. **前置要一次落檔還是逐一落檔**：`ingest-skill`「ingest 收尾重判本變更的軟依賴」（2026-09-24T22:20:29+08:00）要求每個前置各執行一次 `speclink change depends`，並規定這一段與 propose 收尾的同一段逐字一致；`propose-skill`「收尾盤點提案中變更的執行順序」（同一時戳、同一次封存）寫的是一次帶多個前置的指令，也沒有提到被拒時的處置。兩者時戳相同、出自同一次封存，無法依較晚者裁定。[提案](propose.md)照 `propose-skill` 寫，[續作與需求變更](drift-ingest.md)照 `ingest-skill` 寫，提案頁以附註指出差異。
15. **ingest 技能規格管到哪**：`ingest-skill` 的 Purpose 寫只涵蓋 ingest 收尾的依賴判定、來源解析與 artifacts 更新仍由技能本文承載；同規格「ingest 參數可指定要更新的變更」（2026-10-07T20:24:30+08:00）已規定參數怎麼解析，「新需求改到承諾行為時切回 spec-driven」（2026-10-22T16:43:20+08:00）也規定了更新 artifact 之前要先切換產出流程。內文採需求段。
16. **否決替代案的分隔號**：`discuss-skill`「討論記錄的樹慣例與格式不變」與 `improve-skill`「conclude 範例與討論結論條列規則同形」（都是 2026-10-08T16:45:46+08:00）寫「方案——落敗理由」；`desktop-app`「討論結論以欄位標籤呈現」（2026-11-04T09:58:38+08:00）寫 discuss 技能檔的寫法為前後帶空白的「方案 — 理由」，桌面 app 兩種分隔號都認得。內文採後者。
17. **審查關卡什麼時候讀審查規則**：`quality-skill`「兩站時序的編排行為」（2026-10-22T22:36:29+08:00）列審查關卡的準備步驟時，把「讀專案審查規則」排在鎖定範圍之後；`review-skill`「專案審查規則的讀取與套用」寫開審前先讀規則，讀不到就停、不算範圍。`review-skill` 的時戳現為 2026-10-25T21:44:20+08:00（路徑重蓋）；重蓋之前是 2026-10-14T16:37:17+08:00，早於 `quality-skill` 那段當時的 2026-10-14T21:31:03+08:00。`quality-skill` 只管兩站合跑，所以[品質關卡總覽](quality-stations.md)照 `quality-skill` 的順序寫合跑，[審查站](review.md)照 `review-skill` 寫單站。
18. **派不出子代理時怎麼辦**：`quality-skill`「兩站時序的編排行為」（2026-10-22T22:36:29+08:00）寫依兩站既有的「無法派子代理即依序自跑」退路執行，但 `review-skill` 與 `verify-skill` 都沒有這條退路；同一段需求的本文寫「無法同時派出三個子代理」，它的 scenario 寫「執行環境無法派出子代理」。內文照 scenario 寫：派不出子代理時，技能依序自己跑三份檢查。
19. **分析結果卡放在哪**：`desktop-app`「桌面 app 提供動詞操作面」（2026-10-10T15:55:28+08:00）寫結果在詳情頁「狀態」卡之下；同規格「變更詳情頁的標頭與狀態卡」（2026-10-13T23:23:36+08:00）把狀態卡改成左欄「狀態」列，分析結果以一張卡出現在閱讀卡之上。內文採後者。
20. **生命週期階段的顏色**：`desktop-app`「介面狀態語意色分層」（2026-10-21T22:05:05+08:00，用詞重蓋；重蓋之前是 2026-10-12T16:18:33+08:00）與「看板欄與卡片的容器外觀」（2026-10-09T18:18:49+08:00）寫提案中、進行中、已就緒三欄的色相是主色、藍、綠；同規格「討論於看板第 0 欄兩級呈現」（2026-10-25T21:44:20+08:00）寫已轉出細列的階段籤「各對應該階段欄的 teal 濃度」。它講的是階段籤，不是欄的色相。[認識桌面 app](desktop-overview.md)的欄色照「介面狀態語意色分層」寫；[看板與任務](desktop-board.md)的階段籤只寫「對應各自階段欄的配色」，沒有寫 teal 濃度。同族還有一處：「討論詳情頁檢視與轉出變更」（2026-10-25T21:44:20+08:00）寫衍生變更的「已刪除」用警示色加刪除線，但它引用的階段籤矩陣寫危險色；內文只寫刪除線。
21. **已封存討論的「開啟 ▾」有幾項**：`desktop-app`「詳情頁的文件動作」寫從變更詳情頁的來源討論籤開啟一筆已封存的討論時，選單三項齊全；「已封存項目以詳情頁檢視」寫從已封存頁開的已封存討論詳情頁只有「複製內容」。兩段現在都是 2026-10-25T21:44:20+08:00。同一個檔案依入口不同出現不同選單。內文兩者都寫並標明入口。
22. **已封存討論有哪幾份文件**：`desktop-app`「已封存頁含討論節」（2026-10-10T19:39:25+08:00）寫背景、討論過程、結論三份、背景在前；「已封存項目以詳情頁檢視」與「詳情頁的文件樹、閱讀卡與本頁目錄」（都是 2026-10-25T21:44:20+08:00）寫結論、討論過程、背景、衍生變更四份。內文採後者。
23. **選單的「關於 Speclink」去哪**：`desktop-app`「macOS 原生選單」（2026-10-09T21:29:17+08:00）寫在關於頁落地前先進入應用程式設定頁；「關於頁」（2026-10-12T09:12:54+08:00）寫直接開啟關於頁。內文採後者。同一段選單需求的「檢查更新…」仍寫進入「軟體更新卡」，設定現在已有獨立的「更新」頁；內文照選單需求的字面寫。
24. **零專案時能不能點「手冊」**：`desktop-manual-page`「無手冊與 remote 模式的空狀態」寫零分頁時點側欄「手冊」會看到空狀態引導；`desktop-app`「側欄導覽結構」寫零專案時不渲染專案欄、主區是「開啟一個專案開始」，「macOS 原生選單」也規定零專案時「手冊」停用。兩段的時戳現在都是 2026-10-25T21:44:20+08:00（路徑重蓋）；重蓋之前，`desktop-app` 那段是 2026-10-14T16:37:17+08:00，晚於 `desktop-manual-page` 的 2026-09-02。內文採後者。
25. **品質關卡的章是不是只限本地**：`desktop-app`「看板卡片的待手動標示」（2026-08-14）順帶寫「與審查標示的 local-only 行為同構」；同規格「詳情頁的工單分頁」（2026-10-15T09:31:43+08:00）有 remote 變更處於審查中的情境，也規定遠端怎麼取工單。內文採後者，不再寫 remote 卡片不顯示章；「待手動」章在 remote 不出現，仍照它自己的需求寫。
26. **系統匣面板建立失敗的錯誤浮在哪**：`tray-status-menu`「面板樣式」（2026-10-14T23:04:04+08:00）寫在設定頁的「本機設定」簽浮出單行錯誤；`desktop-config`「設定頁圖形化讀寫兩層設定」的應用程式設定分類只有一般、更新、CLI、伺服器、關於，沒有「本機設定」。`desktop-config` 那段的時戳現為 2026-10-25T21:44:20+08:00（路徑重蓋）；重蓋之前是 2026-10-14T16:37:17+08:00，早於 `tray-status-menu`。內文照 `tray-status-menu` 字面寫，並加附註。
27. **checkout 步驟的按鈕字面**：`workspace-chooser`「checkout 綁定驗證與 marker 寫入」把按鈕寫作「開啟 Workspace」；同規格「新增專案的來源分流」（2026-10-09T12:33:58+08:00）規定使用者可見文案不得出現「Workspace」，但沒有給新字面。前者的時戳現為 2026-10-25T21:44:20+08:00（路徑重蓋）；重蓋之前是 2026-10-08T11:52:22+08:00，早於後者。內文只寫「開啟按鈕」，不引字面。
28. **更新日誌的分組標題**：`desktop-app`「更新日誌彈窗」（2026-10-12T09:12:54+08:00）寫每筆「其下依『新功能／修正／改善』分組列點」；同規格「更新日誌依介面語言呈現」（2026-10-15T17:28:24+08:00）寫介面語言是英文時分組標題為 New features、Fixes、Improvements，條目也換成英文。內文採後者：繁中字面照舊，另寫英文介面的呈現。
29. **收尾那個選項叫什麼**：`quality-skill`「兩站時序的編排行為」寫停下時的選項是「進入收尾補蓋」；同規格「蓋章前的預防提醒」寫 CI 附註加在「進入收尾蓋章」選項的說明上。兩段時戳相同（2026-10-22T22:36:29+08:00）、出自同一次封存，而且前者自己也稱它為「收尾補蓋選項」，無法依較晚者裁定。[品質關卡總覽](quality-stations.md)一律寫「進入收尾補蓋」。
30. **技能檔提示的兩顆按鈕叫什麼**：`desktop-app`「技能檔提示承載規格資料夾遷移」（2026-10-24T22:35:52+08:00）把確認框的按鈕寫成「更新」與「略過」；同規格「指令檔過期提示」（2026-11-13T14:35:20+08:00）給的字面是「更新技能檔」「安裝技能檔」與「保留現狀」。後者較晚，而且遷移那段明文規定沿用既有的提示卡與確認框、不另建流程，並說「略過」沿用既有語意，所以它沒有定義新按鈕。[自動更新、CLI、技能檔過期與關於頁](desktop-update.md)照「指令檔過期提示」的字面寫，並加附註。
31. **內建產出流程有幾個**：`workflow-schemas` 的 Purpose 寫「內建 spec-driven 的單一正典載入」；同規格「單一正典載入」與「no-spec-change 內建 schema 的組成」（都是 2026-10-21T23:33:58+08:00）寫內建名稱只有 spec-driven 與 no-spec-change 兩個。Purpose 也沒有提到 `speclink change schema`。內文採需求段。
32. **哪些列算一把刀**：`desktop-app`「討論結論以欄位標籤呈現」（2026-11-04T09:58:38+08:00）寫粗體內以 `cut <編號>`、「刀」或「第 N 刀」起頭；`change-plan`「plan 列出討論結論中尚未轉出的刀」（2026-11-03T15:39:49+08:00）寫 `cut` 加以數字起頭的編號、`第 <編號> 刀`、`刀` 加編號，沒有編號的「刀」開頭不算。桌面那段較晚，但同一段也寫明判定取自引擎、與 change-plan 同一套規則，沒有另立一套，所以這條沒有照「較晚優先」：[規格、討論、已封存與搜尋](desktop-browse.md)照桌面字面寫並指向 plan 頁，[執行順序：plan 與依賴](plan.md)寫有編號的版本。
33. **被擋住的站畫什麼圓點**：`desktop-roadmap`「路線圖依波次排列變更」的內文只列三種圓點（已就緒實心、進行中圓圈、提案中外框），同段的例子卻把被擋住的 add-b 畫成虛線圈。兩者時戳相同（2026-11-04T08:50:07+08:00）。[路線圖](desktop-roadmap.md)照例子寫虛線圈，因為例子比內文具體。
34. **值沒有變的設定寫入要不要同步技能、要不要提醒**：`workflow-config`「worktree 欄位寫入的技能同步與關閉擋下」寫 `set worktree` 寫入成功後就同步技能；「審查規則寫入後的技能檔過期提示」寫遠端專案寫入成功後就依本機技能檔判定要不要提示（兩段都是 2026-10-25T21:44:20+08:00，路徑重蓋）。同規格「流程設定的寫入經命令執行層」（2026-11-11T15:31:28+08:00）寫值沒有變時不重寫設定檔、不同步技能；遠端專案仍送出寫入，但不提示。內文採後者，寫在[工作流政策與設定](policy-config.md)。
35. **worktree 技能從哪裡拿檔案清單**：`worktree-apply-skill`「apply-with-worktree 技能的前置指示」（2026-09-17T15:45:03+08:00）寫讀變更目錄裡的 `.evidence.json`；同規格「worktree 技能的規格檔步驟依 checkout 產生」（2026-11-12T16:54:51+08:00）寫檔案清單取自 `speclink evidence show`。內文採後者。
36. **封存與提交的收尾提醒在哪些專案出現**：`archive-skill`「封存完成後的收尾提交提醒」與 `commit-skill`「先封存子流程的順序提示與收尾提醒」（都是 2026-10-25T21:44:20+08:00，路徑重蓋）寫提交提醒涵蓋所有封存路徑、手冊提醒只看 `speclink/manual/` 存不存在；`archive-skill`「封存前的讀取與 delta 改寫經動詞」與 `commit-skill`「commit 的檔案清單取自 evidence 動詞」（都是 2026-11-12T16:54:51+08:00）寫這些提醒只在規格資料夾位於這個 checkout 時出現。內文採後者：遠端專案沒有這兩條提醒。
37. **baseline 在遠端專案走到哪一步**：`baseline-skill`「盤點前取得 workflow config 並套用 specs 產出規則」（2026-10-25T21:44:20+08:00，路徑重蓋）寫對兩種模式不做差別規定，並把「remote 模式離線或認證失效」列為讀設定失敗的情況；同規格「規格不在 checkout 時先拒絕」（2026-11-12T16:54:51+08:00）寫遠端專案在第一步之前就拒絕。內文採後者。
38. **登入方式有幾種**：`remote-auth` 的 Purpose 寫「PAT 登入與裝置授權登入兩條路徑」；同規格「瀏覽器登入」與「登入方式的探索與選擇」（都是 2026-11-12T10:49:31+08:00）寫三種：瀏覽器登入、裝置登入與存取金鑰。內文採需求段。
39. **遠端專案的品質關卡標示怎麼寫**：`desktop-app`「remote 專案的審查與驗證標示」（2026-11-13T09:30:51+08:00）的本文寫「已蓋章」「已蓋章·其後有變動」，同一段的情境寫「已審查」「已審查·其後有變動」。兩者時戳相同。[桌面連線 server 與 remote 專案](desktop-remote.md)照情境的字面寫，與[桌面上的品質關卡](desktop-quality.md)一致。
40. **章記下的 commit 含不含蓋章的內容**：`desktop-app`「remote 專案的審查與驗證標示」（2026-11-13T09:30:51+08:00）在比對內容指紋時放寬一步，理由寫「章記下的是蓋章當下的 HEAD，被審的內容那時可能還沒有提交」；`review-station`「蓋章記錄程式碼的 commit」與 `verify-station`「驗證蓋章記錄程式碼的 commit」（都是 2026-11-30T11:37:36+08:00）改成只有審查面的內容都和 HEAD 相同時才記 commit。內文採較晚的說法，寫在[品質關卡總覽](quality-stations.md)、[審查站](review.md)與[驗證站](verify.md)。新蓋的章不會再有那種情況，那段放寬只對這項改變之前蓋的章還有作用；[桌面連線 server 與 remote 專案](desktop-remote.md)這次沒有過期、沒有改，它寫的放寬仍然成立。

附註（規格自己宣告的例外，或只是寫法不對稱，不是矛盾）：

- `worktree-overlay`（2026-10-25T21:44:20+08:00，路徑重蓋）讓 `speclink list` 讀到壞掉的政策檔時照常輸出，與 `workflow-config` 的「壞檔即拒絕」不同；規格自述為僅限觀察面的例外。
- `review-station`「審查工單的建立與追加」（2026-10-25T21:44:20+08:00）不論哪一輪都沒有寫碼任務守門（只有蓋章時有）；`verify-station`「驗證工單的建立與追加」有。2026-10-14 新增的兩條路徑檢查需求也反映這個差異。兩站不對稱，各頁照各自規格寫。
- 接受 CRITICAL 時要逐條確認，只有 `review-skill` 有規定；`verify-skill` 沒有，`quality-skill` 也只把確認轉交給審查關卡。各頁照各自規格寫。
- `config-skill` 把確認表的七項都稱為政策項目（含審查規則模式）；`workflow-config` 則說審查規則「不屬政策欄位」。行為不衝突，[工作流政策與設定](policy-config.md)寫成「確認表七項」。
- `config-skill` 的確認表列七項（見上一條），不含 `workflow-config` 在 2026-12-03 新增的第六個政策欄位對話用語（conversation）。規格沒有寫 `/speclink-config` 會不會問對話用語；[工作流政策與設定](policy-config.md)照確認表的字面寫，並指路用 `speclink workflow-config set conversation` 或桌面 app 設定頁的「對話用語」列來改。
- `propose-skill` 把「只動到同一段程式碼」列為要落檔的軟依賴；`ingest-skill` 則規定只動到同一段程式碼不記為前置、改向使用者提出，理由是本變更若已在進行中，等一個還沒開工的變更會卡住它。兩者時機不同（新建的變更一定還沒開工），各頁照各自規格寫。
- `desktop-roadmap` 的 Purpose 與空狀態文字裡的「進行中的變更」泛指還沒封存的變更，包含提案中與已就緒，跟看板的「進行中」欄不是同一個意思。[路線圖](desktop-roadmap.md)內文寫「還沒封存的變更」，畫面文字照抄。
- `desktop-roadmap`「看板頁的路線圖檢視」（2026-11-04T08:50:07+08:00）寫切換分頁、切到別頁再回來都維持上次選的檢視；`desktop-app`「以 speclink 網址開啟詳情頁」（2026-11-04T17:36:39+08:00）寫 `speclink://project` 網址一律切到看板，上次選的是路線圖時也一樣。後者明文宣告這個例外，[路線圖](desktop-roadmap.md)與[用 speclink 網址開啟畫面](desktop-deep-link.md)都照寫。
- `user-documentation`「使用者文件載明本地產物的純文字可攜性」（2026-11-18T10:56:03+08:00）改寫成遠端專案「checkout 裡沒有規格檔」，拿掉原本的「本機只有唯讀投影」；`context-projection` 仍規定本機有唯讀投影。投影是讀取用的快取，不是規格檔，兩句不衝突。[remote 模式總覽](remote-overview.md)兩句都寫。
- `workspace-chooser`「checkout 綁定驗證與 marker 寫入」仍寫按鈕「開啟 Workspace」（見第 27 條），這次新增的情境也沿用這個字面。[桌面連線 server 與 remote 專案](desktop-remote.md)維持只寫「開啟按鈕」。
- `tray-status-menu` 好幾段需求仍寫「macOS 面板」「非 macOS 平台用原生選單」，但「面板樣式」自己宣告這些規定也適用 Windows 面板。
- `workflow-schemas` 規定 spec-driven 的說明文字是「Default OpenSpec workflow - proposal → specs → tasks (design optional)」；`user-documentation` 則規定使用者文件不得宣稱與 OpenSpec 相容。前者是畫面上的字面，[產出流程 schema 管理](schemas.md)照抄；手冊其他地方只寫「可從 OpenSpec 專案單向匯入」。
- 詞彙：`desktop-app` 的需求名與內文仍有舊詞——「歸檔」見於「歸檔清單經衍生快取加速且可重建」與幾段 2026-10-10 改寫過的需求；「workspace」「工作區」見於「看板首訪以 skeleton 佔位」與 `desktop-connections`。原本的「品質站」已在 2026-10-21 改為「品質關卡」，需求名也跟著改（例如「品質關卡蓋章配色與主色分離」）。詳情自 2026-10-10 起改成佔滿主區的頁，需求內文已改稱「詳情頁」。桌面 app 各頁依 `speclink/LANGUAGE.md` 一律用「封存」「詳情頁」「品質關卡」「專案」，引用需求名稱時保留原字。CLI 與 remote 模式的頁沿用規格的「工作區」。2026-11-18 起 `speclink/LANGUAGE.md` 新增「本機專案」「遠端專案」兩個詞條，並把「團隊模式」列為避用詞：這次新寫或改寫的段落用這兩個詞，「團隊模式」已全部換掉；沒有改到的既有段落保留「本地模式」「remote 模式」，頁標題也沒有改，所以同一頁裡可能兩種說法並存。

## 已知限制

- 沒有截圖。畫面文字與按鈕名稱逐字取自規格，實際畫面若不同，以執行中的產品為準。
- drift 技能沒有自己的規格，手冊只寫 `skill-routing` 與 `user-documentation` 載明的入口情境與交棒關係。audit 的規格 `audit-skill` 目前只管獨立模式報告的語言，[安全稽核：/speclink-audit](audit.md) 只寫這部分與 `user-documentation` 載明的定位。apply 只有挑選變更的第一步（plan 守門）有規格，載於 `change-plan`；ingest 只有參數解讀、不改規格變更的產出流程切換，以及收尾的依賴、插隊判定有規格，載於 `ingest-skill`；兩者其餘的內文行為未載。analyze 的技能本身也沒有規格，但 `speclink analyze` 指令的判定規則有 `change-analysis`，寫在[分析：交叉檢查變更的產物](analyze.md)。
- 手冊一律寫新佈局的 `speclink/` 與 `.meta.yaml`。還沒遷移的舊專案，畫面與檔案仍是 `openspec/` 與 `.openspec.yaml`；兩者怎麼對應，見[規格資料夾與舊佈局遷移](spec-folder.md)。
- `tray-status-menu`「系統匣標示存取被拒」寫原生選單的項目標籤「與離線時的寫法相同」，但系統匣規格沒有寫已有 session 的離線專案在原生選單的標籤。[系統匣面板與選單](tray.md)只寫沒有存取權限的字面，沒有寫離線的。還沒點開過（沒有 session）的遠端專案，`remote-resilience`「背景遠端分頁的連線定期檢查」寫明原生選單的項目附「離線」，寫在[失聯與恢復](remote-offline.md)；已有 session 的離線專案仍未載明。
- `server-web-console` 的確認框清單列了「刪除專案」，但 `server-admin` 的管理功能只有專案的建立與改顯示名，沒有需求說刪除專案從哪裡進入。[瀏覽器後台](web-console.md)照規格把它列在確認框清單，沒有另外寫入口。
- 過期判定逐項比較：頁的生成時戳與規格的更新時戳都帶時區時比到秒，同一秒不算；任一邊只有純日期時比到日，同一天也算。每一頁的 `generated` 都寫成帶時區的秒級時戳；較早封存的規格，其更新時戳仍是純日期，封存不會回改。只取材某規格幾段需求的頁，`sources` 用「capability#需求名」錨定到那幾段，別段的封存不會把它標成可能過期；錨定的需求標題改名或移除時，該頁會被標為可能過期並整頁重寫。2026-10-27 那次「品質站蓋章配色與主色分離」改名為「品質關卡蓋章配色與主色分離」，[認識桌面 app](desktop-overview.md)與[桌面上的品質關卡](desktop-quality.md)因此整頁重生、錨定到新名稱。
- 只改路徑或用詞的封存也會把整份規格、或整段需求重新蓋章，讓取材自它的頁被標為可能過期。2026-10-25 那次（spec-dir-path-rewrite）就讓 37 頁同時過期；其中內容沒有受影響的頁重生後內文不變，只換生成時戳，「可能過期」標記就消掉。
- 錨定寫法有一個盲點：某能力新增一段需求時，沒有任何頁錨定到它，過期判定不會亮。2026-10-27 那次 `desktop-app` 新增的「已封存頁的流程成本摘要」與「技能檔提示承載規格資料夾遷移」兩段就是這樣，已分別寫進[規格、討論、已封存與搜尋](desktop-browse.md)與[自動更新、CLI、技能檔過期與關於頁](desktop-update.md)。2026-11-04 這次新增的「以 speclink 網址開啟詳情頁」也一樣；其他頁沒有過期、不能動，所以單獨寫成[用 speclink 網址開啟畫面](desktop-deep-link.md)。2026-11-19 這次新增的「remote 專案的審查與驗證標示」寫進[桌面連線 server 與 remote 專案](desktop-remote.md)。`verb-contract` 新增的「artifact cat 讀取已封存變更的文件」寫進[封存](archive.md)。目前 `desktop-app` 沒有被任何頁錨定的需求，只有上面說的兩段內部結構需求。2026-11-30 這次 `verb-contract` 新增的「show 讀取已封存的變更」與 `host-kit` 新增的「放行封存時附上宿主的欄位」也寫進[封存](archive.md)。2026-11-21 這次，使用者面向能力新增的需求都在有頁以裸名取材的能力裡（`remote-connection`、`remote-auth`、`remote-resilience`、`tray-status-menu`、`workflow-config`），過期判定照常亮起；只以錨定取材的能力裡，只有 `verb-contract` 新增一段「--json 輸出裡既有的 snake_case 欄位是凍結契約」，它只規定給程式讀的輸出，不入冊。
- `skill-authoring` 是技能檔寫法的內部規範，不入冊；只有其中「技能共用的對話語言段落」一段寫進[工作流政策與設定](policy-config.md)，因為它決定 agent 跟你對話用哪種語言、用哪種說法（白話或技術）。同樣的情況還有兩個：`host-kit` 只有四段被引用：「登入方式由宿主宣告」被[CLI 連接 remote](cli-remote.md)與[桌面連線 server 與 remote 專案](desktop-remote.md)引用（它決定不帶旗標時走哪一種登入）；「範圍與能力由宿主的函式決定」被[CLI 連接 remote](cli-remote.md)引用（專案有多個 repo 而沒有指名時，Server 拒絕的訊息怎麼寫）；「宿主保留的自由欄位鍵」被[自由欄位](free-fields.md)引用（連到內嵌了引擎的 Server 時，寫宿主保留的鍵會被拒絕）；「放行封存時附上宿主的欄位」被[封存](archive.md)引用（宿主在封存時替變更記下欄位，變更容不下時封存被拒絕）；`reference-server` 只有「啟動組態 fail closed」一段被[啟動 server](server-start.md)引用（升級時直接換版啟動會被拒）。
- 只給宿主的程式或 Agent 讀的輸出不入冊：清單與單筆變更的詳細輸出、已封存變更的清單、關卡工單的詳細輸出、討論輸出裡轉出的變更清單、內嵌宿主不印路徑行、領域事件，以及掛鉤收到的命令名稱。這些寫在 `verb-contract`、`host-kit` 等規格裡，整合者要看的是 SDK 文件，不是這份手冊。
- `change-landing` 只規定 `speclink in-progress add` 會記下分支；完成第一個任務時自動蓋開工章的那條路會不會也記分支，規格未載，[實作：完成任務](apply.md)與[分支與落地記錄](landing.md)都只寫前者。
- 2026-11-19 重生時找到四條沒有跟上後來變更的需求（遠端專案的 discard、遠端專案的 `plan --strict-overlap`、誤封存討論的救援路徑、已知缺口的清單），當天由變更 fix-stale-spec-claims 改正並封存。原本為它們記的三條矛盾與一條附註已經從上面拿掉，[實作：完成任務](apply.md)、[認識資料：變更、討論與規格](data-layout.md)與[執行順序：plan 與依賴](plan.md)也跟著改成遠端專案可用。
- 只改用詞或清單的封存仍會讓大量頁面過期。2026-11-19 這次有 34 頁被標為可能過期，其中 4 頁的內容沒有受影響，只換生成時戳。這次重生的頁把裸名的 `user-documentation` 改成錨定到實際取材的需求，之後使用者文件規格的其他改動不會再把它們標成過期。
- 2026-11-21 這次有 5 頁被標為可能過期，5 頁都有內容要改，沒有只換時戳的頁。[remote 模式總覽](remote-overview.md)把裸名的 `remote-connection` 改成錨定到實際取材的五段需求。
- 2026-11-22 這次只有[認識資料：變更、討論與規格](data-layout.md)被標為可能過期，內容有要改：補上狀態檔 `schema` 那一行空白時的讀法、遠端專案的開工標記，以及沒有開工欄位的舊狀態檔。這一頁刻意維持裸名的 `change-lifecycle`：它是這個能力唯一用裸名的頁，生命週期新增的需求要靠它亮起可能過期，這次的新需求「change metadata 的 schema 空白時視同沒有設定」就是這樣找到的。同一週 `host-kit` 新增「匯入的取代模式與試跑」、`user-documentation` 新增「SDK 文件說明匯出失敗的位置、鍵的契約、範圍摘要與匯出匯入的耗時」，兩段都只給整合者，沒有頁取材，也沒有頁因此過期。
- 2026-11-23 這次只有[討論：需求還模糊時](discuss.md)與[認識資料：變更、討論與規格](data-layout.md)被標為可能過期，兩頁都以裸名取材 `discussion-docs`。這個能力新增的「討論的 JSON 輸出帶出轉出的變更」只改給程式讀的輸出，人眼輸出不變，照上面「只給宿主的程式或 Agent 讀的輸出不入冊」，兩頁內文不變、只換生成時戳。同一週只以錨定取材的能力也新增了需求：`verb-contract` 的「已封存變更的清單」與「關卡工單的詳細輸出」只規定給程式讀的輸出，不入冊；`host-kit` 的「宿主保留的自由欄位鍵」會讓 CLI 使用者看到拒絕訊息，寫進[自由欄位](free-fields.md)；`host-kit` 的「入口的文件讀取先問執行前掛鉤」是宿主自己的權限政策，手冊也沒有寫宿主的掛鉤拒絕寫入的情況，不入冊。
- 2026-11-24 第一次有 4 頁被標為可能過期，都以裸名取材有新需求的能力。[桌面連線 server 與 remote 專案](desktop-remote.md)補上「繼續本地」開出的分頁會記住這個選擇（`workspace-chooser`）；[失聯與恢復](remote-offline.md)補上背景的遠端分頁也會定時檢查連線並亮琥珀點（`remote-resilience`「背景遠端分頁的連線定期檢查」）；[工作流政策與設定](policy-config.md)補上規格檔的語言怎麼決定，以及 tdd、audit 怎麼改變任務清單的排法（`workflow-config` 新增的兩段需求）。後者規定的是 `speclink instructions` 給 agent 的指示，照上面「只給宿主的程式或 Agent 讀的輸出不入冊」，手冊不寫指示的內容，只寫你看得到的結果：規格用哪種語言寫、任務怎麼排；`/speclink-baseline` 不套用環境變數的例外取自 `baseline-skill`，這一頁因此多一個錨定的來源。[提案：建立變更與產物](propose.md)的來源 `propose-skill` 只改技能判斷規格語言的方式，手冊沒有寫這一段，內文不變、只換生成時戳。同一週 `node-sdk` 新增宿主用的技能產生選項、`desktop-release` 改本機安裝的簽章，兩者都不入冊。
- 2026-11-24 第二次有 3 頁被標為可能過期，都以裸名取材。[工作流政策與設定](policy-config.md)補上需求與情境的名稱怎麼寫（`workflow-config`）：這段規定的也是 `speclink instructions` 給 agent 的指示，手冊同樣只寫你看得到的結果，也就是名稱跟著規格的語言、指向正式規格的名稱照原文。同一個能力新增的「instructions 找不到產出物代號時列出可用的代號」只規定 agent 打錯代號時收到的錯誤，手冊沒有寫 `speclink instructions` 這個指令怎麼用，不入冊。[續作與需求變更：drift 與 ingest](drift-ingest.md)補上 ingest 的摘要會列出改掉的名稱（`ingest-skill`）。[提案：建立變更與產物](propose.md)的來源 `propose-skill` 只改技能怎麼讀指示與 delta 規格，手冊沒有寫這一段，內文不變、只換生成時戳。
- 2026-11-26 這次有 5 頁被標為可能過期。[看板與任務](desktop-board.md)補上卡片的最後更新、詳情頁出身行的就緒日、以人為單位的建立者選單，以及任務列認得日文與英文的驗證標記；`desktop-app` 新增的「看板卡片顯示最後更新」與「變更詳情頁的出身行顯示就緒日」兩段沒有任何頁錨定（上面的錨定盲點），這次逐條檢查新需求時找到，改錨定進這一頁。[認識資料：變更、討論與規格](data-layout.md)靠裸名的 `change-lifecycle` 與 `discussion-docs` 亮起，補上狀態檔的就緒時間與建立者的識別；`discussion-docs` 新增的「討論的清單與單項輸出最後修改時間」只改給程式讀的輸出，桌面卡片怎麼用它寫在看板頁。[平行實作與合回：worktree](worktree.md)補上 `speclink show` 也讀 worktree 副本。[產出流程 schema 管理](schemas.md)補上任務指引的短標題形狀。[討論：需求還模糊時](discuss.md)內容沒有受影響，只換生成時戳。同一批封存在只以錨定取材的能力新增的需求：`verb-contract` 的「清單的詳細輸出與 show 帶說明、階段與時間」「建立者識別的輸出」只規定給程式讀的輸出，`user-documentation` 的「動詞參考文件載明任務行的切分規則」規定的是文件怎麼寫，都不入冊。
- 2026-11-28 這次有 3 頁被標為可能過期，都以裸名取材有新需求的能力，3 頁都有內容要改。[討論：需求還模糊時](discuss.md)補上 `speclink discuss set-cut`：一刀轉出時用了別的名稱，用它把那一刀的名稱改成實際的名稱（`discussion-docs`），以及一刀的粗體可以寫多個名稱、不要為了改名稱重新下結論（`discuss-skill`、`improve-skill`）。[提案：建立變更與產物](propose.md)補上 agent 從討論建立變更之前，先對照結論各刀的名稱（`propose-skill`）。[認識資料：變更、討論與規格](data-layout.md)補一段：每一刀粗體裡的名稱怎麼決定它有沒有轉出，以及 set-cut 不動討論與變更之間的鏈。同一天的封存在不入冊的能力新增的需求：`server-verb-api` 的端點、`node-sdk` 的命令與事件名稱數量，屬於引擎內部；`verb-contract` 的「正式規格清單的詳細輸出」「已封存變更清單的說明那一行」，以及 `client-protocol`、`user-documentation` 對應的段落，只規定給程式讀的輸出與它們的文件，照上面「只給宿主的程式或 Agent 讀的輸出不入冊」不入冊。
- 2026-11-30 這次有 4 頁被標為可能過期，都以裸名取材有新需求的能力，4 頁都有內容要改。[封存](archive.md)補上技能只確認必要的文件、封存被拒絕時逐字引用訊息並照著做、worktree 與批次封存兩段只寫給本機專案（`archive-skill`），以及兩段沒有任何頁錨定的新需求：`speclink show` 讀得到已封存的變更（`verb-contract`），和連到內嵌了引擎的 Server 時宿主在封存時附上的欄位（`host-kit`）。[品質關卡總覽](quality-stations.md)、[審查站](review.md)與[驗證站](verify.md)補上章只在審查面的內容和 HEAD 相同時才記 commit，以及章記下殘留的必修發現數與蓋章時已不在的檔（`review-station`、`verify-station`）；這一點和 `desktop-app` 的較早說法不一致，記為第 40 條。同一天的封存在只以錨定取材、或不入冊的能力新增的需求：`verb-contract` 的「show 帶任務數」「status 標示必要的文件」「已蓋章關卡的殘留發現數、蓋章時間與已不在的檔」只改給程式讀的輸出，人眼輸出不變；`client-protocol`、`server-verb-api`、`node-sdk` 屬於引擎內部；`user-documentation` 的四段規定的是文件怎麼寫，都不入冊。[自由欄位](free-fields.md)這次沒有過期、沒有改，宿主在封存時附上的欄位寫在封存頁。
- 2026-12-01 這次只有[產出流程 schema 管理](schemas.md)被標為可能過期。它以裸名取材 `workflow-schemas`，內容有要改：補上設計範本最後的 Open Questions 段落，以及提案與設計的二級標題照原樣用英文寫的提示。同一次封存在只以錨定取材、或不入冊的能力新增的需求：`verb-contract` 的「show 與清單的詳細輸出帶待決問題數」只改給程式讀的輸出，人眼輸出不變；`client-protocol` 屬於引擎內部；`user-documentation` 的「文件說明待決問題數，以及文件的歷史由宿主保存」只規定動詞參考文件與 SDK 文件。三段都照上面「只給宿主的程式或 Agent 讀的輸出不入冊」不入冊，沒有其他頁因此過期。
- 2026-12-04 這次有 12 頁被標為可能過期，9 頁有內容要改、3 頁只換生成時戳。[工作流政策與設定](policy-config.md)補上第六個政策欄位對話用語（conversation）、讀有效值的 `speclink workflow-config conversation`、各技能依對話用語決定說法，以及移除鍵時收掉多出來的空行（`workflow-config`、`skill-authoring`）。[專案、新增專案與設定頁](desktop-projects.md)補上產出政策卡的「對話用語」列、沒改選無效值時存檔不動那個鍵，以及遠端專案存檔不動 worktree 的值（`desktop-config`）。[規格、討論、已封存與搜尋](desktop-browse.md)補上需求文一句一列、「必須」「不可」「說明」標籤與預設收起的情境：`desktop-app` 新增的「需求區塊的逐句排列與關鍵字顯示」沒有任何頁錨定（上面的錨定盲點），這次逐條檢查新需求時找到，錨定進這一頁。[封存](archive.md)補上四處詢問的建議選項與後果，以及摘要裡從現在起是正式規格的行為；[提案：建立變更與產物](propose.md)與[續作與需求變更：drift 與 ingest](drift-ingest.md)補上收尾摘要多回報的四項；[討論：需求還模糊時](discuss.md)補上白話與技術兩種說法；[基準盤點：既有專案採用 Speclink](baseline.md)與[產出流程 schema 管理](schemas.md)補上需求的寫法指引。只換生成時戳的 3 頁：[帳號、邀請、存取金鑰與 membership](accounts.md)取材的 `server-policy-write` 只把對話用語加進寫入時的值域檢查，這一頁沒有寫值域；[認識桌面 app](desktop-overview.md)與[看板與任務](desktop-board.md)錨定的「桌面 app 呈現 change 與 spec 的清單與內容」只改了需求文與情境的畫法，這兩頁沒有寫到。上次手冊之後改到的 11 份規格裡，`skill-authoring` 不入冊（只引用其中一段，見上面），其餘 10 份都已入冊；這 10 份新增的需求都寫進了上面的頁。
- 規格裡的內部識別符（欄位名、型別名、旗標）不進手冊，改以白話描述效果。

## 編纂日期

2026-12-04

**出處**：本頁為說明頁，不直接取材自單一能力；各頁末行列出自己的出處。
