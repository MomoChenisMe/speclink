## Context

archive 技能的原稿是 speclink-core 的一份資產，經渲染產生各工具的技能檔。原稿已經有一種條件區塊（`SPEC_IN_CHECKOUT`）：一段文字只在規格位於 checkout、或只在不位於 checkout 時留下。內嵌宿主與連到遠端的 checkout 都屬於「不位於 checkout」。

現況：

- 原稿開頭的「Where to run it」段（封存在 main checkout 執行、linked worktree 內會被拒絕）與結尾的「Bulk archive」整段沒有條件，每一種渲染都有。worktree 的守門只在本機的封存流程裡；批次封存在連到遠端的 CLI 直接被拒絕，在內嵌宿主是 `invalid_argv`。
- 第 5 步只寫兩種失敗：封存名稱已存在、合併檢查拒絕。引擎自己的守門與宿主的執行前掛鉤都以代碼 `refused` 拒絕，技能分不出來源，也沒有寫怎麼處理。
- 第 2 步對每一份不是 `done` 的文件都警告並請使用者確認。`status --json` 的文件項目只有 `id`、`outputPath`、`status` 與被擋時的 `missingDeps`；`applyRequires` 只列直接需要的文件（spec-driven 與「不改規格」兩個內建流程都是 `tasks`）。沒有欄位說明 design 是選填的。
- 技能原稿有強調詞數量的上限守門（archive 原稿的上限是 4），技能內容改動要連動資產版本、golden 快照與資產鎖定檔。

來源是討論 embedded-host-needs-12 的第三刀。

## Goals / Non-Goals

**Goals:**

- 規格不在 checkout 的渲染不再出現對它不成立的兩段。
- 封存被拒絕時，Agent 把原因原文交給使用者並照做，不需要每個宿主各自寫提示詞。
- 沒有寫選填的文件時，封存前不多問一題。
- 規格在 checkout 裡的使用者，除了新的一段與第 2 步的文字以外，技能不變。

**Non-Goals:**

- 不新增「宿主宣告哪些旗標不能用」的渲染選項：旗標能不能用是宿主的規則，引擎不知道；宿主已經用掛鉤擋住，新的段落會寫明不自己加旗標重試。
- 不改 `archive --help`：說明是靜態文字，三種形態共用一個解析器。
- 不讓技能分辨引擎的拒絕與宿主的拒絕：兩者代碼相同，正確的反應也相同。
- 不拿掉文件完成度的警告：必要的文件沒寫完就封存，仍然值得問一次。
- 不改第 3 步（任務完成度）與三個旗標的說明。
- 不改 `status` 的人眼輸出、`isComplete` 的算法與 `applyRequires` 的內容。
- 不改其他技能。

## Decisions

### worktree 段與批次封存段包進 SPEC_IN_CHECKOUT 條件

用原稿既有的條件區塊，把「Where to run it」那一段與「Bulk archive」整段（從它的標題到段落結束）各包進「只在規格位於 checkout 時留下」的區塊。不加新的條件名稱、不加渲染選項。規格位於 checkout 的渲染逐位元不變（條件記號行不輸出）。

替代方案：新增渲染選項讓宿主列出不能用的旗標與段落。否決，理由見 Non-Goals。

### 封存被拒絕時的處理段落

在第 5 步「合併檢查拒絕」那一段之後加一段，沒有條件，每一種渲染都有。內容三件事：

1. 適用時機：封存被拒絕，而且原因不是上面兩種（封存名稱已存在、合併檢查拒絕）。拒絕來自引擎的守門或執行它的宿主的規則，技能不需要分辨。
2. 轉述：把拒絕的訊息逐字完整放在回答本文，用引用區塊；只放在問使用者的問題裡不算。
3. 行動：照訊息說的去做；不自己加旗標（`--skip-specs`、`--no-validate`、`--mark-tasks-complete`、`--carry-review`、`--carry-verify`）再試一次來繞過拒絕，旗標只在使用者選了它的時候用。

這一段的文字不用強調詞，強調詞的上限不提高。Guardrails 清單加一條對應的檢查項。

### status --json 的每份文件多 required

文件進度的計算（speclink-core 的 status 模組）替每份文件算出一個布林值：這份文件在流程定義的 `applyRequires` 裡，或是其中某一份的前置（沿著流程定義的前置關係一路往回推）時是 `true`，否則是 `false`。這只看流程定義，不看文件寫了沒有。

| 流程 | `required` 為 `true` | `required` 為 `false` |
| --- | --- | --- |
| spec-driven | proposal、specs、tasks | design |
| 不改規格（no-spec-change） | proposal、tasks | design |
| 自訂流程 | `applyRequires` 與它們的全部前置 | 其餘 |

JSON 的鍵是 `required`，放在每份文件的 `status` 之後、`missingDeps` 之前（`status --json` 的鍵照結構的順序輸出，不照字母）。序列化結構上它是選填的布林值：本機與內嵌一定有值；從舊版 Server 的回應轉回來時沒有值，輸出就沒有這個鍵。

替代方案：在報告的最上層加一份必要文件的清單。否決：技能本來就逐份看 `artifacts`，每份自己帶標示最直接。

### 技能第 2 步只確認必要的文件

