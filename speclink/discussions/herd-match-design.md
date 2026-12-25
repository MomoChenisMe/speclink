---
topic: Speclink Herd 的介面要和設計稿一致
slug: herd-match-design
status: promoted
created: 2026-12-25
created_by: MomoChen <momochenisme@gmail.com>
promoted_to: fix-herd-work-labels, restyle-herd-sidebar, restyle-herd-project-view, align-herd-agent-view, restyle-herd-skill-picker, restyle-herd-settings-and-dialogs
---

# Discussion: Speclink Herd 的介面要和設計稿一致

<!--
Document rules:
- Rounds are appended by `speclink discuss add-round`; never rewrite an earlier round.
  A changed position gets a new round that names what changed and why.
- Each round distills one focus question: **Focus** / **Position** / **Ruled out** / **Open**.
- The conclusion must resolve or explicitly defer every open question left by the rounds.
-->

## Context

使用者用過 Speclink Herd 之後，列出 14 點和設計稿不同或缺少的地方，要求 app 和設計稿完全一樣，包括介面的排版。需求一開始就具體（有設計稿、有自己的截圖），沒有先磨需求，直接列假設。

使用者的 14 點：
1. 目前的設計沒有搭配顏色
2. 專案不是整行都可以點
3. agent 沒有 hc 的階層關係，例如某個 e2e 終端機是另一個 agent 開的，左欄看不出來
4. 技能跳窗沒辦法把指令放進目前 agent 的輸入框
5. 左欄的專案不夠清楚
6. 終端機卡上方要有回到看板的按鈕
7. 看板上方那一塊和設計稿不一樣
8. 手動驗收的設計不一樣
9. 其他沒提到的畫面也都要和設計稿完全一樣
10. 終端機與右欄之間要和設計稿一致
11. 終端機與右欄之間不能調整大小
12. 該有的顏色、圖示都要補上，用的是和 Speclink Desktop 同一套
13. 自己開的 agent，要有規則讓它一開始就先用 hc 標記要做什麼，加在 app 寫進個人規則檔的那一段
14. 開討論後，右欄標題與左欄名稱變成一串網址

Source doc: https://claude.ai/artifact/XzfM15zprzxsH444nhdJah

設計稿是使用者自己的規劃頁，只有本人打得開；上半部是可以點的示意畫面，下半部是文字說明。

相關規格：herd-app、herd-board、herd-roadmap、herd-manual-checks、herd-side-detail、herd-terminal、herd-skill-picker、herd-settings、herd-project-settings、herd-project-page、herd-agent-guide、herd-agent-lifecycle、herd-search、herd-core-updates、herd-start-work、desktop-app（共用元件唯一來源）。開始時沒有進行中的變更。
Prior discussions: speclink-herd-app, speclink-herd-steps-2-to-4, herdr-speclink-panel

## Rounds

<!-- `### Round N — <mode> (<date>)` entries are appended here by the CLI. -->

### Round 1 — assumptions (2026-12-25)

