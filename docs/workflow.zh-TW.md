# 完整 SDD 工作流

**繁體中文** · [English](workflow.md)

這份文件說明 Speclink 的每一站：做什麼、用哪個技能、什麼時候可以跳過、怎樣算完成、完成後去哪裡。

第一次用，先照 [Local Repo 入門](getting-started.zh-TW.md)走一輪。想知道某項能力現在能不能用，查[專案能力狀態](product-status.zh-TW.md)。

## <a id="mental-model"></a>整體流程

```text
baseline? → discuss?/improve? → propose → apply ⇄ ingest → (quality? | review? ∥ verify?) → archive
                                            ↑
                                    閒置後續作：先 drift

worktree：apply-with-worktree ⇄ ingest → (quality? | review? ∥ verify?) → worktree-merge → archive
      或：apply-with-worktree ⇄ ingest → worktree-merge → (quality? | review? ∥ verify?) → archive

工具：validate / analyze / audit / commit / config / manual / lookup / trace / plan
```

- 帶 `?` 的站是選用的。
- `propose → apply → archive` 是每個變更都會走的主線。實作途中需求改變，就在 `apply` 與 `ingest` 之間來回。
- 封存前有兩道選用的品質關卡：`review` 看程式碼寫得好不好，`verify` 看交付是否符合規格。兩道互不依賴，依風險決定要跑哪幾道。低風險的變更兩道都跳過也可以。
- 工具類的站在需要時才用，不是每個變更都要經過。

桌面 app 把這條路線畫成看板：討論、提案中、進行中、已就緒四欄，每張卡片就是一個變更或一份討論。已封存的變更在另一個頁面。

![Speclink 桌面 app 的看板，分成討論、提案中、進行中與已就緒四欄](assets/screenshots/zh-TW/desktop-board.png)

## <a id="entry"></a>從哪一站開始

依序問下面的問題，第一個答「是」的就是入口：

| 問題 | 入口 |
| --- | --- |
| 只是想了解某件事，沒有要做決定？ | 直接問 Agent，不要建討論記錄。 |
| 既有程式還沒有任何規格？ | 先 `baseline`。它只描述現在的行為，不建立變更。 |
| 已經有相關的變更？ | 繼續實作用 `apply`；新的背景會改到文件，用 `ingest`。 |
| 變更停了一陣子，規劃時的假設可能已經不對？ | 先 `drift`，再依結果回 `apply` 或 `ingest`。 |
| 想改善程式碼，但講不出要改哪裡？ | `improve`，請模型掃描並提出候選。 |
| 新需求已經清楚？ | 清楚就 `propose`；還要取捨就 `discuss`。 |

## <a id="stage-types"></a>站的種類

| 種類 | 站 | 說明 |
| --- | --- | --- |
| 主線 | `propose`、`apply`、`ingest`、`archive` | 變更從規劃、實作、更新需求，到合併進正式規格。 |
| 視情況 | `baseline`、`discuss`、`improve`、`drift`、worktree 流程 | 既有程式第一次建規格、需求要收斂、停了一陣子再繼續，或要平行推多個變更時才用。 |
| 品質關卡 | `review`、`verify`、`quality` | 封存前的兩道選用檢查，各自記工單、蓋章。 |
| 工具 | `validate`、`analyze`、`audit`、`commit`、`config`、`manual`、`lookup`、`trace`、`plan` | 檢查文件、安全檢查、提交、設定、手冊、查規格、溯源與執行順序。 |

## <a id="how-to-call"></a>怎麼呼叫

| 層 | 負責什麼 | 例子 |
| --- | --- | --- |
| 技能 | 寫給 Agent 讀的流程知識：什麼時候讀什麼、怎麼產生與檢查文件、什麼時候停下來問你。 | Claude、GitHub Copilot 與 Cursor `/speclink-propose`、Codex `$speclink-propose`、pi `/skill:speclink-propose` |
| `speclink` CLI | 真正執行動作的命令列。本地與遠端都用它。 | `speclink status --change add-csv-export` |
| 引擎 | 執行動詞的程式：讀規格、跑流程、把結果寫回去。本機專案由 CLI 裡的引擎執行；遠端專案由 Server 上的引擎執行，CLI 經 HTTP 把動詞送過去。 | 內建在 CLI 裡；遠端專案時在 Server 上（示範用 server，或內嵌了引擎的宿主） |

下面的技能名都用 Claude 的寫法，GitHub Copilot 與 Cursor 的寫法相同。Codex 把開頭的 `/` 換成 `$`，也可以輸入 `/skills` 從清單挑。pi 把開頭的 `/` 換成 `/skill:`。`analyze` 是例外：只有 Claude 有這個技能，Codex、GitHub Copilot、pi 與 Cursor 直接用 CLI。

升級 Speclink 之後，執行 `speclink update` 重新產生技能檔。

### <a id="skills-read-through-verbs"></a>技能透過動詞讀規格

技能的步驟常常要讀規格：變更的提案、任務清單、正式規格。技能不直接開檔案，而是執行動詞，例如 `speclink artifact cat proposal --change <名稱>` 或 `speclink show <capability> --item-type spec`。

原因是遠端專案的 checkout 裡沒有規格檔，規格由 Server 持有。同一個步驟有兩種讀法，結果不同：

- **用路徑讀**：技能去開規格資料夾底下的檔案。本機專案找得到。遠端專案的 checkout 裡沒有這個檔案，這一步就失敗。
- **用動詞讀**：技能執行 `speclink` 的動詞。本機專案由 CLI 讀 repo 裡的檔案；遠端專案由 CLI 經 HTTP 向 Server 取得內容。兩種專案拿到的輸出相同。

![一個技能步驟要讀正式規格的兩條路：用路徑讀，在遠端專案的 checkout 找不到檔案；用動詞讀，CLI 經 HTTP 向 Server 取得內容](assets/figures/zh-TW/skill-path-vs-verb.svg)

所以技能用動詞讀，同一套流程在本機專案與遠端專案都走得通。寫入也一樣走動詞，例如用 `speclink new artifact` 寫回文件。有兩個例外：`baseline` 直接寫正式規格檔，`manual` 直接寫手冊頁，所以這兩支在遠端專案目前不能用（`manual` 的導覽可以）。

