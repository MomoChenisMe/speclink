# quality-skill Specification

## Purpose

/speclink-quality 技能的內容與行為：技能檔的生成與正典化，以及審查與驗證兩站的時序編排。本 capability 保證技能只承載時序、不重述兩站各自的檢查與蓋章語意——兩站先都跑完檢查而不蓋章，findings 一起回報後每輪暫停，修什麼、何時蓋章由使用者決定。

## Requirements

### Requirement: 品質關卡技能的生成與正典化

`speclink update` SHALL 生成 `/speclink-quality` 技能檔至已啟用工具（claude／codex）的技能目錄，內容以引擎內的正典模板為準（golden 對照涵蓋）。同次更新 SHALL 使生成之 CLAUDE.md／AGENTS.md 的 workflow 行含 quality 入口，並於技能使用清單加入 quality 條目，敘明觸發時機：事前已知 review 與 verify 兩站都要跑時使用；只跑一站直接呼叫該站技能。

#### Scenario: 技能檔生成

- **WHEN** 於已啟用 speclink 的專案執行 `speclink update`
- **THEN** 已啟用工具的技能目錄出現 speclink-quality 技能檔，且內容與 golden 對照一致

#### Scenario: workflow 行與技能清單含 quality 條目

- **WHEN** `speclink update` 完成後讀取生成的 CLAUDE.md
- **THEN** workflow 行含 quality 入口，技能使用清單含 quality 條目與其觸發時機（兩站都跑時使用；單站直接呼叫該站技能）


<!-- @trace
source: quality-skill-canonicalization
updated: 2026-08-07
-->

---
### Requirement: 兩站時序的編排行為

技能 SHALL 只承載兩站時序與子代理的派出時機;例外只有兩類:「蓋章前的預防提醒」要求的第一輪前主分支比對(含它帶來的停頓、rebase 後的 commit 確認與起點重設)與收尾補蓋選項的 CI 附註,以該需求為準;含提交的收尾選項,以「收尾一次做完蓋章、封存與提交」為準,封存與提交照提交技能的步驟執行。技能 SHALL NOT 重述兩站的檢查內容、簡報規則、工單與蓋章語意(由 review/verify 技能正典各自承載)。前提為 change 寫碼任務全數完成(非 `[M]` 任務全數勾選;僅餘 `[M]` 手動測試任務未勾時前提成立,技能於報告點名尚餘手測);寫碼任務未完成時 SHALL 依兩站既有前提行為呈現(拒絕或中途盤點,依該站正典),技能不另設守門。

時序 SHALL 為每輪暫停制:

- 檢查輪:技能 SHALL 先依序完成兩站的準備步驟——審查站的選定 change、守門、查工單、鎖定範圍、讀 artifact 與專案審查規則;驗證站的選定 change、讀狀態、讀 artifact、分流與鎖定範圍——再於同一則訊息派出審查 Standards 軸、審查 Correctness 軸與驗證檢查三個唯讀子代理,三份簡報各依該站正典組成。三者回報後依序完成審查站(呈現、分類、寫入工單)與驗證站(報告、分類、寫入工單)的收尾,兩站皆以「先不蓋章」離場 → 彙整兩站 findings 向使用者報告並停下詢問下一步;SHALL NOT 未經使用者裁示即開始修正。harness 無法同時派出三個子代理時,SHALL 依兩站既有的「無法派子代理即依序自跑」退路執行。
- 彙整報告 SHALL 依站分組、必修與其餘分開,SHALL 保留審查站呈現開頭標明套用規則的那一行,並 SHALL 把修正會動到 artifact(規格、design、tasks)的 finding 單獨標出,讓使用者先決定;其中需要新增任務或改變 Requirement 意圖的 finding,SHALL 逐筆列出要新增的任務與要改的 Requirement。站內規則不寫入工單的嚴重問題(與修正無關、帶證據)SHALL 於此逐字列出。
- 停下時提供的選項 SHALL 至少涵蓋:全修、挑選部分修正、不修就停(兩站工單與凍結快照留存、不蓋章離場);至少有一筆必修 finding 時 SHALL 另提供「修到乾淨」(見「修到乾淨選項」)。因「範圍改變」停下且已有選定的修正落地時,SHALL 另提供「先複驗已修好的部分」:通過兩站驗證門後重跑兩站複驗,造成停下的 finding 照樣留在工單、不視為使用者已接受。使用者先前裁示不修的必修項(工單標為 `(accepted)`)不計入必修,「全修」與「修到乾淨」SHALL NOT 修正它們;使用者要改為修正時,以「挑選部分修正」指名。必修尚未淨空時 SHALL NOT 提供補蓋選項——站內「必修淨空才蓋章」的正典不被繞過。
- 修正輪:使用者裁示的修正統一落地(一律回主線、依專案 TDD 慣例)並通過兩站的修復迴圈驗證門後,以與檢查輪相同的「先準備、同訊息派出」方式重跑 review 複驗與 verify 複驗;每輪兩站複驗完成後 SHALL 再次停下詢問,直到使用者裁示收尾或停止;使用者選了「修到乾淨」時,停下的時機依「修到乾淨選項」。裁示的修正需要新增任務或改變 Requirement 意圖時,SHALL 依兩站驗證門於同一次執行內完成,SHALL NOT 因此結束整個執行。
- 乾淨輪:兩站皆零 findings,或必修淨空且該輪零新修正時,SHALL 同樣停下報告兩站皆綠,由使用者決定是否進入收尾補蓋;SHALL NOT 自動補蓋。
- 收尾:使用者裁示補蓋後,review 章與 verify 章接連補蓋;補蓋時技能 SHALL 向兩站明示本次為收尾補蓋呼叫——兩站據此關閉其禁蓋例外;未宣告即補蓋不合本規格。票內仍留有使用者裁示不修的必修級 findings 時,該站之章為帶保留章——技能 SHALL 於補蓋選項中預先載明,並以停下時的使用者裁示為明示授權;SHALL NOT 未經明示逕自蓋保留章。使用者於「進入收尾補蓋」或「挑選部分修正」留下的必修項含 CRITICAL 級時,技能 SHALL 於停下處逐條列出這些 CRITICAL 的原文並取得使用者明確確認一次,之後呼叫審查站時 SHALL 明示「CRITICAL 已逐條確認」——審查站據此不再詢問(見 review-skill「quality 時序轉交的 CRITICAL 確認」)。僅 SUGGESTION 級殘留 SHALL NOT 構成保留——該站收尾補蓋落乾淨章,無需保留授權。兩章 SHALL 接連落、中間零編輯,使兩章至封存皆不出現「其後有變動」狀態。使用者選擇只補蓋時,封存 SHALL 以建議形式提出、由使用者執行;使用者選擇含提交的收尾選項時,蓋章之後的步驟依「收尾一次做完蓋章、封存與提交」;change 尚餘 `[M]` 任務未勾時,封存建議 SHALL 提醒手動測試完成並勾選後才可封存。

#### Scenario: 完整兩站時序

- **WHEN** 使用者對寫碼任務全數完成的 change 要求兩站都跑(或執行 /speclink-quality)
- **THEN** 技能先完成兩站的準備步驟,於同一則訊息派出三個子代理,回報後依序寫入審查工單與驗證工單並皆先不蓋章,彙整兩站 findings 停下待裁示;裁示的修正統一落地後兩站複驗、每輪複驗完成再停;必修淨空且零新修正的輪停下報告兩站皆綠,使用者裁示後以明示的收尾補蓋呼叫讓兩章接連補蓋,且到封存皆維持已完成狀態、無「其後有變動」

#### Scenario: 檢查輪後暫停等待裁示

- **WHEN** 兩站檢查完成且合計揪出至少一筆 finding
- **THEN** 技能彙整兩站 findings 停下詢問(全修/挑選部分修正/不修就停),使用者裁示前不落任何修正編輯

#### Scenario: 複驗引出新修正時延後補蓋

- **WHEN** 統一修正後某站複驗仍揪出必修
- **THEN** 此時兩章皆尚未蓋下;技能停下回報並待使用者裁示,裁示的修正落地後重跑兩站複驗,迴圈至一輪完整複驗零新修正且使用者裁示補蓋,才接連補蓋兩章,全程不出現已蓋章又被後續修正打黃的狀態

#### Scenario: 乾淨輪停下由使用者決定補蓋

- **WHEN** 某輪兩站皆零 findings,或必修淨空且該輪零新修正
- **THEN** 技能報告兩站皆綠並停下;使用者裁示後才以明示的收尾補蓋呼叫接連補蓋兩章、中間零編輯,使用者未裁示前不蓋任何章

#### Scenario: 僅 SUGGESTION 殘留的收尾補蓋落乾淨章

- **WHEN** 使用者裁示補蓋時某站票內僅殘留 SUGGESTION 級 findings、無使用者裁示不修的必修
- **THEN** 該站之章為乾淨章(無該站的 --accept),補蓋選項無需載明保留

#### Scenario: 使用者選擇不修就停

- **WHEN** 檢查輪或複驗輪停下時使用者選擇不修就停
- **THEN** 技能以兩站「先不蓋章」出口離場收尾,工單與凍結快照留存,不蓋任何章、不自行封存

#### Scenario: 事後變卦加跑第二站