**Focus**: 14 點要求各要怎麼做，設計稿和現行規格、前兩份討論衝突時以哪個為準
**Position**: 列了十五條假設，使用者只補一條「元件也要用和 Speclink 同一套」，其他沒有反對；排版照設計稿，元件一律取自 `@speclink/ui`。
- 決策樹：衝突以誰為準 → 元件從哪裡來 → 左欄（顏色、專案列、階層）→ 專案畫面（上方一列、卡片、手動驗收）→ agent 畫面（標題列、右欄、拖曳、技能跳窗）→ 標記（規則、網址錯誤）→ 拆法
- 使用者補的那一條有前例：herd-app「介面沿用 Speclink 的外觀與用詞」、desktop-app「共用元件唯一來源」，兩份前案也都定了「要多的位置加成可省略的欄位，Desktop 不給就和現在一樣」
- 現況幾乎都已經用共用元件。`apps/herd/src` 裡沒用到的控制項只有技能跳窗的圓形選項（`components/SkillPicker.tsx` 的 `<input type="radio">`），所以落差主要在排版，不在元件
- （9）設計稿和規格抵觸時改規格：herd-app「每一列顯示編號、狀態與正在做的事」（左欄只留圓點）、herd-app「終端機卡下方提示快捷鍵」（現在寫明不顯示 agent 數量，設計稿有）、herd-terminal「終端機卡上方和左欄寫同一個名稱」（設計稿寫 agent 種類）、herd-skill-picker「依用途分組的 Speclink 技能」（設計稿用 discuss、apply）、herd-settings「從左欄下方打開設定」（設計稿把左欄換成分類）、herd-project-settings「打開專案設定」（設計稿保留上方分頁）
- （9）app 有、設計稿沒畫的功能不刪，收到不影響排版的地方：看板篩選、收起右欄、複製編號、重新打開剛關掉的 agent
- （9）加入專案、⌘K 搜尋、專案選單、hc 更新提示、第一次開啟、沒有 Speclink 的專案也一起照設計稿；「加入專案」另外要列出 Speclink Desktop 開過的專案，現在只列有終端機在跑的
- （9）規格、手冊、已封存三頁直接用 Desktop 的元件，還沒並排截圖比過
- （1、12）agent 標誌改成彩色，向量取自設計稿；`agentIcons.tsx` 現在一律用文字的顏色。其他顏色與圖示用 `@speclink/ui` 與 lucide
- （2、5）專案整列可以點，有底色、粗體名稱與填滿主色的字母方塊；`ProjectColumn.tsx` 現在用 `SectionHeader`，只有名稱是按鈕
- （3）設計稿沒畫階層：子終端機縮排在開它的那個底下，可以好幾層，同一層依開啟先後；開它的已經不在或屬於別的專案時排在最外層。hc 的每一筆都有 `parent`，`core/src/hc.rs` 已讀進來，`rows.rs` 沒送到前端
- （7）上方兩列（`ProjectHeader`、`ProjectTabs`）併成一列，切換移到「變更」標題旁並加圖示
- （8）手動驗收置中、一個變更一張卡、按鈕和文字同一列
- （6、10）終端機卡左上角加「‹ 看板」；右欄改成貼齊的整片面板，只有一條分隔線
- （11）設計稿沒畫拖曳：分隔線可以拖並記住寬度。`SideDetail.tsx` 的 `TERMINAL_WIDTH` 要求終端機留 736px（80 欄），預設視窗 1440 扣掉左欄 268 後右欄最多 436px，等於拖不動；所以使用者自己拖時終端機可以窄到 60 欄，沒拖過時維持 80 欄
- （4）技能跳窗照設計稿重排，加「放到輸入框」：放進目前 agent 的輸入區、不送出；agent 在等回答或選了好幾個變更時不能放。拿掉「交給現有 agent」的清單，因為設計稿沒有
- （13）規則改成收到工作後先標記再開始做：Speclink 的工作標技能與名稱，其他工作標一句在做什麼，左欄拿來當名稱。`herdr-guide.zh-TW.md` 第 1 版只管 Speclink 的工作，而且寫「不確定是哪一個就先不標」；hc 沒有改終端機名稱的指令，只有 `hc label`
- （14）是錯誤：`integrations/herdr/mods/speclink/model.js` 的 `promptLabels` 把 `/speclink-discuss` 後面第一段不含空白的字當成討論名稱，只有變更名稱檢查格式。改成英數與連字號組成的才算；中文的要真的有這場討論才算
- 做完的標準：每個畫面用同樣大小的視窗截圖，和設計稿並排比對
**Ruled out**: 團隊伺服器與介面語言 — 前案已定在第四步，設計稿有畫也不在這次做；「這台是 Mac，agent 測不了」— 前案已否決，app 無從得知
**Open**: 看板卡片的內容以設計稿的圖為準，還是以設計稿的文字為準（文字寫「四欄看板和 Speclink Desktop 一樣，每張卡片多一行 agent」，圖卻少了章、波次、日期與頭像）；拆成幾個變更與順序

### Round 2 — interview (2026-12-25)