遠端專案的技能檔由 Server 提供：連上之後執行 `speclink update` 取得，見 [Remote 入門](remote-getting-started.zh-TW.md)。

## <a id="stages"></a>各站說明

每一站用同樣的格式：第一句是用途，下面的清單是細節。

### <a id="baseline"></a>baseline：建立規格基準

從現有的程式碼與測試，為系統現在的行為建立正式規格。舊稱 onboard。

- **什麼時候用**：既有專案剛導入 Speclink、還沒有規格，或只想補上沒涵蓋的能力。**跳過**：已經有足夠的規格，或你要寫的是新需求。
- **輸入 → 產物**：README、程式入口、原始碼、測試、`speclink/config.yaml` 的專案說明與產出規則，以及你確認過的 capability 清單 → 直接寫進 `speclink/specs/<capability>/spec.md`，不建立變更。
- **技能**：`/speclink-baseline [範圍]`
- **底層 CLI**：沒有 `speclink baseline` 指令。Agent 寫完規格後，用 `speclink validate --specs --all --strict` 檢查。
- **完成**：你確認了能力的邊界，每份規格都有程式碼證據，strict 檢查通過。
- **下一步**：新需求走 `propose`；還模糊就先 `discuss`。
- **出狀況**：發現既有規格要改，不要在 baseline 裡改，另開一個變更。

