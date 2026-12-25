---
topic: Speclink Herd 第二到四步：看板與流程、其他頁面、公開版
slug: speclink-herd-steps-2-to-4
status: promoted
created: 2026-12-24
created_by: MomoChen <momochenisme@gmail.com>
promoted_to: add-herd-board, add-herd-start-work, add-herd-roadmap, add-herd-detail-pages, add-herd-side-detail, add-herd-document-pages, add-herd-manual-checks, add-herd-project-settings, add-herd-search, add-herd-skill-picker, add-herd-agent-models
---

# Discussion: Speclink Herd 第二到四步：看板與流程、其他頁面、公開版

<!--
Document rules:
- Rounds are appended by `speclink discuss add-round`; never rewrite an earlier round.
  A changed position gets a new round that names what changed and why.
- Each round distills one focus question: **Focus** / **Position** / **Ruled out** / **Open**.
- The conclusion must resolve or explicitly defer every open question left by the rounds.
-->

## Context

Speclink Herd（apps/herd）分四步做。前一份討論 `speclink-herd-app` 只把第一步拆成變更，第二到四步各只有一行、放在 Deferred。使用者發現後要求補一份討論，把每個畫面的行為寫清楚並拆成變更。需求一開始就具體（已有逐輪定案的示意畫面與功能清單），沒有先磨需求，直接列假設。

功能清單共 28 項，13 項已有變更負責，剩下 15 項由這份討論處理。第二步：看板、路線圖、卡片上的 agent、從卡片開工、全部開工、下一步、右欄、品質關卡的發現。第三步：技能跳窗、手動驗收、規格／手冊／已封存、專案設定、搜尋、選文字交給 agent。第四步：團隊的伺服器與公開版。

已定案、這裡不重談的前提：Speclink Herd 和 Speclink Desktop 並存；和 agent 有關的動作一律走 hc（herdr-core 的指令）；不替使用者回答 agent 的問題、不自動同意權限；畫面用「專案」；右欄用 Desktop 的元件與樣式、只重排版面；手動驗收收在「變更」裡和看板切換，不和四頁並排。範例專案用 acme-web、acme-api、docs-site。

相關規格與變更：desktop-app、desktop-roadmap、desktop-config、desktop-manual-page（畫面與元件的來源）、herd-app、herd-terminal、herd-settings、herd-core-connection（Speclink Herd 現況）、manual-task-marker（手動任務的標記）；進行中的 add-herd-agent-start、add-herd-core-updates、add-herd-waiting-alerts、add-herd-drag-and-drop，其中 add-herd-agent-start: herd-app、add-herd-waiting-alerts: herd-app、add-herd-drag-and-drop: herd-app 會改到上述規格。
Prior discussions: speclink-herd-app, herdr-speclink-panel

## Rounds

<!-- `### Round N — <mode> (<date>)` entries are appended here by the CLI. -->

### Round 1 — assumptions (2026-12-24)