- **WHEN** 一站已蓋章後使用者才要求加跑另一站
- **THEN** 技能 SHALL NOT 重做已蓋章的站,照跑新站;新站各輪零碼改動時前章維持有效、封存照行;新站的修正落地時前章即失效,封存的章失效守門拒絕至前章之站重跑補章(見 change-lifecycle「封存的章失效守門」)——重跑即「蓋章後再修碼」的代價,兩站已知都要跑時走本技能的雙章保留時序即可避免

#### Scenario: 單站請求不經編排

- **WHEN** 使用者只要求跑單一品質關卡
- **THEN** 直接呼叫該站技能,quality 不啟動,該站維持修完即蓋章的預設行為與既有的子代理派法(審查站兩軸同派、驗證站一個子代理)

#### Scenario: 前提未完成時依站內前提行為呈現

- **WHEN** change 尚有未完成寫碼任務即啟動兩站時序
- **THEN** 依兩站既有前提行為呈現(review 站拒絕並停止;verify 站以中途盤點報告收場),quality 不另設守門、不吞錯

#### Scenario: 僅餘手動任務時兩站照跑

- **WHEN** 對寫碼任務全勾、僅餘 `[M]` 任務未勾的 change 執行 /speclink-quality
- **THEN** 兩站時序照常啟動,報告點名尚餘的手動測試任務;收尾補蓋照常可行,封存建議提醒手測完成後才可封存

#### Scenario: 三個子代理同一則訊息派出

- **WHEN** 檢查輪或修正輪的兩站準備步驟都完成,且兩站的鎖定範圍皆為 resolved
- **THEN** 技能於同一則訊息派出審查 Standards 軸、審查 Correctness 軸與驗證檢查三個子代理,SHALL NOT 等審查站寫完工單才派驗證站;三者回報後工單仍先寫審查、再寫驗證

#### Scenario: harness 無法同時派出時依序自跑

- **WHEN** 執行環境無法派出子代理
- **THEN** 技能依兩站既有退路依序自行執行三份檢查並各自分開報告,其餘時序(先不蓋章、彙整後停下)不變

#### Scenario: 停下時標出會動到 artifact 的 finding

- **WHEN** 某輪 findings 中有一筆的修正需改規格的 Scenario 文字
- **THEN** 彙整報告把該筆單獨列為「會動到 artifact」,與只改程式碼的 finding 分開呈現,再提供停下選項

#### Scenario: 全修含需要新增任務的 finding 時接著做完

- **WHEN** 某輪停下時有一筆 WARNING 需要新增一項寫碼任務,彙整報告已列出該任務,使用者選擇全修
- **THEN** 技能更新文件、做完新任務、通過驗證門、重跑兩站複驗,然後照舊停下詢問;使用者全程不需要執行 /speclink-ingest 或 /speclink-apply

#### Scenario: 範圍改變停下後先複驗已修好的部分

- **WHEN** 使用者對兩筆必修選擇全修,其中一筆需要 `[M]` 手動任務,另一筆已修好,技能以「範圍改變」回到停頓處,使用者選擇「先複驗已修好的部分」
- **THEN** 技能通過驗證門後重跑兩站複驗;已修好的那筆判為已解,需要手動任務的那筆仍在工單上、沒有標為已接受,該 `[M]` 任務保持未勾,然後再次停下

#### Scenario: 留下 CRITICAL 時於停頓處逐條確認並轉交

- **WHEN** 使用者選擇「進入收尾補蓋」,而審查工單仍留有一筆使用者裁示不修的 CRITICAL finding
- **THEN** 技能先逐條列出該 CRITICAL 原文並取得使用者明確確認一次;補蓋呼叫審查站時明示「CRITICAL 已逐條確認」,審查站以帶保留章蓋下且不再詢問


<!-- @trace
source: workflow-stage-chaining
updated: 2026-12-24T15:59:47+08:00
-->

---
### Requirement: 中斷後接續

session 於品質關卡的修正途中被關閉時,使用者 SHALL 能以再次執行 /speclink-quality 接續:兩站工單在變更資料夾、鎖定快照在 host 本機的 `.speclink/review-scopes/<change>/`,兩站的鎖定範圍看到工單仍有必修項目時即判為 validation,關閉前落地的修正都在驗證 patch 內。接續時技能 SHALL 另守三條:

- 派出子代理之前 SHALL 先通過兩站的修復迴圈驗證門——前一個 session 的測試狀態未知。
- 某站的鎖定範圍為 validation 且驗證 patch 無任何檔案、該站末輪仍有必修項目時,技能 SHALL 先列出變更資料夾內未提交與未追蹤的檔案(兩站工單不計)——驗證 patch 不含規格目錄,只改 artifact 的修正只能從簡報判定,而 git 分不出這些修改發生在上一輪之前或之後。沒有列出任何檔案時,該站本輪 SHALL NOT 派出子代理、SHALL NOT 寫入新輪;兩站皆如此時技能 SHALL 直接回到停下詢問,以末輪 findings 讓使用者裁示——照常記一輪會被判「沒有進展」而以 failed 結束。有列出檔案時,技能 SHALL 把清單交給使用者,詢問前一個 session 是否以修改這些 artifact 修正 findings:回答是,該站本輪照常派出複驗子代理,簡報 SHALL 附上改過的段落原文;回答否,依「沒有列出任何檔案」處理。
- 技能 SHALL 提醒使用者:關閉後、接續前不得 commit 修正——驗證 patch 以內容移動與 dirty 判定收錄修正,提交後未被快照收錄的新檔會離開驗證面。

使用者前一輪的修／不修裁示不保存;接續後的停下詢問 SHALL 只列仍未解的 findings 讓使用者再裁示一次。

#### Scenario: 關閉後重跑即接續複驗

- **WHEN** 第 1 輪有三筆必修,使用者修好其中兩筆後 session 被關閉,新 session 執行 /speclink-quality
- **THEN** 技能先跑驗證門,兩站以 validation 鎖定含兩筆修正的驗證 patch,子代理判定兩筆已解、一筆未解,停下詢問時只列那一筆

#### Scenario: 複驗差異為空的站不記一輪

- **WHEN** session 在任何修正落地前被關閉,新 session 執行 /speclink-quality,兩站的驗證 patch 皆無檔案,變更資料夾也沒有未提交或未追蹤的檔案
- **THEN** 技能不派子代理、兩站工單皆不新增輪次,直接以末輪 findings 停下詢問,工單位元級不變

#### Scenario: 只改 artifact 的修正於接續後照常複驗

- **WHEN** 第 1 輪的必修項以修改 delta spec 字面修正後 session 被關閉,新 session 執行 /speclink-quality,兩站的驗證 patch 皆無檔案,但變更資料夾的 delta spec 有未提交的修改
- **THEN** 技能列出該 delta spec 並詢問使用者;使用者確認這是前一個 session 的修正後,技能照常派出三個子代理,簡報附上改過的段落原文,兩站各寫入一輪

#### Scenario: 未提交的 artifact 不屬於修正時不記一輪

- **WHEN** 接續時兩站的驗證 patch 皆無檔案,變更資料夾只有 apply 期間留下、未提交的 tasks.md 勾選,使用者回答前一個 session 沒有修改 artifact
- **THEN** 技能不派子代理、兩站工單皆不新增輪次,直接以末輪 findings 停下詢問

#### Scenario: 只有一站的差異為空

- **WHEN** 接續時審查站的驗證 patch 有檔案、驗證站的驗證 patch 無檔案且驗證工單末輪仍有必修,變更資料夾也沒有未提交或未追蹤的檔案
- **THEN** 技能只派審查站的兩個子代理並寫入審查工單,驗證工單不新增輪次,彙整報告註明驗證站本輪無修正可判

<!-- @trace
source: quality-gate-speedup
updated: 2026-10-14T21:31:03+08:00
-->

---
### Requirement: 蓋章前的預防提醒

quality 技能 SHALL 在兩條會讓章失效的情境上，於事前提醒使用者：

- **跑關卡前比對主分支**：準備兩道關卡、凍結第一輪範圍之前，若目前分支不是 repo 的主分支（例如功能分支），技能 SHALL 以 git 找出主分支在分岔點之後改過的檔案，並與本分支自分岔點以來改過的檔案取交集。交集不為空時，技能 SHALL 停下來列出這些檔案，說明之後再 rebase 會讓章失效、重蓋要從首輪重跑兩道關卡，並建議先 commit 本變更的檔（含新檔）再 rebase（或合併）主分支，等使用者回答後才繼續。使用者 rebase 或合併之後，技能 SHALL 先確認本變更的檔（含新檔）都已 commit——沒 commit 的檔會被記成開工前就有的修改，讓第一輪範圍停下——仍有未 commit 的檔時請使用者 commit，或經使用者同意代為 commit；再以 `speclink review prepare --base <新的分岔點>` 把兩站的起點移到新的分岔點，否則第一輪會把主分支的修改算成本變更的；這個指令失敗時 SHALL 回報錯誤，排除原因後在任何關卡開跑前重跑。交集為空、目前就在主分支上、或找不到主分支時，SHALL 直接繼續，不停頓。
- **worktree 內不停下**：目前分支是 linked worktree 的 `speclink/<change名>`、且交集不為空時，技能 SHALL 只列出這些檔案，用一句話說明之後 rebase 為什麼不會白費這次的章，然後直接繼續，SHALL NOT 停下詢問。理由是 worktree-merge 技能合併時會核對這些檔，規格資料夾在不在這個 checkout 都一樣。上一項的停頓與後續處理只適用於其他分支。
- **收尾蓋章前提醒 CI**：每輪停下來詢問時，若 repo 有 CI 設定（例如 `.github/workflows/` 下有工作流程檔），「進入收尾蓋章」選項的說明 SHALL 附註「建議先 commit 並 push，再確認該 commit 的 CI 已在所有平台通過——蓋章後為了 CI 再修會讓章失效」；技能 SHALL NOT 為此新增問題，也 SHALL NOT 自動 push 或查詢 CI 狀態。