第 2 步改成：`required` 為 `true` 的文件不是 `done` 時，列出它們、警告並請使用者確認；`required` 為 `false` 的文件不是 `done` 時不警告、不問。整份輸出沒有任何 `required`（舊版 Server）時，把每份文件當成必要，行為和現在相同。成功摘要裡「Archived with N incomplete artifacts」的警告只數必要的文件。Guardrails 清單的對應項同步改寫。

### 連線協定的文件項目多 required

單筆變更回應的文件項目多一個選填的 `required`（布林值，缺席時不序列化）。宿主套件的 HTTP 入口從引擎的文件進度回填；用戶端的轉換函式帶回引擎的型別，連到遠端的 `status --json` 因此和本機相同。舊版 Server 不送時鍵不出現。

### 資產版本與 golden 同步

技能原稿改動之後：升資產版本常數、更新 golden 快照與資產鎖定檔。順序照專案慣例：升版之後先建置再更新鎖定檔。本 repo 自己安裝的技能檔（.claude、.agents 底下）由 `speclink update` 重新產生，不算這個變更的證據。

## Implementation Contract

**行為**

- 以規格不位於 checkout 的設定渲染 archive 技能（連到遠端的專案；內嵌宿主的 `skills.render('archive', { specInCheckout: false, … })`）時，輸出沒有「Where to run it」段、沒有「Bulk archive」段，也沒有 `speclink archive --all` 這個字串。
- 以規格位於 checkout 的設定渲染時，這兩段照舊存在。
- 每一種渲染的第 5 步都有被拒絕時的處理段落，內容含上面三件事。
- `speclink status --change demo --json` 的每份文件有 `required`。
- Agent 照技能封存一個沒有 design 的 spec-driven 變更時，不因為 design 是 `ready` 而警告或提問。

**資料形狀**

```json
{
  "changeName": "add-demo",
  "schemaName": "spec-driven",
  "isComplete": false,
  "applyRequires": ["tasks"],
  "artifacts": [
    { "id": "proposal", "outputPath": "proposal.md", "status": "done", "required": true },
    { "id": "design", "outputPath": "design.md", "status": "ready", "required": false },
    { "id": "specs", "outputPath": "specs/**/*.md", "status": "done", "required": true },
    { "id": "tasks", "outputPath": "tasks.md", "status": "done", "required": true }
  ]
}
```

連線協定：單筆變更回應的文件項目多選填的 `required`（布林值）。

**失敗模式**

- 連到舊版 Server：`status --json` 沒有 `required`，技能把每份文件當成必要。
- 流程定義的 `applyRequires` 指到不存在的文件：流程定義的既有檢查已經拒絕這種定義，這裡不另外處理。
- 原稿的條件區塊寫錯（沒有關、巢狀）：既有的區塊解析會在渲染時報錯，測試會紅。

**驗收**

- speclink-core 的技能測試：規格不位於 checkout 的 archive 渲染不含「main checkout」「Bulk archive」「archive --all」；規格位於 checkout 的渲染含它們；兩種渲染都含被拒絕時的處理段落的關鍵句；第 2 步含 `required`。
- 強調詞上限的守門（skill_authoring 測試）不提高上限而通過。
- speclink-core 的 status 單元測試：上表三種流程的 `required`；自訂流程的多層前置。
- speclink-verbs 的輸出測試：鍵的順序是 `id`、`outputPath`、`status`、`required`、`missingDeps`；`required` 是布林值；沒有值時不輸出。
- 連線協定的序列化測試、宿主套件的 HTTP 測試與遠端對照測試：本機與連到遠端的 `status --json` 相同；舊回應照常解析。
- Node SDK 的測試：`skills.render('archive', { specInCheckout: false, … })` 的輸出不含 `archive --all`，含被拒絕時的處理段落；`dispatch(['status', '--change', <變更>, '--json'])` 的文件有 `required`。
- golden 快照與資產鎖定檔更新後 `cargo test -p speclink-core --test it` 通過；`node --test scripts/*.test.mjs scripts/*/*.test.mjs` 通過。

**範圍**

- 範圍內：archive 技能的原稿、文件進度的計算與它的 JSON、連線協定的文件項目與它的兩端、資產版本與 golden、動詞參考文件的 `status` 一節。
- 範圍外：其他技能、`archive` 動詞的行為與說明、渲染選項、執行前掛鉤的回答（第四刀）、Desktop。

## Risks / Trade-offs

- [回歸對照] 每一個工具的 archive 技能快照都會變，`status --json` 的輸出測試也會變 → 同批更新 golden、資產版本與鎖定檔；審查時逐一看快照的差異只有預期的三處。
- [強調詞上限] 新段落若用到強調詞會讓守門紅 → 用平鋪直敘的句子，不提高上限。
- [舊技能檔] 已安裝的專案在執行 `speclink update` 之前仍是舊技能 → 資產版本升了之後，既有的版本提示會提醒更新。
- [自訂流程] 自訂流程的 `applyRequires` 若是空的，所有文件都是 `required: false`，技能不再為任何文件提問 → 這符合流程定義自己的宣告；文件寫明 `required` 的算法。
- [沒有規格差異的 spec-driven 變更] `specs` 是必要的，沒有寫時仍然會問一次 → 這是刻意保留的提醒；這種變更本來該用「不改規格」的流程。
- [跨平台] 這個變更不碰路徑與 git，只有文字與一個布林值 → 三個平台行為相同；快照的行尾照既有的 golden 規則。