**Focus**: 剩下的 15 項拆成哪些變更、照什麼順序做，以及每一項有哪些還沒定的行為
**Position**: 第二、三步拆成十一個變更，看板最先做、開工緊接在後，第四步只記細節不拆；使用者全部確認。
- 決策樹：拆法與順序 → 看板（點專案名稱、能不能直接封存）→ 開工（開新的或交給現有的、規則放哪裡）→ 右欄（何時出現）→ 手動驗收（代測怎麼回報）→ 專案設定（共用或另寫）→ 搜尋（找到多細）→「＋」記住模型 → 第四步拆不拆
- 開工排在路線圖與右欄之前（前一份討論沒定順序）：使用者每天在 Herdr 面板按的就是這幾顆，先做好，後面的畫面只要放上同一顆
- 點專案名稱：有 Speclink 的顯示看板，沒有的維持 agent 格子。和進行中的變更衝突（in-flight change add-herd-agent-start will change: 專案頁列出每個 agent），證據是 `herd-project-page` 的 delta 要求所有專案都顯示格子，以及 `apps/herd/src/views/ProjectView.tsx`
- 看板不能直接封存（正典沒寫過）：`packages/ui/src/components/ChangeCard.tsx` 的已就緒卡片一律畫「封存」鈕，`KanbanBoard.tsx` 另有拖曳封存區，兩者都不提交；Speclink Herd 由「封存並提交」交給 agent
- 「開工」一定開新的 agent（前一份討論 `speclink-herd-app` 第 3 輪已定）：功能清單上的「或交給閒著的」與定案不一致，照定案；交給現有的 agent 用技能跳窗
- 「下一步」的規則和 Herdr 面板共用 `integrations/herdr/mods/speclink/model.js`：以 Node 在 Herdr 外面呼叫 `startChoices`、`planDelivery` 可正常運作；`pickAgent` 最後會退回「目前分頁的 agent」，沒給分頁時會把不相干的閒置 agent 當成對象，Speclink Herd 要明確擋掉
- 沒在做變更或討論的 agent 與一般終端機不顯示右欄（正典沒寫過）：右欄內容來自它的 `speclink.change`、`speclink.discussion` 標籤
- 手動驗收少做兩樣（正典沒寫過）：不判斷「這台電腦測不了」，app 無從得知；不把代測的回報與截圖搬進這一頁，目前沒有把結果傳回 app 的管道
- 專案設定搬成共用（正典沒寫過）：`packages/ui` 已有看板、路線圖、詳情、規格、手冊、已封存的元件，只有專案設定的六頁還在 `apps/desktop/src/views/project-settings`（約 2,300 行）
- ⌘K 只找名稱、一行說明與需求標題（正典沒寫過）：`apps/desktop/core/src/search.rs` 的全文搜尋只涵蓋單一專案的進行中變更與討論
- 補做「＋」記住模型和思考程度：add-herd-agent-start 的 Non-Goals 明列不做；使用者的實際記錄裡，平均每個對話各調一次模型與思考程度；2026-12-24 以各自的 `--help` 確認 claude、codex、agy、pi 都能在開啟時指定模型
- 第四步不拆：`release.yml` 要的六個 APPLE_* secrets 已全部設好（`gh secret list`），憑證不再是阻礙；剩下的是問 Herdr 作者能不能用這個名稱，內容也會隨前三步的試用而變
- 介面深度檢查：不新增模組。讀取變更、規格、手冊與設定的界線沿用 `speclink-desktop-core`（不依賴 Tauri），Speclink Herd 直接相依它，中間只有各自的 Tauri command 一層；拿掉它，兩個 app 都讀不到專案內容，所以不是只轉手的薄層
**Ruled out**: 照原先九個變更的切法 — 右欄同時要做資料讀取與新版面、太大，選文字交給 agent 又和技能跳窗無關；有 Speclink 的專案另加一頁「Agent」— 左欄已列出全部；看板保留直接封存 — 會留下沒提交的檔案；專案設定另寫一份 — 以後每次要改兩次；⌘K 找全文 — 規格、手冊、已封存都要另做，名稱與標題已夠用；單一 agent 的「做完時通知我」、「＋」裡的 hc 範本、在另一台電腦上開 agent — 使用者確認不做
**Open**: none

## Conclusion