技能 SHALL NOT 自動執行 rebase、合併或 push。

#### Scenario: 主分支改過本變更的檔時先停下

- **WHEN** 在功能分支上對變更執行 `/speclink-quality`，主分支在分岔點之後改過 `crates/engine/speclink-core/src/util.rs`，而本分支也改過這個檔
- **THEN** 技能在凍結第一輪範圍之前停下，列出 `crates/engine/speclink-core/src/util.rs`，建議先 rebase 主分支並說明原因；使用者回答前沒有任何工單或範圍被建立

#### Scenario: 使用者 rebase 後先確認 commit 再重設起點

- **WHEN** 技能停下建議 rebase 後，使用者 rebase 了主分支，而本變更還有一個新檔沒 commit
- **THEN** 技能先請使用者 commit 這個檔（或經使用者同意代為 commit），再以 `speclink review prepare --base <新的分岔點>` 移動兩站的起點，之後才凍結第一輪範圍

#### Scenario: 沒有交集時直接開始

- **WHEN** 在功能分支上執行 `/speclink-quality`，主分支在分岔點之後只改過本分支沒碰的檔
- **THEN** 技能不停頓，直接凍結第一輪範圍並送出檢查

#### Scenario: 在主分支上不比對

- **WHEN** 目前就在主分支上執行 `/speclink-quality`
- **THEN** 技能不做分支比對，直接凍結第一輪範圍

#### Scenario: 有 CI 設定時收尾選項附註

- **WHEN** repo 有 `.github/workflows/ci.yml`，某一輪兩道關卡的必修 finding 皆為零，技能停下來詢問
- **THEN** 「進入收尾蓋章」選項的說明附註先確認 CI 已在所有平台通過的建議，選項數量與沒有 CI 設定時相同

#### Scenario: 沒有 CI 設定時不附註

- **WHEN** repo 沒有任何 CI 設定檔，某一輪兩道關卡的必修 finding 皆為零，技能停下來詢問
- **THEN** 「進入收尾蓋章」選項的說明沒有 CI 附註

#### Scenario: worktree 內有交集時不停下

- **WHEN** 在 linked worktree 的 `speclink/demo` 分支執行 `/speclink-quality`，主分支在分岔點之後也改過 `src/app.rs`
- **THEN** 技能列出 `src/app.rs`、說明之後 rebase 不會白費這次的章，沒有詢問使用者，直接凍結第一輪範圍

#### Scenario: 兩種專案的理由相同

- **WHEN** 分別檢視為本機規格專案與連到遠端的專案產生的 quality 技能
- **THEN** 兩者都說明 worktree-merge 技能合併時會核對這些檔，都不含「封存不比對檔案內容」的說法


<!-- @trace
source: remote-stale-stamp-guard
updated: 2026-12-26T15:33:29+08:00
-->

---
### Requirement: 三個子代理各帶自己站的子代理模型

技能同一則訊息派出的三個子代理 SHALL 各依自己站的子代理模型設定帶模型：審查站的 Standards 與 Correctness 兩個子代理依 subagentModel.review.<工具名稱>，驗證站的檢查子代理依 subagentModel.verify.<工具名稱>；有值才帶、沒值不帶，取值與例外處理依兩站各自的規則。技能 SHALL NOT 另設 quality 專屬的子代理模型。

三個子代理中任一個因模型名稱被工具拒絕時，技能 SHALL 結束本輪而不記錄任何一站：原文回報工具的錯誤並指出要改的 subagent_model 鍵路徑，SHALL NOT 執行任一站的 add-round、SHALL NOT 蓋章，其他子代理的回報 SHALL NOT 寫入工單——維持「一輪兩站都檢查或都不檢查」。工具的子代理呼叫沒有模型參數、或工具不能派子代理時，兩站照各自的規則沿用主對話的模型或在主對話裡跑，本輪照常進行。

每輪停下時的合併摘要 SHALL 保留兩站各自的子代理模型行（審查站的那一行接在規則行之後）。

#### Scenario: 兩站各帶自己的模型

- **WHEN** config 的 subagent_model.review.claude 為 opus、subagent_model.verify.claude 為 sonnet，在 Claude Code 執行 speclink-quality
- **THEN** 同一則訊息派出的三個子代理中，審查的兩個帶 opus、驗證的一個帶 sonnet；停下時的合併摘要含兩站各自的子代理模型行