**Focus**: 看板卡片的內容照設計稿的圖，還是照設計稿的文字（和 Desktop 一樣，多一行 agent）
**Position**: 卡片內容和 Desktop 完全一樣，只有 agent 那一列與按鈕是 Speclink Herd 多出來的；使用者同意。
- 名稱、說明、進度、審查與驗證的章、波次、日期、頭像都保留，herd-board「看板的欄位與卡片照 Desktop」不用改
- 第一輪之前曾把卡片列為「設計稿和規格抵觸、改規格」，那是只看了圖；設計稿的文字寫「四欄看板和 Speclink Desktop 一樣，每張卡片多一行 agent」「看板或詳情頁改一次，兩邊都會更新」
- 卡片本身是 `packages/ui/src/components/ChangeCard.tsx`，agent 那一列是 `apps/herd/src/components/CardAgent.tsx`，經 `CardFooterSlot` 放進卡片，所以改 agent 那一列不會動到 Desktop
**Ruled out**: 把卡片簡化成設計稿圖上的樣子 — 會和 Desktop 分成兩種卡片，也少掉審查與驗證的章
**Open**: 使用者說「中間的 agent 設計採用目前的就好」，指的是主區中間的終端機卡，還是看板卡片裡的 agent 小框；拆成幾個變更與順序

### Round 3 — interview (2026-12-25)

**Focus**: 使用者說維持目前樣子的「中間的 agent」是哪一個
**Position**: 是點進 agent 後中間那張終端機卡；上方標題列與下方快捷鍵都維持現在的樣子，只多一顆「‹ 看板」。
- 標題列照舊寫名稱、編號、變更選單、正在做的事、中斷、打開資料夾、收起右欄、狀態文字與關閉
- 因此第一輪列的兩條規格不用改：herd-terminal「終端機卡上方和左欄寫同一個名稱」、herd-app「終端機卡下方提示快捷鍵」（不顯示 agent 數量）
- 右欄仍照設計稿貼齊，看板卡片上的 agent 那一列仍照設計稿接在卡片底部
- 左欄照設計稿只留圓點，標題列保留狀態文字，兩處的顏色仍相同
**Ruled out**: 終端機卡照設計稿改（寫 agent 種類、只有圓點、下方寫 agent 數量）— 使用者要維持現在的樣子
**Open**: 拆成幾個變更與順序（第一輪提過六個，使用者沒有反對，寫進結論）

## Conclusion

**Decision**: Speclink Herd 的排版照設計稿，元件一律用 `@speclink/ui` 那一套，中間的終端機卡維持現在的樣子；拆成六個變更。
- 設計稿和規格抵觸時改規格，共四處：左欄的狀態文字（herd-app）、技能的名稱（herd-skill-picker）、設定頁的左欄（herd-settings）、專案設定的返回列（herd-project-settings）
- 共用元件做不到的樣子，在 `@speclink/ui` 加成可省略的欄位或樣式，Desktop 不給就和現在一樣；設計稿裡瀏覽器內建的下拉選單與圓形選項，換成共用元件
- 看板卡片的內容和 Desktop 完全一樣，章、波次、日期與頭像都保留；只有 agent 那一列與按鈕照設計稿
- 終端機卡的標題列與下方的快捷鍵提示不改，只在最左邊加「‹ 看板」
- app 已經有、設計稿沒畫的功能不刪，收到不影響排版的地方：看板篩選是搜尋框旁的一顆小圖示，「重新打開剛關掉的」留在專案選單
- 做完的標準：每個畫面用同樣大小的視窗截圖，和設計稿並排比對；亮色與深色都要看
- 前後關係：第 1 個獨立，隨時可做；第 3、4、5、6 個用到第 2 個的彩色標誌；第 6 個的專案設定用到第 3 個的上方一列。六個都可以現在寫提案
- **cut 1 `fix-herd-work-labels`**: agent 一開始就標出在做什麼，討論名稱不再變成網址
  - 寫進個人規則檔的那一段改成第 2 版：收到工作後先標記，再開始做；換工作時重新標記
  - Speclink 的工作標技能與變更或討論；討論名稱一想好就標，不等記錄建立；還不知道是哪個變更時先只標技能
  - 其他工作標一句在做什麼，用新的標籤 `speclink-herd.task`，使用者的語言，一行以內
  - 左欄與終端機卡的名稱來源加上這個標籤，排在 `speclink.change`、`speclink.discussion` 之後、agent 回報的標題之前；例如一個在統籌別人的 agent 標了「統籌三個變更的實作」，左欄就寫這一句，不再只有「Claude Code」
  - 自動貼標籤的 hook（`integrations/herdr/mods/speclink`）不把不像名稱的字當成討論名稱：英數與連字號組成的才算；含中文的，專案裡真的有這場討論才算；網址與題目都不貼，只標技能
  - 例：`/speclink-discuss https://claude.ai/…` 與 `/speclink-discuss 大量匯出要不要放到背景跑？` 只標技能；`/speclink-discuss export-plan` 標 `export-plan`
  - 使用者電腦上的 hook 是安裝的副本，改完要重新安裝 Herdr 面板才會生效
  - 規則靠 agent 照做，仍可能漏標；從 app 按出來的工作照舊由 app 貼