**Decision**: Speclink Herd 的第二、三步拆成十一個變更，看板最先做、開工緊接在後；第四步把細節記在這裡，暫時不拆。
- 上方固定四頁：變更、已封存、規格、手冊，名稱、順序與圖示照 Desktop；右上角是「技能」與「專案設定」，左上角是搜尋。還沒做好的頁先不顯示，不放空頁
- 「變更」頁裡切換看板、路線圖、手動驗收三種看法
- 共用元件與樣式一律取自 `@speclink/ui`；要多的位置（卡片底部的 agent 列、路線圖每列的按鈕）加成可省略的欄位，Desktop 不給就和現在一樣
- 讀寫變更、討論、規格、手冊與設定時，`speclink-herd-core` 直接相依 `speclink-desktop-core`，不另寫一份；app 不提供編輯規格的功能
- 相依順序：1 → 2 → 3；1 → 4；2、4 → 5 → 6 → 9；2 → 7；1 → 8；2 → 10；11 只需要 add-herd-agent-start，隨時可做。各刀都會改到主區的排版，平行做時後合併的要解衝突
- 做完第二步的標準：一個變更從實作做到封存，不用打指令。做完第三步的標準：平常不用再開 Speclink Desktop
- **cut 1 `add-herd-board`**: 點專案名稱就看到看板，每張卡片寫出誰在做
  - 四欄（討論、提案中、進行中、已就緒）、卡片內容、搜尋框、篩選與拖曳排序照 Desktop；檔案改變時自動更新
  - 有 Speclink 的專案點名稱顯示看板；沒有 Speclink 的維持 agent 格子與「Speclink」頁。沒在做變更的 agent 只出現在左欄
  - 這會改寫 add-herd-agent-start 的需求「專案頁列出每個 agent」。那條需求還沒進正式規格時，提案先以新增需求寫看板；開工前先封存 add-herd-agent-start，再把改寫補進 delta
  - 有 agent 的卡片多一列：agent 圖示、編號、狀態、正在做的那一步；在等使用者的用橘色。箭頭展開最後幾行，並可傳一句話；只有展開時才讀終端機。agent 在等使用者回答時不能傳
  - agent 和變更的配對用 Herdr 面板的規則：先看 `speclink.change` 標籤，再看 worktree 路徑；討論看 `speclink.discussion`
  - 卡片上有關閉鈕，規則和左欄相同；⋯ 選單有中斷、換成別的變更、在 Finder 打開 agent 的資料夾、複製編號、退回提案中
  - 點有 agent 的卡片進入它的終端機；沒有 agent 的卡片在 cut 4 之前不能點開
  - 被擋住的卡片寫出在等哪些變更；只剩手動任務的卡片寫出有幾個手動項目可以試
  - 不提供直接封存：已就緒的卡片沒有「封存」鈕，也沒有拖曳封存區。Desktop 不變
  - 終端機卡上方的變更名稱變成選單，可以換成這個專案別的變更或清掉；只改 hc 標籤，不動檔案
  - 檔案監看的邏輯（`apps/desktop/src-tauri/src/watch.rs`，不含 Tauri 型別）移到 `speclink-desktop-core` 給兩個 app 用，並同步改 `speclink/config.yaml` 裡寫明監看歸屬的那條設計規則
- **cut 2 `add-herd-start-work`**: 從卡片開工、整批開工、跑下一步，app 自己貼標籤
  - 規則和 Herdr 面板共用 `integrations/herdr/mods/speclink/model.js` 這一份；它的位置不變，因為面板以整個資料夾複製安裝
  - 「開工」一定開新的 agent，畫面留在看板；第一個指令與標籤在開啟時一次給。按鈕上的圖示就是會開的那一種 agent
  - 專案有開 worktree 流程、變更還沒有 worktree 時，在卡片上直接問「用 worktree」「主資料夾」「取消」；已經有 worktree 就接續，沒開流程就在主資料夾做，兩種都不問
  - 設定的「Agent」多一項「按『開工』時在哪裡做」：每次問我、worktree、主資料夾
  - 主資料夾一次只能跑一個實作。已經有人在做時，卡片上直接寫出是哪個變更還沒做完，不只放在滑鼠提示
  - 「全部開工」在「提案中」的標題，現在能同時做的有兩個以上才出現；一律用 worktree，前一個的 worktree 建好才開下一個，避免同時動 git
  - 建議的下一步照面板：討論重新定案的先更新文件；有 worktree 而程式任務做完就先合併；再跑品質關卡；兩個章都有效才「封存並提交」。照專案設定走，沒開 worktree 的專案不出現合併
  - 下一步送給正在做這個變更的 agent，沒有才開新的。`pickAgent` 最後退回「目前分頁的 agent」那一步在 Speclink Herd 一律不採用，不送給不相干的 agent
  - agent 在忙或在等使用者時不能送，卡片先把按鈕收起來。其他能用的技能放在卡片的 ⋯
  - 「討論」欄標題的「＋」開新的 agent 開始一場討論；已定案或還有刀沒轉出的討論，卡片上是「寫提案」
  - 專案沒有這種 agent 的 Speclink 技能時，不送出，並說明要裝哪一份技能
  - 把進度交給 flockbell：以 `doc.set` 寫 `flockbell-speclink-herd` 文件，補上變更名稱、任務進度與「下一步」按鈕；任務一勾就更新，並帶一分鐘後失效的時間，app 當掉時舊進度不會留著
- **cut 3 `add-herd-roadmap`**: 「變更」裡的路線圖，每列多了 agent 與按鈕
  - 表、圓點、線、圖例與滑過亮起整條路線照 Desktop；Desktop 的路線圖仍然沒有寫入操作
  - 有 agent 在做的那一列寫出編號與正在做的那一步，點了進入它；沒有的放和看板同一顆開工或下一步；右上角是同一顆「全部開工」
  - 「尚未轉出」的刀放「寫提案」，送給當初討論的 agent，它關掉了才開新的；同一份討論一次寫一個，寫完才能按下一個
  - 提案寫好後，那一列自己移到所屬的波次