#### Scenario: 只有審查站有設定

- **WHEN** config 的 subagent_model 只有 review 的 codex: gpt-6.1-sol，在已開放 spawn_agent 模型欄位的 Codex 執行 speclink-quality
- **THEN** 審查的兩個子代理帶 gpt-6.1-sol，驗證的子代理不帶模型參數；驗證站的子代理模型行寫明沿用主對話

#### Scenario: 任一子代理的模型名稱被拒時本輪不記錄

- **WHEN** config 的 subagent_model.verify.claude 為 sonet（拼錯）、subagent_model.review.claude 為 opus，在 Claude Code 執行 speclink-quality，Agent 工具拒絕 sonet
- **THEN** 技能原文回報工具的錯誤並指出 subagent_model.verify.claude，然後停止；審查與驗證兩張工單都沒有新增一輪，也沒有蓋章

<!-- @trace
source: station-subagent-model
updated: 2026-11-10T15:30:10+08:00
-->

---
### Requirement: 修到乾淨選項

使用者在停頓處選擇「修到乾淨」後,技能 SHALL 自動重複修正與兩站複驗,直到兩站的必修項都清空,再停下由使用者決定收尾。

選項的提供與說明:

- SHALL 只在該輪至少有一筆必修 finding 時提供;使用者先前裁示不修的必修項不算。
- 選項說明 SHALL 寫明:後續每一輪都視同選擇「全修」,包含需要新增任務或改變 Requirement 意圖的修正。

執行中:

- 每一輪 SHALL 通過兩站的驗證門才進下一輪。
- 每一輪結束 SHALL 報告一段摘要:第幾輪、修了哪些 finding、剩下幾筆必修、改了哪些文件段落與新增哪些任務;SHALL NOT 在輪與輪之間詢問。
- SHALL NOT 自動蓋章、封存、提交或推送。

遇到下列任一情況,技能 SHALL 停在一般的停頓處並說明原因;情況出自驗證門時,先做完驗證門要求先完成的部分:

- 兩站的必修項都清空;
- 修正有兩種以上的做法要使用者決定;
- 修正需要 `[M]` 手動任務;
- 寫回文件或切換 schema 被拒,或 validate 修正後仍不通過;
- 建置或受影響的測試修過仍不通過;
- 任一站因與修正無關的嚴重問題而結束(該問題不在工單上,SHALL 逐字列出);
- 任一站仍有必修項,且沒有比上一輪少;
- 有最高嚴重度的 finding 無法修正。

#### Scenario: 兩輪後乾淨並停下

- **WHEN** 第 1 輪有三筆必修,使用者選擇「修到乾淨」,第 2 輪剩一筆必修,第 3 輪兩站都沒有必修
- **THEN** 技能在第 2 輪結束時只報告摘要並繼續修正,在第 3 輪結束時停下,報告兩站皆綠並提供收尾補蓋選項;此時沒有任何章

#### Scenario: 必修沒有變少時停下

- **WHEN** 使用者選擇「修到乾淨」,審查站第 2 輪的必修數與第 1 輪相同
- **THEN** 技能不再自動開始下一輪,停下列出仍未解的 finding,由使用者決定下一步

#### Scenario: 需要選方向時停下

- **WHEN** 「修到乾淨」進行中,某筆 finding 可以改程式碼或改 Requirement
- **THEN** 技能保留已完成的修正並停下,說明兩種做法與建議

#### Scenario: 先前決定不修的必修不影響修到乾淨

- **WHEN** 第 1 輪使用者只挑了兩筆必修中的一筆修正,第 2 輪出現一筆修正造成的新必修,使用者選擇「修到乾淨」
- **THEN** 技能只修新的必修,不動使用者決定不修的那筆;新的必修解決後即停下並提供帶保留的收尾補蓋

#### Scenario: 發現與修正無關的嚴重問題時停下

- **WHEN** 「修到乾淨」進行中,必修由五筆降到一筆,同一輪複驗發現有證據的資料遺失問題,且與修正無關
- **THEN** 技能停下並逐字列出該問題,不自動開始下一輪

#### Scenario: 只有 SUGGESTION 時不提供

- **WHEN** 某一輪兩站只有 SUGGESTION 級 finding
- **THEN** 停頓處沒有「修到乾淨」選項,仍有全修、挑選部分修正、不修就停與進入收尾補蓋

#### Scenario: 沒選時維持每輪停下

- **WHEN** 使用者在第 1 輪選擇「全修」
- **THEN** 第 2 輪複驗完成後技能照舊停下詢問

##### Example: 停頓處的選項