- **cut 2 `restyle-herd-sidebar`**: 左欄照設計稿，補上顏色、整列可點的專案與階層
  - agent 標誌改成彩色，向量取自設計稿：Claude 橘色、Codex 藍紫漸層、Antigravity 彩色、Pi 深色；Pi 在深色外觀下要看得見。所有出現標誌的地方一起換
  - 專案整列可以點、滑過有底色、名稱粗體；字母方塊白底有框，目前的專案方塊填滿主色，在看板時整列是淡主色底
  - 左欄寬 268；搜尋是標題列右邊的放大鏡，不再獨立一列；「加入專案」用資料夾加號的圖示；「設定」右邊寫 ⌘,；下面兩項上方有分隔線
  - 編號是灰底小標籤。每一列只留狀態圓點，第二行寫正在做的事；在等使用者或出錯時，第二行整行換成該狀態的顏色，並寫出在等什麼。拿掉的狀態文字放在滑鼠提示與無障礙名稱裡
  - 階層：子終端機緊接在開它的那個底下並縮排，可以好幾層，同一層依開啟先後；開它的已經結束、不在左欄或屬於別的專案時，排在最外層。例：t1 開了 t2 與 t4，t2 開了 t3，順序是 t1、t2、t3、t4，t3 縮排兩層；t2 結束後 t3 移到最外層
  - 狀態改變時順序仍然不變；⌘J 照左欄由上到下的新順序
  - 專案選單照設計稿：標題寫在哪個專案開、右邊寫快捷鍵與說明，最下面是預設的 agent、模型與思考程度
- **cut 3 `restyle-herd-project-view`**: 專案主區照設計稿，含看板、路線圖與手動驗收
  - 上方只有一列：左邊四頁，已封存帶數量；右邊無框的「技能」「專案設定」，都有圖示。專案名稱與路徑不再寫在主區
  - 「變更」標題後面緊接看板、路線圖、手動驗收的切換，都有圖示，手動驗收帶土黃色數字；搜尋框在最右邊；拿掉說明文字
  - 卡片上的 agent 那一列用分隔線接在卡片底部，不再是小框；「開工」與下一步的按鈕帶 agent 標誌
  - 路線圖的 agent 是列右邊的小膠囊，正在做的事接在第二行；圖例在最下面
  - 手動驗收置中、最寬 860，一個變更一張卡：灰底標題列有名稱、狀態、agent 與開終端機；每一項是編號、文字與右邊的按鈕同一列；還在等程式寫完的寫鎖頭與說明；底部一列「規格怎麼寫」可以展開
  - 沒有 Speclink 的專案：分頁帶圖示、數量與「還沒啟用」，右上角是開 agent 的按鈕；啟用頁照設計稿的卡片，「放在團隊的伺服器」不顯示
  - 規格、手冊、已封存三頁已經是 Desktop 的元件，並排截圖確認，有落差才改
- **cut 4 `align-herd-agent-view`**: 進入 agent 後可以回看板，右欄貼齊而且可以拖
  - 終端機卡標題列最左邊加「‹ 看板」；沒有 Speclink 的專案寫「‹ Agent」。標題列其他部分不改
  - 右欄是整高的面板，左邊只有一條分隔線，標題列、文件清單與底部都貼齊視窗；不再是另一張卡
  - 分隔線可以左右拖，寬度記住，重開後仍在，變更與討論共用；連按兩下回到預設；也能用鍵盤調整
  - 沒拖過時：變更占 36%、最寬 440，討論占 35%、最寬 400，終端機保留 80 欄。使用者自己拖時，終端機最窄 60 欄，右欄最窄 380；1440 寬的視窗約可拖到 600
  - 視窗縮到放不下終端機 80 欄加右欄 380 時，照舊收起右欄
  - 右欄的「品質」照設計稿：每一輪一張卡，較早的收成一行，檔案路徑排在內文後面。這一頁只有 Speclink Herd 的一欄排法在用，Desktop 不受影響