- **cut 4 `add-herd-detail-pages`**: 變更與討論的整頁詳情
  - 直接用 Desktop 的變更詳情頁與討論詳情頁，版面不變；從沒有 agent 的卡片與路線圖的列進入，左上角回看板
  - 右上角放和卡片相同的開工或下一步；其他動作照 Desktop，但沒有直接封存
  - 「開啟」選單照 Desktop：打開目前那一份文件，或在 Finder 顯示
- **cut 5 `add-herd-side-detail`**: 進入 agent 後，終端機旁邊的右欄
  - 只在 agent 正在做變更或討論時出現；一般終端機與沒有標籤的 agent，終端機用整個寬度。換標籤時右欄跟著換
  - 用 Desktop 的元件、顏色、字體與標題大小，只重排版面：文件清單橫放在上面一排；拿掉閱讀卡的外框；數字格只留在任務與品質；做完的任務群組收成一行，正在做的那一列標出 agent 編號；手動任務的提示輪到使用者時才出現；「全部已完成」「重置任務」收進右上角的 ⋯
  - 一欄的排法做成 `@speclink/ui` 詳情元件的第二種版面，資料與判斷共用
  - 審查與驗證合成「品質」一頁：同一張卡、嚴重的在前面、標出是哪一站，較早的輪次收成一行。只能看，答案在終端機選
  - 討論的右欄是結論、過程、背景、變更四份；討論時終端機較寬
  - 最下面固定一列：誰在做、做完接什麼、下一步的按鈕；不能按時寫出原因
  - 右上角放大成 cut 4 的整頁，左上角「終端機」縮回來；本頁目錄、檔名、建立的人與排程放大後才有
  - 在右欄選一段文字，可以連同出處放進終端機的輸入區，不送出，由使用者補一句話再按 Enter；agent 在等使用者回答時不放
- **cut 6 `add-herd-document-pages`**: 規格、手冊、已封存三頁
  - 版面、搜尋框與點進去的詳情照 Desktop
  - 手冊可能過期時，提示框多一顆「請 agent 重生這一頁」
  - 右欄多一顆「查規格和手冊」，不離開終端機就能找一份來看，再按一下回到原本的變更
- **cut 7 `add-herd-manual-checks`**: 「變更」裡的手動驗收，跨變更列出要使用者試的手動任務
  - 分成「現在可以試」（程式任務都做完）、「還在等程式寫完」（寫出還剩幾個、誰在做）與「今天通過的」；切換鈕旁的數字只算現在可以試的
  - 按「通過」才打勾，可以取消；同一個變更都通過後自己移到「已就緒」
  - 「有問題」寫一句看到什麼，送給做這個變更的 agent，沒有就開一個；它做完後這一項回到可以試
  - 每一項都有「請 agent 代測」，指令寫明只回報、不要打勾。這一頁寫出誰在測、測完了沒與最後幾行，點了進終端機看結果與截圖
  - 可以展開「規格怎麼寫」看這個變更的情境，也可以在這個變更的資料夾開終端機
- **cut 8 `add-herd-project-settings`**: 右上角的專案設定
  - 六頁照 Desktop：專案說明、產出規則、審查規則、子代理模型、產出流程、AI 工具；改的是同一份檔案，左欄不換
  - 把 Desktop 的六頁與它們用到的編輯器移進 `@speclink/ui`，兩個 app 共用；Desktop 的外觀與行為不變
  - 專案說明多一顆「請 agent 更新」；專案的選單也能進來
- **cut 9 `add-herd-search`**: 左上角與 ⌘K 的搜尋，找所有專案
  - 找 agent、變更、討論、規格、手冊、已封存；比對名稱、一行說明與規格的需求標題，不找全文
  - 結果依種類分組，寫出是哪個專案；方向鍵選、Enter 打開、Esc 關閉
  - 各頁自己的搜尋框維持只找那一頁
- **cut 10 `add-herd-skill-picker`**: 技能跳窗，⌘⇧N 或右上角的「技能」
  - 內容照 Herdr 面板的技能跳窗：Speclink 技能依規劃、實作、品質、收尾、專案分組，另一頁是使用者自己裝的技能；搭配的變更或討論、不能選的原因也相同
  - 選要給哪個 agent：開新的，或交給現有的。一次可以勾好幾個變更，各開一個 agent
  - 三個地方能開：右上角、卡片的 ⋯、「全部開工」的小箭頭（先勾好能做的那幾個）