| 該輪結果 | 全修 | 修到乾淨 | 挑選部分修正 | 先複驗已修好的部分 | 不修就停 | 進入收尾補蓋 |
| --- | --- | --- | --- | --- | --- | --- |
| 有必修 | 有 | 有 | 有 | 無 | 有 | 無 |
| 有必修,且因範圍改變停下、已有修正落地 | 有 | 有 | 有 | 有 | 有 | 無 |
| 只有 SUGGESTION | 有 | 無 | 有 | 無 | 有 | 有 |
| 沒有 finding | 無 | 無 | 無 | 無 | 有 | 有 |

<!-- @trace
source: quality-uninterrupted-loop
updated: 2026-12-23T22:44:32+08:00
-->

---
### Requirement: 收尾一次做完蓋章、封存與提交

兩站必修皆已清空的停頓處,技能 SHALL 提供一個選項,讓使用者以一次回答做完蓋章、封存與提交。

提供哪個選項依下表:

| 位置 | 未勾的 `[M]` 任務 | 封存前檢查有需要使用者決定的提示 | 收尾選項 |
| --- | --- | --- | --- |
| 主 checkout | 無 | 無 | 「蓋章＋封存＋提交」與「只蓋章」 |
| 主 checkout | 無 | 有 | 「只蓋章」 |
| 主 checkout | 有 | 不論 | 「只蓋章」 |
| linked worktree | 無 | 不檢查 | 「蓋章＋提交」與「只蓋章」 |
| linked worktree | 有 | 不檢查 | 「只蓋章」 |

下列情況不適用上表,技能 SHALL 只提供「只蓋章」:

- 沒有程式碼的 git checkout。
- 收尾之後不會有檔案要提交,例如規格在 Server、程式碼已經提交。
- linked worktree 的分支不是 `speclink/<change-name>`。

選項比詢問工具能放的多時,技能 SHALL 把放不下的選項改寫在問題的文字裡,由使用者直接輸入:先改寫「挑選部分修正」,仍放不下再改寫「不修就停」。含提交的選項與「只蓋章」SHALL NOT 因此省略。

詢問之前:

- 主 checkout SHALL 先執行提交技能「先封存再一起提交」子流程的三項檢查:未完成任務、規格差異完整度、封存順序。
- 只提供「只蓋章」時,SHALL 用一句話說明原因。
- 提供含提交的選項時,SHALL 先以可見文字輸出完整的提交清單與提交訊息;清單 SHALL 逐檔列出,並包含蓋章與封存會造成的檔案異動。
- 未提交的檔案在任一張工單任一輪的檢查範圍內,或由這次的修正改動時,SHALL 列為這個變更的檔案,即使任務證據沒有記錄它。
- repo 有 CI 設定時,「蓋章前的預防提醒」的 CI 附註 SHALL 同樣出現在含提交的選項。
- 工單仍留有使用者裁示不修的必修項時,選項 SHALL 寫明該站之章帶保留。

使用者選擇含提交的選項之後:

1. 接連補蓋兩章。
2. 主 checkout 依提交技能的先封存子流程封存;linked worktree 略過這一步。
3. 以實際的未提交檔案對照先前輸出的清單:相同就直接提交;檔案不同時,SHALL 輸出更新後的清單與訊息並重新確認。提交 SHALL 沿用先前輸出的訊息;只有檔案不同使訊息不正確時,SHALL 改寫訊息並一起重新確認。同一份內容 SHALL NOT 確認兩次。
4. 提交 SHALL 只含清單上的檔案;先前已暫存的其他檔案 SHALL NOT 被一起提交。
5. 技能 SHALL NOT 推送,並在結尾說明尚未推送。

任一步失敗時,技能 SHALL 停下並原文回報,SHALL NOT 執行後面的步驟,SHALL NOT 復原已完成的步驟。

#### Scenario: 主 checkout 一次做完

- **WHEN** 主 checkout 上兩站必修皆已清空、沒有未勾的 `[M]` 任務、封存前三項檢查都沒有提示,使用者看過清單與訊息後選擇「蓋章＋封存＋提交」
- **THEN** 技能接連補蓋兩章、封存變更、提交清單上的檔案,過程中沒有再詢問;結尾顯示提交編號並說明尚未推送

#### Scenario: 有手動任務未勾時只提供蓋章

- **WHEN** 兩站必修皆已清空,變更還有一項 `[M]` 任務未勾
- **THEN** 收尾選項只有「只蓋章」,說明點名該項手動任務

#### Scenario: 封存順序有提示時只提供蓋章

- **WHEN** 主 checkout 上目標變更在 plan 的 archiveAfter 為 ["add-a"]
- **THEN** 收尾選項只有「只蓋章」,說明寫明建議先封存 add-a

#### Scenario: worktree 內蓋章並提交