baseline 寫需求時，照 propose 一節[規格怎麼寫](#propose)的前三條寫法。它只記錄現況，需求裡本來就沒有歷史可寫。

### <a id="discuss"></a>discuss：討論

把需要取捨的問題一輪一輪談清楚，留下有來源的結論。

- **什麼時候用**：需求模糊、有好幾個合理做法、需要做決定。**跳過**：只是想了解某件事；或需求已經清楚，直接 `propose`。
- **輸入 → 產物**：一個主題，或一份文件的路徑（自己寫的計畫、plan mode 的產出）→ `speclink/discussions/<slug>.md`，含背景、每一輪與結論。
- **技能**：`/speclink-discuss <主題或文件路徑>`。開場會先搜尋舊討論，不重提已否決的方向。
- **底層 CLI**：`speclink discuss new`、`context`、`add-round`、`conclude`、`search`。
- **完成**：結論寫明決定、理由、否決的方案、暫緩的事與下一步。
- **下一步**：見[討論結論怎麼走](#discussion-outcomes)。
- **出狀況**：已經談出內容的討論，寫結論後封存。什麼都還沒談出來，才用 `speclink discuss discard` 刪掉。

**假設與提問怎麼講**：技能的每條假設都附三項：做法、依據、猜錯的後果。對話用語是 `plain`（預設）時，依據講產品現在怎麼運作，不講檔案路徑或函式名；設成 `technical` 時，依據寫出檔案路徑。不論哪一種，精確的位置都寫進討論記錄；`plain` 時，你在對話裡問「在哪裡」，技能才講出來。主題會在程式裡多出一個新的部分時，技能照樣檢查它該放在哪裡、是不是只在轉手，答案寫進記錄；`plain` 時對話裡只講結論：會不會多出一個新的部分、它負責什麼、不做會怎樣。設定方法見[技能怎麼跟你說話](configuration.zh-TW.md#conversation)。

**結論規劃了好幾刀**：每一刀會變成一個變更，`propose` 一次寫完。只有內容現在還寫不出來的刀才先等：技能在那一刀的細節加一行 `**Waits for**: <等什麼>`，並在給你看結論時列出來。

| 情況 | 先等嗎 |
| --- | --- |
| 內容取決於還沒做的實測結果、你試用前一刀之後的決定，或外部套件與服務的發版 | 先等 |
| 你想先看前幾刀的提案，再寫後面的 | 先等，寫明你要看哪幾刀 |
| 要等前一刀做完才能開工 | 不等，提案照樣先寫 |
| 會改到前一刀也會改的檔案或需求 | 不等，提案照樣先寫 |

等的條件成立之後，執行 `/speclink-propose --from-discussion <slug>` 並說出要寫哪一刀。不必為了拿掉這一行重新下結論。

在桌面 app 的看板點一則討論，會開啟它的詳情頁。左欄文件樹列出結論、討論過程、背景與衍生變更四份文件；沒有分段的舊討論只有一份「記錄」。

![討論的詳情頁，左欄是文件樹，中間是結論](assets/screenshots/zh-TW/desktop-discussion.png)

### <a id="improve"></a>improve：找改進點

請模型掃描程式碼，提出可以改進的候選，寫成一份討論。

- **什麼時候用**：想改善程式碼，但講不出要改哪裡。**跳過**：你已經知道要改什麼，那是 `discuss` 或 `propose` 的題目。
- **限制**：只有你可以發起，模型不會自己跑。它只產生討論記錄，不改程式碼。
- **輸入 → 產物**：你指定的方向（最好有），或依 Git 歷史的熱點推測範圍 → 一份標記為改進討論的討論記錄，每個候選附檔案、問題、解法、好處與建議強度。
- **技能**：`/speclink-improve [範圍]`
- **底層 CLI**：`speclink discuss new <主題> --kind improve`，之後和 `discuss` 相同。
- **完成**：候選都列出來，你挑一個談完，結論也寫下了。候選全部不採用也要寫結論並封存，下次掃描才不會重提。
- **結論規劃了好幾刀**：先等的標記和 [`discuss`](#discuss) 用同一套規則。
- **下一步**：採用的候選走 `propose`；全部不採用就封存討論。
- **出狀況**：模型重提已否決的候選時，會指出是哪一份討論否決的。

### <a id="propose"></a>propose：提案

建立一個可以交給實作的變更。

- **什麼時候用**：需求已經清楚，或一份已寫結論的討論要變成完整提案。**跳過**：只是問問題、只要整理現有規格（用 `baseline`），或變更已經存在只需要更新（用 `ingest`）。
- **輸入 → 產物**：需求描述、討論（`--from-discussion <slug>`）或一份文件（`--from-doc <path>`）→ `proposal.md`、delta 規格、`tasks.md`，需要時加上 `design.md`。實際要哪幾份，由產出流程決定。
- **技能**：`/speclink-propose <變更名稱>`。寫完文件後，它會跑 `analyze` 修正問題（最多兩輪），再跑 `validate`，最後用 `speclink change depends` 記下這個變更要等哪些變更先做完。
- **底層 CLI**：`speclink new change`、`instructions`、`new artifact`、`analyze`、`validate`、`change depends`。
- **完成**：`speclink status --change <名稱>` 顯示開工需要的文件都完成，`validate` 通過。
- **下一步**：由你決定何時 `apply`。
- **出狀況**：需求還不清楚，回 `discuss`。

**一次寫完結論的各刀**：討論的結論規劃了好幾刀時，`/speclink-propose --from-discussion <slug>` 在同一次執行裡寫完。

- **先收上次的尾**：上次執行建立了變更、文件卻沒寫完時，先接著寫完，不會重新建立。
- **寫哪幾刀**：你沒有指名時，寫完所有沒有標先等的刀，不會問你要寫幾刀。你指名時，只寫那幾刀。剩下的刀都標著先等時，技能列出每一刀在等什麼，問你一次哪幾刀現在寫得出來。
- **怎麼寫**：技能先把各刀的變更一個一個建好，再照刀的順序一份一份寫文件。某一刀要用到後面那一刀的決定時，先寫後面那一刀。
- **前面的刀還沒建立變更**：你只指名後面的刀時，提案照樣寫完，收尾會說明這個前後關係還沒記錄。之後寫前面那一刀時補記。
- **某一刀寫不成**：缺少必要的事實，或修正後仍通不過 `validate` 時，只停下那一刀和依賴它的刀，其他刀照常寫完。
- **改到同一條需求**：寫規格之前，技能先查其他還沒封存的變更有沒有在改同一條需求，結論沒有分刀時也會查。有的話，以那個變更的新內文為底，並記下它要先做完。封存會用後面的內文取代整條需求，這樣才不會蓋掉前面的修改。
- **寫完之後**：技能先核對各份提案的名稱與範圍有沒有矛盾。接著回報每個變更的摘要、先等的刀在等什麼、沒寫完的刀與原因，最後列一次執行順序。
- **中途停下**：對同一份討論再跑一次，就會先接著寫完。

**完成時回報什麼**：收尾摘要列出變更名稱與位置、產出流程、建立的文件與檢查結果，再加四項：

- 會改變的行為：使用者或呼叫者會看到的不同，一項一行。不改規格的變更會寫明不改變任何已承諾的行為。
- 不做什麼：設計文件的 Non-Goals，沒有設計文件時取提案的。
- 沒決定的問題：設計文件的 Open Questions 有幾題，三題以內逐題列出。
- 要你親手做的事：每一項標著 `[M]` 的任務在做什麼。

這四項取自剛寫好的文件。沒有內容時會明講沒有，不會省略。`plain` 與 `technical` 都會報，差別只在說法。

**規格怎麼寫**：propose 與 ingest 寫規格時，`speclink instructions specs` 給的說明列出四條寫法：

1. 一條需求只講一件事。
2. 第一句用短句講行為。
3. 條件用清單列，對照用表格。
4. 「以前是怎樣、為什麼改」寫在設計文件，不寫在需求裡。

- 只管這次新寫的需求，以及修改既有需求時新增或改動的文字。既有的需求不回頭改，也不為了第一條去拆。
- 指令、旗標、欄位名、檔名與數值照樣寫。改的是結構，不是用詞。
- 這是寫法的指引，不是檢查項：不照寫法寫的規格，`validate`、`analyze` 與封存的結果都一樣。
- 用 `speclink schema fork` 複製出來的自訂產出流程不會跟著更新。要用這四條寫法，請自己把這一段加進它 `schema.yaml` 裡 specs 的 `instruction`。
- 遠端專案的說明由 Server 產生：Server 升級到帶這四條寫法的版本之後，遠端專案才會拿到。

### <a id="apply"></a>apply：實作

照任務清單實作，每完成一項就勾掉。

- **什麼時候用**：開工需要的文件都齊了。**跳過**：文件還沒齊、需求正在變，或變更停了一陣子還沒跑 `drift`。
- **輸入 → 產物**：提案、規格、設計（如果有）與任務 → 程式碼與測試的修改、勾好的任務，以及每項任務動到哪些檔案的證據。本機專案的證據寫在 `speclink/changes/<名稱>/.evidence.json`，跟著變更一起提交；遠端專案的證據存在 Server。兩者都用 `speclink evidence show <名稱>` 讀。
- **技能**：`/speclink-apply <變更名稱>`
- **底層 CLI**：開工前先跑 `speclink plan`，被其他變更擋住就停下來。接著 `speclink review prepare`（記下品質關卡要用的起點）與 `speclink in-progress add`。實作時用 `speclink instructions apply --change <名稱> --json` 取得背景，每完成一項跑 `speclink task done --change <名稱> <編號>`。
- **完成**：每項任務的行為與該過的測試都通過，而且程式任務都做完：`speclink instructions apply --change <名稱> --json` 的 `progress.codeRemaining` 是 0。標著 `[M]` 的手動任務由你親手做，做完後可以自己勾，也可以告訴 Agent 代勾；你沒說之前，Agent 不會勾。還有手動任務沒勾時，`state` 會停在 `ready`。
- **下一步**：依風險決定要不要跑品質關卡，然後 `archive`。需求改變就先 `ingest`。
- **出狀況**：
  - 勾錯或實作回滾：`speclink task undone --change <名稱> <編號>`。
  - 誤開工而且還沒動任何東西：`speclink in-progress remove <名稱>`，退回提案中。
  - 不做了：`speclink discard <名稱>`，開工後要加 `--force`。

**開工前核對規格**：提案寫好之後，別的變更可能先封存，改了同一條需求。技能在做第一項任務之前跑 `speclink validate`，再比對這個變更建立當天或之後更新過的正式規格：

- 沒有過期：不輸出訊息，直接開工。
- 正式規格多了內容，這個變更沒有寫到：補進這個變更的 delta 規格，用一行告訴你補了哪幾條，然後從頭再核對一次。正式規格不會動。
- 兩邊的寫法矛盾：列出兩邊，問你以哪一邊為準。你回答之前不會開工。
- 要修改的需求已經不存在，或要新增的名稱已經有了：顯示錯誤，讓你選擇先跑 `ingest` 更新，或停止。

實作期間，變更的詳情頁最好用：左欄文件樹列出提案、設計、任務、規格與排程；有未結的審查或驗證工單時，另會出現「審查」「驗證」。「狀態」區的「任務進度」列就是 `speclink task done` 的結果。

![變更的詳情頁，左欄是文件樹，中間是提案內容](assets/screenshots/zh-TW/desktop-change-detail.png)

### <a id="ingest"></a>ingest：更新需求

把新的需求、計畫或討論結論，併進已經存在的變更。

- **什麼時候用**：實作途中需求或背景改變，或一份討論的結論要併進既有變更。**跳過**：只是繼續實作、文件不用改（用 `apply`）；還沒有變更（用 `propose`）。
- **輸入 → 產物**：既有的變更，加上對話內容或一份計畫檔 → 更新後的提案、設計、規格與任務。已完成的任務不會被改寫。
- **技能**：三種寫法。
  - `/speclink-ingest <變更名稱>`：技能用目前對話的內容，更新這個進行中的變更。技能不會再問你要更新哪一個。
  - `/speclink-ingest`：用目前對話的內容。要更新哪個變更，技能會從對話判斷或問你。
  - `/speclink-ingest <計畫檔>`：用一份計畫檔。參數同時是進行中的變更名稱和計畫檔名稱時，技能用變更；要用計畫檔，請寫完整路徑。
- **底層 CLI**：`speclink instructions <artifact> --json`、`analyze`、`validate`。討論併入時，內容寫進去之後再跑 `speclink discuss seal <slug> <變更名稱>`。
- **完成**：新背景都反映到受影響的文件，已完成的任務沒被改寫，`analyze` 與 `validate` 通過。有 link 的話也已經 seal。
- **下一步**：回 `apply`。
- **出狀況**：不要先 seal 再補內容。seal 代表內容已經寫進去了。參數打錯時，技能會說明兩件事：參數不是進行中的變更，也找不到同名計畫檔。訊息也會提醒你：要指定變更，參數只寫變更名稱，說明放在對話裡。然後技能會停下，不改任何文件。

**完成時回報什麼**：收尾摘要多報和 propose 相同的四項，但第一項只講這次更新後多了、改了、少了哪些行為。這次只改了任務或設計、規格差異沒有變時，會寫明這次更新沒有改到行為。要你親手做的事只列還沒完成的 `[M]` 任務。

### <a id="drift"></a>drift：檢查漂移

檢查一個停了一陣子的變更，和現在的程式碼差多遠。

- **什麼時候用**：變更暫停後要繼續，或懷疑別人的 commit 改到同一塊。**跳過**：一路連續在做，基準沒變。變更建立超過 5 天，而且最近 3 天沒有人動它，`apply` 會建議先跑 drift。
- **輸入 → 產物**：變更的文件、Git 歷史、目前的程式碼與證據 → 一份報告：漂移程度（light、medium、heavy）、失效的參照、任務衝突，以及一個建議的下一步。
- **技能**：`/speclink-drift <變更名稱>`
- **底層 CLI**：`speclink drift <變更名稱> --json`
- **完成**：報告列出時間差、失效參照、任務衝突與建議，你選好了下一步。
- **下一步**：light 回 `apply`；medium 用 `ingest` 更新計畫；heavy 建議用 `speclink archive <名稱> --skip-specs` 收掉重來，也可以先試 `ingest`。
- **出狀況**：看不懂的外部修改先保留，不要用重置或覆寫解決。

### <a id="worktree"></a>worktree：平行實作

同時推多個互不相干的變更，每個變更在自己的 git worktree 裡做，彼此不干擾。

- **什麼時候用**：手上有兩個以上互不衝突的變更。**跳過**：只有一個變更，或幾個變更會改到同一批檔案（排隊做比較快）。
- **前置**：先開啟 worktree 設定：`speclink workflow-config set worktree true`。兩個 worktree 技能只在設定開啟時才會產生。
- **輸入 → 產物**：一個可以開工的變更 → 一個 worktree 與分支。實作與提交在裡面完成。提交後分支會先追上主分支，之後合併就是直線前進（fast-forward）。
- **技能**：`/speclink-apply-with-worktree <變更名稱>`，收尾用 `/speclink-worktree-merge <變更名稱>`。一次只處理一個變更；要平行就另開視窗，每個 session 各跑一個。
- **底層 CLI**：`speclink plan` 判斷哪些變更可以並行；`speclink list` 用 `[worktree]` 標出在 worktree 裡的變更。品質關卡的起點由技能代為移動：分支追上主分支後跑 `speclink review prepare <change> --base <commit>`；合併時跑 `speclink review prepare <change> --base <commit> --from <worktree-path>`，同時把品質關卡的快照帶進主 checkout。
- **完成**：worktree 裡的任務做完、變更已提交。接著品質關卡有兩條路：
  - 沒有未完成的手動任務：在 worktree 裡跑品質關卡，提交蓋章的異動，再跑 `worktree-merge`。
  - 還有手動任務沒做，或想在蓋章前先看到 CI 結果（worktree 分支只在你的電腦上，CI 看不到）：先跑 `worktree-merge`，再到主 checkout 跑品質關卡。

  `worktree-merge` 把分支併回主分支、回報落地（見 [commit](#commit) 的說明）、把品質關卡的起點帶進主 checkout，並清掉 worktree。
- **下一步**：回主 checkout 執行 `archive`。封存只能在主 checkout 跑，在 worktree 裡會被拒絕。
- **出狀況**：worktree 裡的 `tasks.md` 和主 checkout 的是兩份，只改 worktree 那份。用舊版 worktree-merge 技能合併的變更，主 checkout 沒有起點：跑品質關卡時，用 `--base` 指定一次變更第一個 commit 的上一個 commit。現在的合併技能會在合併時寫入起點，不管 apply 用的是哪一版技能。

### <a id="quality"></a>quality：兩道關卡一起跑

同一個變更要跑兩道品質關卡時，用它一次安排好。

- **什麼時候用**：改動大，程式碼品質與是否符合規格都在意。**跳過**：只想跑一道，直接用 `/speclink-review` 或 `/speclink-verify`。
- **輸入 → 產物**：程式任務都完成的變更 → 兩張工單（`review.md`、`verify.md`），最後是兩枚章。
- **技能**：`/speclink-quality <變更名稱>`
- **底層 CLI**：`speclink review` 與 `speclink verify` 的 `scope`、`add-round`、`show`、`stamp`。
- **完成**：兩道都先檢查、先不蓋章，每一輪停下來等你決定：全修、修到乾淨、挑著修，或不修。你說可以了，才依序蓋章：先審查，再驗證。
  - 你決定之前，技能會逐筆列出修正要新增哪些任務、改哪些需求。
  - **全修**：技能修好全部問題，也會更新文件、做完新任務，你不用自己跑 `ingest` 或 `apply`。修完再檢查一次，然後停下。
  - **修到乾淨**：技能自動重複修正與檢查，中間不問你，每一輪給你一段摘要；新增任務與修改需求也包含在內。有必修問題時才有這個選項；你先前決定不修的問題不算，技能也不會去修。沒有必修問題後，技能停下來等你決定。
  - **先複驗已修好的部分**：修正做到一半停下來時才有這個選項，例如要等你選做法、要你親手處理，或更新文件被拒。技能先檢查已經修好的部分，還沒處理的問題留在工單裡。
- **下一步**：`archive`（worktree 流程先 `worktree-merge`）。
- **出狀況**：沒有問題的一輪也會停下來，不會自己蓋章或封存。「修到乾淨」遇到這些情況會提早停下：同一個問題有兩種修法要你選、修正需要標著 `[M]` 的手動任務、更新文件或切換產出流程被拒、變更文件的檢查一直不通過、建置或測試一直失敗、發現與修正無關的嚴重問題、某一道關卡的必修問題沒有變少，或有 CRITICAL 問題修不了。一筆修正做到一半，而你說不要它，或說不做它的手動任務時，技能會還原它的修改，把它新增的任務都改寫成已撤回再勾選，其他修正就能繼續檢查和蓋章。你沒有說不做的 `[M]` 任務會保持未勾。檢查途中不要提交，提交會讓修改離開檢查的範圍。

### <a id="review"></a>review：審查

檢查程式碼寫得好不好，發現的問題分級記在工單裡。

- **什麼時候用**：改動大、跨模組，或是會長期維護的程式碼。**跳過**：低風險的小改動。跳過是正當選擇，不是欠帳。
- **輸入 → 產物**：從 apply 開工時記下的起點到現在的修改 → `review.md` 工單。問題分 CRITICAL、WARNING、SUGGESTION 三級。判準是 repo 自己的慣例文件，加上常見的程式碼壞味道與找 bug。
- **技能**：`/speclink-review <變更名稱>`
- **底層 CLI**：`speclink review prepare`（`--base` 與 `--from` 移動起點，worktree 技能會用到）、`scope`、`add-round`、`show`、`stamp`、`discard`。
- **完成**：程式任務都完成，最後一輪沒有必修問題（CRITICAL、WARNING），就可以蓋章。SUGGESTION 不擋章。
- **下一步**：也要跑 `verify` 就接著跑，否則 `archive`。
- **出狀況**：有必修問題但你決定接受，用 `speclink review stamp --accept` 帶著問題蓋章。修正需要新增任務或修改需求時，技能會先列出來再問你；你選擇修正後，它在同一次執行內更新文件、做完任務，再檢查一次。

### <a id="verify"></a>verify：驗證

逐條對照這個變更的規格，判斷交付是否符合。

- **什麼時候用**：規格條款多，或符合規格本身就是交付重點。**跳過**：低風險的小改動。
- **輸入 → 產物**：變更的全部文件，以及凍結下來的修改內容 → `verify.md` 工單。
- **技能**：`/speclink-verify <變更名稱>`。任務還沒做完時也能跑，當作進度盤點。
- **底層 CLI**：`speclink verify scope`、`add-round`、`show`、`stamp`、`discard`。
- **完成**：程式任務都完成，最後一輪沒有必修問題。SUGGESTION 不擋章。
- **下一步**：`archive`。
- **出狀況**：第一輪做完整檢查。之後每一輪只看上一輪沒解決的問題，以及修正造成的新問題。必修問題每一輪都要變少；沒有變少就以「未通過」停下，保留工單、不蓋章。修正需要新增任務或修改需求時，技能會先列出來再問你；你選擇修正後，它在同一次執行內更新文件、做完任務，再檢查一次。

### <a id="quality-rules"></a>品質關卡的共同規則

| | `review` 審查 | `verify` 驗證 |
| --- | --- | --- |
| 回答的問題 | 程式碼寫得好不好 | 交付是否符合規格 |
| 看什麼 | 修改的程式碼，對照 repo 慣例 | 變更的規格，逐條對照修改 |
| 產物 | `review.md` 工單 | `verify.md` 工單 |
| 蓋章順序 | 先 | 後 |

- **前提**：只看程式任務。標著 `[M]` 的手動任務沒勾，也可以檢查與蓋章；但封存前要完成。
- **兩道都跑時，先修完再一起蓋**：章記錄的是範圍內檔案的內容。先蓋的章會被另一道關卡的修正弄成「其後有變動」。
- **蓋章會消耗工單**：蓋章時，同一次寫入會寫上章，並刪掉工單（`review.md`、`verify.md`）。所以已蓋章的變更封存後沒有工單檔，蓋章後 `show` 回報「沒有工單」是正常的。本地模式的工單文字只留在 Git 歷史；遠端模式蓋章後讀不回工單文字。
- **只有沒結的工單會跟著封存**：要用 `--carry-review` 或 `--carry-verify` 明確帶走。
- **蓋章後檔案又被改**：卡片顯示「已審查·其後有變動」或「已驗證·其後有變動」，封存也會被擋。工單在蓋章時已經刪掉，所以重新蓋章要從第一輪重跑；兩道都蓋過章時，兩道關卡都要從第一輪重跑。
- **先把最新的主分支合進來，再跑關卡**：主分支前進時若改到這個變更範圍內的檔，而你在蓋章後才合進來，即使沒有衝突，章也會失效，又得從第一輪重跑。做法：先 commit 這個變更的檔（含新檔），再 rebase 或合併主分支；接著用 `speclink review prepare <變更名稱> --base <新的分岔點>` 把關卡的起點移到新的分岔點，否則第一輪會把主分支的修改算成這個變更的。要先 commit，是因為沒 commit 的檔會被 `prepare` 當成開工前就有的修改。
- **專案有 CI 時，先等 CI 在所有平台通過再蓋章**：章記錄的是範圍內檔案的內容。蓋章後為了讓 CI 通過再改任何一行，章都會失效。
- **封存遇到沒結的工單會被擋**：回去蓋章、用 `discard` 放棄這道關卡，或用 `--carry-*` 帶著走。

卡片與系統匣面板上，審查章與驗證章並排顯示，審查在前。系統匣面板從 macOS 選單列的 Speclink 圖示打開，不開主視窗也能看到各專案的變更與品質關卡。

<img src="assets/screenshots/zh-TW/desktop-tray.png" width="280" alt="Speclink 系統匣面板，依提案中、進行中、已就緒與討論分組列出變更" />

### <a id="archive"></a>archive：封存

把 delta 規格合併進正式規格，並把完成的變更移進封存區。

- **什麼時候用**：任務全部完成（含 `[M]` 手動任務）、文件檢查通過、假設沒有過期，而且選擇要跑的品質關卡都結束了。**跳過**：還有任務沒做完、`validate` 沒過，或需求還在變。
- **輸入 → 產物**：可以封存的變更 → 更新後的正式規格，以及 `speclink/changes/archive/<日期>-<名稱>/`。
- **技能**：`/speclink-archive <變更名稱>`。封存前會依 `plan` 提醒封存順序，封存後點名下一個可以開工的變更。
- **底層 CLI**：`speclink archive <名稱>`。可以一次列多個名稱，或用 `--all` 封存所有可以封存的變更。遠端一次只能封存一個。
- **完成**：指令成功，印出合併進正式規格的統計，變更已移進封存區。如果變更來自一份已寫結論的討論，而且它是那份討論最後一個還沒封存的變更，討論也會一起封存（討論標了 `hold` 的除外）。
- **下一步**：用 `/speclink-commit` 或你自己的方式提交。
- **出狀況**：
  - 不要用 `--no-validate` 或 `--mark-tasks-complete` 跳過沒做完的事。
  - 規劃時的假設已經過期：回 `drift` 或 `ingest`，不要硬封存。
  - 被章失效或沒結的工單擋下：見[品質關卡的共同規則](#quality-rules)。

**選項與摘要**：

- 技能要你做選擇時（必要的文件沒完成、任務沒做完、封存順序的提示、規格差異不完整），每個選項都附一句選了會怎樣，建議的選項排第一個。例如任務沒做完時選「照樣封存」，封存會先停下；你再同意把全部任務標成完成，才會封存。
- 封存成功的摘要多一項「從現在起是正式規格的行為」：依規格分組，一條需求一行，標出新增、修改、移除或改名。沒有規格差異時，寫明這次封存沒有改變正式規格；略過規格同步時，寫明規格沒有更新。

封存後的變更與討論都在桌面 app 的「已封存」頁，分成已封存的變更與已封存的討論兩個分頁。

已封存的變更列表上方有「流程成本（中位數）」摘要，列出全部已封存變更的中位數：文件行數（附 P90）、任務數、建立到封存的天數，以及品質關卡輪數。每個數字都標出用了幾筆變更。搜尋不會改變摘要。小時數與輪數只有這個版本之後封存的變更才有。遠端模式不顯示這個摘要。

![桌面 app 的已封存頁，分成已封存的變更與已封存的討論兩個分頁](assets/screenshots/zh-TW/desktop-archived.png)

### <a id="validate"></a>validate：格式檢查

檢查變更或規格的格式、必要段落與規則。封存時會被拒收的 delta（目標需求不存在、撞名、少宣告移除的 scenario），也會在這裡提早抓出來。

- **什麼時候用**：提案完成、文件更新後、封存前。交付前不要跳過。
- **技能**：沒有獨立技能，`propose`、`ingest` 與 `archive` 會呼叫它。
- **CLI**：`speclink validate <名稱>`；檢查全部正式規格用 `speclink validate --specs --all --strict`。
- **完成**：exit code 為 0，顯示 valid。
- **下一步**：`analyze`、實作，或 `archive`。
- **出狀況**：照錯誤訊息修文件，再跑一次。

### <a id="analyze"></a>analyze：交叉比對

交叉比對提案、設計、規格與任務，找出涵蓋、一致、模糊與缺漏四類問題。

- **什麼時候用**：提案或 ingest 完成後（技能會自動跑）。它不是程式測試。
- **技能**：`/speclink-analyze <變更名稱>`（只有 Claude 有；Codex、GitHub Copilot、pi 與 Cursor 直接用 CLI）。
- **CLI**：`speclink analyze <名稱> [--json]`
- **完成**：沒有 CRITICAL；WARNING 與 SUGGESTION 看過並決定是否處理。
- **下一步**：修文件，或 `apply`。
- **出狀況**：有 CRITICAL 就先修文件，不要開始實作。

### <a id="audit"></a>audit：安全檢查

從安全的角度檢查還沒提交的程式修改：危險的預設值、型別混淆、靜默失敗。

- **什麼時候用**：碰到認證、權限、設定、外部輸入或對外介面時。`speclink/config.yaml` 設了 `audit: true` 時，`apply` 實作時也會套用精簡版的檢查。**跳過**：只改文件。
- **輸入 → 產物**：`git diff HEAD`（目前還沒提交的修改）→ 依嚴重度排序的問題清單。它不改變變更的狀態，也不是每個變更都要跑。
- **技能**：`/speclink-audit`（不帶變更名稱）
- **CLI**：沒有 `speclink audit` 指令。
- **完成**：每個問題都附位置、可能被怎麼誤用、怎麼修；或明確回報沒有問題。
- **下一步**：修正後回 `apply` 或跑測試。

### <a id="commit"></a>commit：限定範圍的提交

只挑出屬於某一個變更的檔案來提交。

- **什麼時候用**：想要一個只含單一變更的 commit。**跳過**：你有自己的提交方式。它不是每個變更都要經過的一站。
- **輸入 → 產物**：變更名稱、Git 狀態與任務證據 → 經你確認的檔案清單，以及一個 commit。
- **技能**：`/speclink-commit <變更名稱>`。也支援「先封存再一起提交」。
- **提交訊息**：主旨先照專案指引檔（例如 `CLAUDE.md`、`AGENTS.md`）寫明的提交規範；沒有寫明時用 `speclink(<變更名>): <摘要>`。技能不從過去的提交推測規範。內文固定有 `Change: <變更名>` 與 `Tasks: <完成數>/<總數> complete`，先封存再提交時多一行 `Archived: yes`，之後用變更名就找得到這個提交。你在確認時改了訊息，技能就照你改的提交。
- **CLI**：技能用 `speclink list --json`、`speclink evidence show <名稱> --json`、`speclink artifact cat`、`speclink plan` 與 Git 判斷檔案，不用 `git add .`。
- **遠端專案的 commit 只含程式碼**：規格的變動不在 checkout 裡。變更的文件與證據存在 Server，每次修改當下就已經寫到 Server，所以 commit 裡只有程式碼的檔案。本機專案的 commit 則同時含程式碼與 `speclink/changes/<名稱>/` 底下的文件。
- **提交後回報落地**：commit 成功後，技能執行 `speclink change landed <名稱> --commit <commit>`，記下這個變更的程式碼落在哪個 commit。worktree 流程裡，分支上的 commit 還不算落地，改由 `/speclink-worktree-merge` 在合併之後回報（同時用 `--branch` 記下分支）。這個動詞只記錄、不檢查：它不查 commit 在不在主分支，也不擋任何後續動作。
- **完成**：commit 只含你確認過的檔案，並回報 hash 與訊息。
- **下一步**：繼續 `apply`，或 `archive`。提交不能取代封存。
- **出狀況**：
  - 清單裡有無關的檔案就排除，不要覆寫或刪掉它們。
  - 本機專案回報落地之後，變更的 `.meta.yaml` 會多一筆還沒提交的修改。這是正常的，它會進這個變更的下一次提交。
  - 回報落地被拒絕（例如連到還沒有這個動詞的舊版 Server）：技能會轉述訊息並繼續，commit 不受影響。先封存再提交時不回報，因為變更已經封存了。

### <a id="config"></a>config：工作流設定

從程式碼整理出專案說明與產出規則，寫進 `speclink/config.yaml`，讓 Agent 寫出的文件貼合這個 repo。

- **什麼時候用**：剛導入時，或專案慣例改變後。**跳過**：預設已經夠用。
- **輸入 → 產物**：程式碼、套件設定、README 與測試 → 經你核可的 diff。
- **技能**：`/speclink-config`
- **CLI**：`speclink workflow-config show`、`set`、`context`、`rules`。欄位見[設定說明](configuration.zh-TW.md)。
- **完成**：diff 經你核可並寫入。
- **下一步**：回任何一站；之後產生的文件都會套用新設定。
- **出狀況**：寫錯就再跑一次改回來，不影響既有變更。

### <a id="manual"></a>manual：手冊

從正式規格產生給人讀的操作手冊（`speclink/manual/`），或在對話中帶你導覽系統。

- **什麼時候用**：需要一份手冊、要帶新人認識系統，或封存後想知道哪些手冊頁可能過期。**跳過**：沒有使用者面的規格，或沒人要讀手冊。
- **輸入 → 產物**：只讀正式規格，不讀 README、docs 或程式碼 → 手冊頁（含首頁與來源頁）。導覽模式不寫檔。
- **技能**：`/speclink-manual`（產生）、`/speclink-manual 導覽`（導覽）
- **CLI**：沒有 `speclink manual` 指令。桌面 app 的「手冊」頁可以瀏覽手冊。
- **完成**：摘要列出新增、重寫、沒動的頁數，以及可能過期的頁。
- **下一步**：提交手冊的修改。遠端專案目前不能產生手冊，導覽可以。

![桌面 app 的手冊頁，左欄是頁面清單，中間是內容與出處規格](assets/screenshots/zh-TW/desktop-manual.png)
- **出狀況**：手冊頁是一般檔案，刪掉或還原即可。

### <a id="lookup"></a>lookup：查規格

回答「規格現在對這件事怎麼寫、有沒有變更正在改它」。它讀正式規格、進行中的變更與討論，每一句都附來源。

- **什麼時候用**：討論、提案或驗收之前，想知道某件事現在的規定。本機專案與遠端專案都能用。
- **輸入 → 產物**：一個問題 → 對話裡的回答。每一句標出來源：正式規格（已生效）、進行中的變更（還沒生效）或討論（已決定、還沒寫成規格）。不寫任何檔案，也不讀程式碼。
- **技能**：`/speclink-lookup <問題>`
- **和 trace、manual 的分工**：`lookup` 回答規格現在怎麼寫；`trace` 回答功能怎麼來的；`manual` 產生手冊，或從頭導覽一遍。
- **下一步**：不需要。想知道某條規定怎麼來的，用 `trace`。

### <a id="trace"></a>trace：溯源

回答「這個功能怎麼來的、為什麼這樣設計」。它沿著正式規格、封存的變更、討論與程式碼往回找。

- **什麼時候用**：接手不熟的功能，或要改一個設計之前。本機專案與遠端專案都能用。
- **輸入 → 產物**：一個 capability 名稱或一個問題 → 溯源鏈：哪些變更、哪些討論、動過哪些檔案，每一段都附來源。
- **技能**：`/speclink-trace <capability 或問題>`
- **CLI**：`speclink trace <capability> [--json]`
- **查不到答案時**：問題的某一點查遍來源仍沒有答案，技能會直接說沒有找到，並列出查過的地方，不會用推測補上。
- **下一步**：要改就 `discuss` 或 `propose`。

### <a id="plan"></a>plan：執行順序

排出所有未封存變更的執行順序。

- **什麼時候用**：手上有多個變更，不知道先做哪個。技能也會自動用它：propose 收尾記下依賴、apply 開工前檢查、archive 前後提醒順序。
- **輸入 → 產物**：所有未封存的變更與宣告的依賴 → 一份順序，內容有：
  - 一波一波的順序。同一波的變更可以並行。
  - 每個變更被誰擋住。
  - 下一個可以開工的變更。
  - 兩個變更改到同一條需求時的封存順序。
- **技能**：沒有獨立技能。
- **CLI**：
  - `speclink plan [--json]`
  - 宣告依賴：`speclink change depends <變更> --on <前置變更>`（加 `--remove` 取消）
  - 調整同一欄裡的順序：`speclink change rank <變更> --before <另一個變更>`（或 `--after`）
  - 改用較嚴格的重疊規則：`speclink plan --strict-overlap`。兩個變更只要改到同一個 capability，後面的就排到下一波
  - 以上指令在本機專案與遠端專案都能用
- **下一步**：從 `next` 指出的變更開工。桌面變更詳情頁文件樹的「排程」文件與「狀態」區的「排程」列顯示同一份資訊。

## <a id="discussion-outcomes"></a>討論結論怎麼走

| 結論 | 什麼時候用 | 怎麼做 | 結果 | 下一步 |
| --- | --- | --- | --- | --- |
| 建立新變更，一次寫完 | 結論明確，想直接拿到全部文件 | `/speclink-propose --from-discussion <slug>` | 建立並連結變更，寫完開工需要的全部文件。結論規劃了好幾刀時，每一刀各建立一個變更，[一次寫完](#propose) | 文件檢查通過後，由你決定何時 `apply` |
| 建立新變更，先佔位 | 只想先建立變更，稍後再寫完整提案 | `speclink discuss promote <slug> [--name <變更名稱>]` | 建立變更，用結論（沒有結論時用主題）預填 proposal 的 Why，討論標為已轉出變更。**還不能開工** | 對這個變更再跑一次 `propose`，補齊文件 |
| 併入既有變更 | 結論要修正一個進行中的變更 | `speclink discuss link <slug> <變更>` → `/speclink-ingest <變更>` → `speclink discuss seal <slug> <變更>` | `link` 只建立來源連結；`ingest` 把內容寫進文件；`seal` 才把討論標為已轉出變更 | 回 `apply` |
| 決定不做 | 談出了內容，但結論是不做 | `speclink discuss archive <slug>` | 保留結論與理由，不建立空的變更 | 無 |

- 轉為變更不一定要等討論結束：討論還在進行時，就可以先轉出一部分。
- 一份討論可以轉出好幾個變更。結論規劃了好幾刀時，用 `speclink discuss conclude --hold` 保留討論；轉出最後一刀時加 `--last`（`discuss promote`、`new change --from-discussion` 與 `discuss seal` 都接受）。
- 最後一刀是指轉出它之後，沒有任何一刀還沒轉出，和編號無關。還有[先等的刀](#discuss)時不加 `--last`，討論會留著；等的條件成立之後，指名那一刀再跑一次 `propose`。
- 討論已寫結論、沒有標 `hold`，而且最後一個關聯的變更封存時，討論會自動一起封存。
- 討論封存錯了：執行 `speclink discuss restore <slug>`，把它搬回進行中。同一個 slug 有多份封存記錄時，搬回最新的一份；記錄的內容不變。
- 一刀拆成不同名稱的變更（提案時改了名，或拆成好幾個變更）之後仍被列為尚未轉出：執行 `speclink discuss set-cut <slug> "<刀編號>" <變更>...`，寫入實際用的名稱；舊的討論也這樣補。不要為了改名稱重新下結論：重新下結論會把這份討論轉出、還在進行中的每一個變更都標成待重新反映。
- `link` 之後不能先 `seal` 再補內容。seal 代表決定已經寫進文件了。
- 想找以前的決定：`speclink discuss search <關鍵字>` 會搜尋進行中與已封存的討論。

## <a id="recovery"></a>出狀況時

| 狀況 | 怎麼辦 |
| --- | --- |
| 轉為變更後只有 proposal 的骨架 | 對同一個變更跑 `propose`，不要直接 `apply`。 |
| 討論結論要併進既有變更 | `link` → `ingest` → `seal`，三步都要。 |
| 變更停了一陣子 | 先 `drift`；light 回 `apply`，假設過期走 `ingest`。 |
| 實作途中需求改變 | `ingest` 更新文件，再跑 `analyze` 與 `validate`，然後回 `apply`。 |
| `apply` 說缺文件 | 回 `propose` 補齊。 |
| `apply` 說被其他變更擋住 | 先做擋住它的變更，或用 `speclink change depends --remove` 取消不需要的依賴。 |
| 任務勾錯或實作回滾 | `speclink task undone --change <名稱> <編號>`。 |
| 誤開工、想退回提案中 | `speclink in-progress remove <名稱>`，只有還沒動任何東西時可以。 |
| 遠端的唯讀投影標成可能過期或被改動 | 不要直接改投影；重新取得 instructions 讓它更新。 |
| `analyze` 有 CRITICAL | 先修文件的涵蓋、一致與缺漏問題，再實作。 |
| 蓋章後檔案又被改 | 從第一輪重跑失效的關卡再蓋章；兩道都蓋過章時兩道都要重跑。 |
| 封存被沒結的工單擋下 | 回去蓋章、放棄這道關卡，或用 `--carry-*` 帶著走。 |
| 在 worktree 裡封存被拒 | 先 `worktree-merge` 回主分支，在主 checkout 封存。 |
| 封存說 delta 過期或不完整 | 回 `drift` 或 `ingest` 修正 delta，再跑 `validate`。 |

## <a id="limits"></a>目前限制

- `validate` 與 `analyze` 只檢查文件，不是程式測試，也不代表實作符合規格。實作面由品質關卡負責。
- 桌面 app 的遠端看板勾任務時，不回報動到的檔案（CLI 會）。其他限制見[專案能力狀態](product-status.zh-TW.md)。

## <a id="related"></a>相關文件

- [Local Repo 入門](getting-started.zh-TW.md)
- [Remote 入門](remote-getting-started.zh-TW.md)
- [設定說明](configuration.zh-TW.md)
- [專案能力狀態](product-status.zh-TW.md)
- [動詞與旗標契約](verb-contract.zh-TW.md)