- **cut 5 `restyle-herd-skill-picker`**: 技能跳窗照設計稿重排，可以把指令放進目前的 agent
  - 主區是 agent 時多一顆「放到輸入框 ↩」：把指令放進它的輸入區、不送出，焦點移到終端機，由使用者自己按 Enter；旁邊是「開新的 agent 並開工 ⌘↩」
  - 不能放的情況沿用右欄「交給 agent」的規則：agent 在等使用者回答、終端機正在重新連線，或程式收到換行就會送出；選了好幾個變更時也不能放。不能按時寫出原因。agent 正在工作時可以放
  - 拿掉「交給現有 agent」的清單；要交給別的 agent，先點進它再開跳窗
  - 上面一列是「Speclink／我的技能」與給哪一種 agent；左邊的技能用指令名（discuss、apply），分組有色點，右邊寫能搭配幾個，「專案」組收成一行；選了之後右邊用中文說明用途；下方是指令預覽
- **cut 6 `restyle-herd-settings-and-dialogs`**: 設定、專案設定與其他對話框照設計稿
  - 設定：左欄換成設定的分類，上面有返回與搜尋設定，右邊是內容；Esc 照舊離開。設定開著時看不到 agent 清單，誰在等改由系統通知與 Dock 的數字提醒。沒有內容的「伺服器」不列
  - 專案設定：保留上方一列，「專案設定」標成選取，分類在主區左邊；按其他頁或 Esc 就離開，沒儲存的修改照舊先問
  - 加入專案：多列出 Speclink Desktop 開過的專案，寫出有沒有 Speclink、有幾個 agent 在跑；按鈕寫出要加入幾個
  - ⌘K 搜尋：下方一列寫出按鍵，拿掉關閉按鈕
  - hc 有新版時，右下角多一張提示卡，有「更新」「改了什麼」「知道了」；左欄下方那一行照舊
  - 第一次開啟：先列出 hc、speclink 與找到的 agent，再給使用者看要寫入的內容；寫到哪幾種 agent 照舊可以選
**Rationale**: 使用者要的是「看起來和設計稿一樣、用起來和 Speclink 是同一家」。排版跟設計稿、元件跟共用的那一套，兩件事就不衝突；設計稿的文字也寫兩邊用同一套元件、看板改一次兩邊都更新，所以圖上簡化的卡片不照抄。現況的元件幾乎都已經共用，工作量在排版，因此依畫面切，每一個做完都能截圖對照；標記最小、每天都會碰到，排第一。
**Rejected alternatives**:
- 看板卡片照設計稿的圖簡化 — 會和 Desktop 分成兩種卡片，也少掉審查與驗證的章
- 終端機卡照設計稿改 — 使用者要維持現在的樣子
- 保留設計稿和規格抵觸的四處、不改規格 — 使用者要求和設計稿完全一樣
- 拖曳時仍要求終端機 80 欄 — 預設視窗下右欄最多約 436，等於不能拖
- 技能跳窗同時留著「交給現有 agent」的清單 — 設計稿沒有，點進 agent 再放到輸入框做得到同一件事
- 只改規則、不修 hook — 網址是 hook 貼上去的，agent 照規則改標之前仍然是錯的
- 只有一層縮排 — agent 開的 agent 還會再開終端機，分不出是誰開的
- 全部做成一個變更 — 任務與審查面過大
**Deferred**:
- 團隊的伺服器、設定的「伺服器」分類、介面語言 — 前案定在第四步，拆的時候另開討論
- 手動驗收判斷「這台電腦測不了」 — 前案已否決，app 無從得知
- 左欄拖曳調寬 — 使用者只要求終端機與右欄之間
**Capture to**: proposal | design | spec | tasks
**Next**: /speclink-propose --from-discussion herd-match-design