- **WHEN** 在 linked worktree 內兩站必修皆已清空、沒有未勾的 `[M]` 任務,使用者選擇「蓋章＋提交」
- **THEN** 技能補蓋兩章並提交清單上的檔案,不執行封存,結尾建議 /speclink-worktree-merge

#### Scenario: 實際檔案與清單不同時重新確認

- **WHEN** 使用者選擇「蓋章＋封存＋提交」,封存後未提交的檔案比先前輸出的清單多出一個檔案
- **THEN** 技能輸出更新後的清單與訊息並重新確認,使用者回答前沒有提交

#### Scenario: 封存被拒時不提交

- **WHEN** 兩章已蓋下,封存被引擎拒絕
- **THEN** 技能原文回報引擎訊息並停下,沒有提交,兩章保留

#### Scenario: 規格不在這個 checkout 時

- **WHEN** 連到遠端的 checkout 上使用者選擇「蓋章＋封存＋提交」
- **THEN** 清單只列程式碼檔並寫明規格的變更已在 Server;封存在 Server 上執行,提交只含程式碼檔

#### Scenario: 沒有檔案可提交時只提供蓋章

- **WHEN** 連到遠端的 checkout 上兩站必修皆已清空,程式碼都已提交,沒有未提交的檔案屬於這個變更
- **THEN** 收尾選項只有「只蓋章」,說明寫明收尾後沒有檔案要提交

#### Scenario: 不是這個變更的分支時只提供蓋章

- **WHEN** 在 linked worktree 內兩站必修皆已清空,而目前分支不是 speclink/<change-name>
- **THEN** 收尾選項只有「只蓋章」,說明寫明目前分支不是這個變更的分支

#### Scenario: 選項比詢問工具能放的多

- **WHEN** 主 checkout 上兩站只剩 SUGGESTION、含提交的選項可用,而詢問工具一題最多放四個選項
- **THEN** 四個選項是全修、不修就停、「蓋章＋封存＋提交」與「只蓋章」;問題的文字寫明可以直接輸入要修哪幾筆

#### Scenario: 先前執行留下的修正列入清單

- **WHEN** 上一次執行修改了 src/a.rs,任務證據沒有記錄它,而審查工單某一輪的檢查範圍含 src/a.rs
- **THEN** 清單把 src/a.rs 列為這個變更的檔案,提交含這個檔案

<!-- @trace
source: workflow-stage-chaining
updated: 2026-12-24T15:59:47+08:00
-->

---
### Requirement: 合併複查的編排

quality 技能 SHALL 支援由 worktree-merge 技能發起的合併複查：呼叫端給出合併前 HEAD 與檔案清單，且第一輪開始時兩站都有章、都沒有工單。規格資料夾在不在這個 checkout 都一樣。

- 第一輪之前 SHALL 執行 `speclink review prepare <change> --base <合併前 HEAD>` 重設起點；失敗時 SHALL 原文回報並停下。
- SHALL 略過第一輪前的主分支比對。
- 每一輪 SHALL 照「兩站時序的編排行為」派出三個子代理、先寫審查工單再寫驗證工單，並以合併複查呼叫兩站。
- 凍結範圍的原因只有「另一個未封存的變更也改過同一個檔」時，SHALL 照兩站的合併複查規則繼續，SHALL NOT 停下。
- 兩站都沒有必修項時 SHALL NOT 停下詢問，SHALL NOT 蓋章，SHALL 保留兩張工單並回到呼叫端。
- 有必修項時 SHALL 照一般停頓處停下。選項 SHALL NOT 含任何蓋章選項，也 SHALL NOT 接受留下必修項後繼續。

#### Scenario: 複查乾淨時直接交回

- **WHEN** 合併複查的清單是 `src/app.rs`，兩站都沒有必修項
- **THEN** 技能沒有詢問使用者，兩張工單各有一輪記錄且沒有新的章，流程回到 worktree-merge 技能

#### Scenario: 複查有必修項時停下

- **WHEN** 審查站在 `src/app.rs` 找到一筆必修項
- **THEN** 技能停下列出它，選項含全修與停下，不含收尾蓋章

#### Scenario: 修正後的下一輪只看相關的檔

- **WHEN** 使用者選擇全修，修正動到 `src/app.rs` 與 `src/util.rs`
- **THEN** 下一輪兩站只檢查這兩個檔；乾淨後直接交回

#### Scenario: 重設起點失敗

- **WHEN** `speclink review prepare` 以非零結束
- **THEN** 技能原文回報並停下，沒有派出任何子代理

#### Scenario: 遠端專案也能複查

- **WHEN** 檢視為連到遠端的專案產生的 quality、review 與 verify 技能
- **THEN** 三者都含合併複查的段落；內文不指示讀取變更的資料檔，也不指示提交工單或章


<!-- @trace
source: remote-stale-stamp-guard
updated: 2026-12-26T15:33:29+08:00
-->