- **cut 11 `add-herd-agent-models`**: 「＋」記住模型和思考程度
  - 在「＋」的小箭頭與設定的「Agent」選；每種 agent 各記一份，開工也用同一份。沒選過時不帶參數，照 agent 自己的預設
  - 開啟時帶的參數：Claude Code 與 Antigravity 是 `--model`、`--effort`，Codex 是 `-m` 與 `-c`，Pi 是 `--model`、`--thinking`
  - 模型名稱常變，清單以外的可以自己填；自己加的 agent 已能在指令裡帶參數，不列這兩項
- 第四步（公開版）的內容，拆變更時以這裡為準：
  - 團隊的伺服器：在沒有 Speclink 的專案頁選伺服器再選專案，沒登入過就開瀏覽器登入；資料夾只寫 `.speclink.yaml` 與勾選的技能。設定多一個「伺服器」分類
  - 連到伺服器後：同事認領的變更寫出名字、沒有「開工」；按「開工」先認領再開 agent，被別人先拿走就說是誰、不開 agent；⋯ 有「放掉認領」（Desktop 目前沒有）；斷線時留著最後的資料、按鈕停用；只能看的帳號沒有開工與封存
  - 已知缺口：伺服器上的專案不能從現有程式寫規格（先在本機做完再搬上去），也不能產生手冊。要實測 Codex 的沙盒是否要先放行網路
  - 首次引導：沒有 hc、沒有任何 agent、專案沒有 Speclink 時各有說明；標準是一台乾淨的電腦照畫面做就能開出第一個 agent
  - 介面與「Herdr 用法」段落的英文版；說明文件與截圖；寫清楚會讀什麼、會寫哪些檔案，不收集使用紀錄
  - 簽章、公證與 app 自己的更新：沿用 Desktop 的發版流程，Apple 簽章的資料已經設好
  - 先 Mac，再 Windows 與 Linux；按鍵、字型、通知與視窗按鈕的位置各自處理並測試
  - 公開前先問 Herdr 作者能不能寫「適用於 Herdr」，並請作者看過圖示；agent 標誌附上授權說明
**Rationale**: 使用者一天按最多次的是開工和下一步，所以看板之後先做它們，後面的畫面只是把同一顆按鈕放到更多地方；畫面、資料與規則都沿用 Desktop 與 Herdr 面板現有的那一份，改一次兩邊都更新，Speclink Herd 只多做「誰在做」和「交給誰」。第四步要等名稱確認與前三步試用後才定得準，但細節先寫在公開的記錄裡，不再只留在私人的規劃頁。
**Rejected alternatives**:
- 照原先九個變更的切法 — 右欄同時要做資料讀取與新版面，太大；選文字交給 agent 和技能跳窗無關，改放右欄
- 路線圖或右欄排在開工前面 — 得先做沒有按鈕的版本，之後再改一次
- 有 Speclink 的專案另加一頁「Agent」 — 左欄已經列出全部 agent
- 看板保留直接封存 — 不會提交，留下沒提交的檔案，也和「封存並提交」重複
- 「開工」時選擇交給閒著的 agent — 前一份討論已定開工一定開新的；要交給現有的用技能跳窗
- 沒在做變更的 agent 也顯示右欄 — 沒有內容可以放
- 手動驗收判斷「這台電腦測不了」 — app 無從得知，由 agent 自己回答
- 把代測的回報與截圖搬進手動驗收 — 沒有把結果傳回 app 的管道，要先另外設計
- 專案設定另寫一份 — 兩邊各一份，以後每次要改兩次
- ⌘K 找全文 — 規格、手冊、已封存都要另做，名稱與標題已夠用
- 單一 agent 的「做完時通知我」、「＋」裡的 hc 範本、在另一台電腦上開 agent — 使用者確認不做
**Deferred**:
- 第四步拆成哪些變更 — 要先問 Herdr 作者能不能用這個名稱，內容也會隨前三步的試用而變；拆的時候另開討論
**Capture to**: proposal | design | spec | tasks | LANGUAGE.md（新增「手動驗收」「開工」「下一步」，由用到的變更加入）
**Next**: /speclink-propose --from-discussion speclink-herd-steps-2-to-4
