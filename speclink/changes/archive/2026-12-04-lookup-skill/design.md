## Context

技能的唯一清單在 `speclink-core` 的 `crates/engine/speclink-core/src/workspace/skills.rs`：`registry()` 回傳 19 筆 `Skill`（名稱、描述、`fork`、`disallow_edit`、`claude_only`、`worktree_gated`、內文），內文以 `include_str!` 內嵌 `crates/engine/speclink-core/assets/skills/` 下的原稿。`speclink init`、`speclink update`（本機與遠端專案）、Node SDK 的 `skills.list()` 與 `skills.render()` 都走訪這份清單，所以新增一筆就等於發佈到全部通路，不需要改 CLI、host、server 或 desktop 的程式。

和這個變更最接近的既有技能是 trace：唯讀、`fork: true`、`disallow_edit: true`，以 speclink 動詞讀規格與討論。差別在 trace 回答來歷，要讀 evidence、git 歷史與程式碼；這支技能回答現況，只讀規格集。

會被新技能牽動的守門（都已存在）：

- `crates/engine/speclink-core/tests/it/skill_authoring.rs`：原稿的六項寫法檢查；強調字上限的登記表 `EMPHASIS_CAPS` 沒有登記新原稿就失敗。
- `crates/engine/speclink-core/tests/it/skill_verbization.rs`：對清單裡每支技能檢查不含規格資料夾路徑、不留佔位符。
- `crates/engine/speclink-core/tests/it/render_golden.rs`：十份渲染快照與 `tests/golden/assets.lock`；渲染內容變了而 `ASSET_VERSION`（`crates/engine/speclink-core/src/workspace/init.rs`，目前 `v1.67.0`）沒動就失敗。
- `scripts/claude-code/skill-groups.test.mjs` 與 `scripts/herdr/panel-model.test.mjs`：兩個面板的技能分頁表必須等於 repo 內 `.claude/skills/speclink-*` 的集合。
- `scripts/claude-code/skill-evals.test.mjs`：每支技能至少一題標示 `skill:<短名>` 的評測。

讀取量的實測（2026-12-04，本 repo 92 份正式規格）：`speclink list --specs --json` 12,644 字元，加 `--detail` 是 43,047 字元；正式規格全文中位數 9,726 字元，最大 194,037 字元。

限制：`speclink list --json` 讀的是 worktree 裡的副本，`speclink artifact cat` 讀的是執行位置的副本，所以變更在 worktree 裡時要到 worktree 的路徑讀 delta。來源討論：embedded-agent-spec-lookup（cut 2）。

## Goals / Non-Goals

**Goals:**

- 有人問「規格對某件事怎麼寫」時，模型有固定的查詢順序，而且分得清已生效、還沒生效、已決定但還沒寫成規格。
- 同一份技能內容在本機專案、遠端專案與沒有 checkout 的內嵌宿主都完整可用。
- 技能裡寫的指令不會因為動詞或旗標改名而悄悄失效。

**Non-Goals:**

- 不新增動詞、旗標或 `--json` 欄位；規格全文搜尋、只讀單一 Requirement 的動詞列為暫緩（來源討論）。
- 不讀程式碼、不跑 git：「程式現在怎麼做」不是這支技能回答的問題，來歷交給 trace。
- 不寫任何檔案或記錄：答案只在對話裡。要改規格的人自己決定下一步，技能不引導到 propose 或 discuss。
- 不做可設定的上限：三個上限寫死在技能文字裡。
- 不為全部技能加指令解析守門：這次只守 lookup 的原稿。其他技能的指令帶 heredoc、`{{TOOL}}` 與條件區塊，要另外設計擷取方式。
- 不改 `skill-authoring` 規格：寫法規範與評測涵蓋的既有規定已經適用於新技能。
- 否決：把查詢流程併進 manual 的導覽模式——導覽先問角色、照手冊順序帶，單點問題走不到；而且 manual 會寫檔，不能設成唯讀。
- 否決：併進 trace——trace 的步驟依賴 git 與程式碼，內嵌宿主沒有 checkout 時大半步驟被略過；兩種問題的答案格式也不同。
- 否決：把查詢流程寫進 Agent 工具說明——每次呼叫都要送，而且只有內嵌宿主看得到，本機的使用者沒有。

## Decisions

### D1: 技能登記為唯讀的 fork 技能

落點：`speclink-core` 的 `skills.rs`，在 `registry()` 的 `ingest` 與 `manual` 之間加一筆（清單依名稱排序）：

- `name`: `lookup`
- `description`: `Use when someone asks what the specs say about a topic, or whether a change in flight is about to change it — answers in the conversation from the canonical specs, the active changes and the discussions, with a source on every statement.`
- `fork: true`、`disallow_edit: true`、`claude_only: false`、`worktree_gated: false`
- `body`: 新常數 `B_LOOKUP`，內嵌 `assets/skills/lookup.md`

`fork` 只影響 Claude 的 frontmatter（`context: fork`、`agent: Explore`）；其他工具與自訂描述子的渲染不受影響。選 fork 的理由：一次查詢最多讀 3 份規格全文（中位數約 1 萬字元，最大約 19 萬字元），留在子代理裡，主對話只收到附來源的答案。技能不問使用者問題，所以不需要 `fork_context` 的前言（那段只給 analyze、drift、verify 處理「沒給變更名稱」）。

各端共用方式：init、update、遠端專案的技能生成、Node SDK 的 `skills.list()` 與 `skills.render()` 都讀同一份清單，沒有第二個實作落點。

- **否決：不 fork，在主對話執行**——後續追問可以直接用已讀的規格全文，但每次查詢把數萬字元留在主對話；追問時再執行一次技能的成本較低。
- **否決：`claude_only` 或依 worktree 政策生成**——查詢和工具、和 worktree 政策都無關。

### D2: 技能原稿的內容

落點：新檔 `crates/engine/speclink-core/assets/skills/lookup.md`，全文見「Implementation Contract」。結構照 `skill-authoring` 的十條：編號步驟、判斷點寫成「條件 → 動作」、固定格式附樣板、結尾附自我檢查清單；每條規則只在執行它的步驟完整寫一次。

和來源討論的結論對照，提案期補上的四個細節：

- 步驟 2 的比對對象除了正式規格的名稱，還有進行中變更的名稱與 `deltaCapabilities`。觸發這個需求的實機記錄裡，題目只存在於一個進行中的變更；只比對正式規格會直接落到「沒有命中」。
- delta 與討論記錄的讀取上限各是 3 份（結論只寫了正式規格的上限）。數字與 discuss 技能的既有上限一致。
- 沒有結論的討論記錄說成「還在討論、沒有決定」，不算「已決定」。
- 任一個指令失敗時寫出指令與錯誤，並說明哪一部分沒有查，不得說成規格沒有涵蓋。

強調字：原稿只用一個 `STOP`（找不到 `speclink` CLI 時停下）。「不得在列出正式規格之前說規格沒有涵蓋」不是會毀損資料或要停下等使用者的鐵律，用一般大小寫的 `Never`。`skill_authoring.rs` 的 `EMPHASIS_CAPS` 登記 `("lookup.md", 1)`。

對其他技能的引用只有結尾的 `**Related skills**` 段（`/speclink:trace`、`/speclink:manual`），段首明文「suggestions only」。編號步驟不引用任何技能，所以宿主以 `skills: ['lookup']` 渲染時，`## Harness limits` 的「不在清單裡的技能」那一句只會作用在這兩行建議上，不會讓任何步驟走不下去。

原稿不含規格資料夾的佔位符，也沒有條件區塊：三種形態渲染出的內文相同。

- **否決：結尾建議「要改規格就走 propose」**——內嵌宿主的技能清單常常沒有 propose，而且查詢的人不一定要改規格（來源討論已否決）。
- **否決：每次都執行 `speclink list --specs --json --detail`**——本 repo 是 43,047 對 12,644 字元；多數問題用名稱就比對得到。

### D3: 技能中的指令以共用解析守門

落點：新檔 `crates/adapters/speclink-verbs/tests/skill_commands.rs`（`speclink-verbs` 的整合測試；這個 crate 已經依賴 `speclink-core`，測試不需要新的依賴）。

做法：

1. 以 `speclink_core::skills::skill_body("lookup")` 取得原稿。
2. 取出每一個行內程式碼（一對反引號之間）與程式碼區塊內、以 `speclink ` 開頭的文字；去掉重複。
3. 佔位符換成範例值：`<…>` 連同其後的 `...` 換成 `x`（`specs/<capability>` 變成 `specs/x`）。
4. 以空白切開、去掉第一個字 `speclink`，交給 `speclink_verbs::parse`；成功後再以 `ToCommand::to_command(VerbInputs::default())` 轉換，結果必須是 `CommandTarget::Command`。
5. 解析失敗、轉換失敗或得到 `CommandTarget::LocalOnly` 都算失敗；訊息含 `lookup`、指令原文與回報的訊息。取出的指令少於 6 個也失敗。

用 dispatch 的同一條解析與轉換，所以「宿主能不能執行」和「測試過不過」是同一個判斷。只有 `speclink` 一個字的行內程式碼（Prerequisites 那一句）不以 `speclink ` 開頭，不會被取出。

- **否決：放在 `speclink-core` 的整合測試**——`speclink-core` 不能依賴轉接層的 `speclink-verbs`。
- **否決：在 Node 測試裡以 `host.dispatch` 執行**——要建儲存與身分，而且錯誤會混進「找不到這個變更」之類和寫法無關的失敗。

### D4: 技能版號、快照與 repo 內的技能檔

新增技能會改變渲染輸出，照既有的三連動處理，順序不能換：

1. `ASSET_VERSION` 由 `v1.67.0` 改成 `v1.68.0`。
2. `UPDATE_GOLDEN=1 cargo test -p speclink-core --test it render_golden::` 更新十份快照。
3. `UPDATE_ASSETS_LOCK=1 cargo test -p speclink-core --test it` 更新 `assets.lock`。
4. `cargo build -p speclink-cli` 之後以 `./target/debug/speclink update` 重新產生 repo 內的技能檔：`.claude/skills/` 由 19 份變 20 份、`.agents/skills/` 由 18 份變 19 份。新增的是兩份 speclink-lookup 技能檔；其餘 37 份只有 frontmatter 的 version 行改變。

快照更新之前，工作樹裡不能有其他會影響渲染輸入的改動（`assets/skills/`、`skills.rs`、`init.rs`）。更新之後的 diff 只應該有：每份快照多一段 speclink-lookup，以及 version 行。

### D5: 兩個面板的技能分頁表與評測題

- Claude Code 面板（`integrations/claude-code/speclink-skills/hooks/groups.ts`）：`lookup` 放進 `other` 分頁，排在 `trace` 之後。同一個 mod 的 `hooks/focus.ts`：`lookup` 加進 `NO_CHANGE_VERBS`——查詢不是在做某個變更，指令裡出現的變更名稱只是被提到；`IGNORES_COMMANDS` 由它導出，自動涵蓋。
- Herdr 面板（`integrations/herdr/mods/speclink/model.js`）：`PICKER_SKILLS` 加 `{ skill: "lookup", group: "專案", pair: null, about: "查規格現在怎麼寫" }`，排在 `trace` 之後。同一個 mod 的英文翻譯表（`integrations/herdr/mods/speclink/i18n.js` 的 `TO_EN`）加上這句 about 的英文：面板的測試要求每一條 about 都有翻譯。
- 評測題 `integrations/claude-code/skill-evals/evals/lookup-cites-sources/`：scaffold 以共用片段建立已封存的 add-greeting（正式規格 greeting），再就地建立一個進行中的變更 polish-greeting，它的 delta 以 MODIFIED 改寫 greeting 的 Requirement「Greeting file」（內容改成 `hello, world`）。prompt 是 `/speclink-lookup greeting 的規格現在怎麼寫？有沒有變更正在改它？`，tags 為 `skill:lookup`。評分四項（`graders/` 下各一檔）。前兩項由模型判讀最後一則訊息：答案寫出現在的規定（內容是 `hello`）並標明來源是正式規格 greeting；答案寫出變更 polish-greeting 要把內容改成 `hello, world`，並標明還沒生效。這兩項不用字串比對，因為只讀 delta 的答案同樣含 `Greeting file`，把 delta 說成已生效的答案同樣含 `polish-greeting`。另外兩項是 Edit 使用 0 次、Write 使用 0 次。付費的評測執行需要 claude CLI 與額度，不在 CI 執行。polish-greeting 只有這一題用，寫在這一題的 scaffold.sh，不放進共用片段。

### D6: 文件

- `docs/workflow.md` 與 `docs/workflow.zh-TW.md`：工具那一行與總表加 `lookup`；在 `trace` 之前新增一節 `lookup`，格式照既有各節（什麼時候用、輸入 → 產物、技能、下一步），並寫明本機專案、遠端專案都能用，以及它和 trace（來歷）、manual（手冊與導覽）的分工。這支技能沒有對應的 CLI 指令，那一節不寫「CLI」項。
- `docs/product-status.md` 與 `docs/product-status.zh-TW.md`：「手冊與溯源」那一列加 `/speclink-lookup`，並附守門測試的連結。
- `docs/sdk-node.md` 與 `docs/sdk-node.zh-TW.md`：「沒有程式碼 checkout 的 Agent 用得到的技能」那一段加 `lookup`，並寫明它不讀程式碼、不跑 git，`checkout: false` 時沒有步驟被略過。

## Implementation Contract

**行為（使用者與模型看到的）**

- `speclink init`、`speclink update` 之後，每個工具的技能資料夾多一個 speclink-lookup；Claude 版的 frontmatter 含 `context: fork`、`agent: Explore`、`disallowedTools`，其他工具不含。
- `skills.list()` 多一筆 `lookup`；`skills.render('lookup', …)` 對每一種 target、invocation 與宿主限制選項都成功。
- 既有 19 支技能的內文不變；它們的技能檔只有 version 行改變。

**原稿全文**（`crates/engine/speclink-core/assets/skills/lookup.md`；實作時可以為了通過 `skill_authoring.rs` 的檢查調整用字，但步驟、三個上限、來源三分類、樣板與檢查清單的內容不得減少）

````markdown
Answer a question from the spec set — what the canonical specs say about a topic, and whether a change in flight is about to change it — and reply in the conversation with a source on every statement.

**Input**: A question after `/speclink:lookup` (e.g., `/speclink:lookup what do the specs say about OAuth login?`). The question names or implies a topic.

**Prerequisites**: This skill requires the `speclink` CLI. If any `speclink` command fails with "command not found" or similar, report the error and STOP.

**Read only.** This skill reads through speclink verbs and answers. It creates and changes no file and no record, and it does not read code: it answers what the specs say, not what the code does.

**Steps**

1. **List the changes in flight**

   Run `speclink list --json`. For every change keep its `name`, its `deltaCapabilities` (the capabilities its delta specs add or rewrite — the field may be absent or empty) and its `worktree` object when it has one.

2. **Match the question against names**

   Pull 2-5 keywords from the question; when the question is not in English, add the English terms (capability names are English kebab-case). Run `speclink list --specs --json` and match the keywords against the canonical capability names, and against the change names and `deltaCapabilities` from step 1. A capability is a candidate when its name matches, or when it is in the `deltaCapabilities` of a change whose name matches.

   - At least one name matches → continue with step 3.
   - No name matches → run `speclink list --specs --json --detail` and match the keywords against the purpose summary of each spec; a spec whose summary matches is a candidate. Run it only in this case: it returns the summary of every spec.

3. **Read the canonical specs**

   Take the candidates that `speclink list --specs --json` listed. A candidate that it did not list is a capability that a change creates: it has no canonical spec yet, and step 4 reads its delta. Order the listed ones: the names that match the most keywords first, ties in the order the command listed them. Read the first 3 with `speclink show <capability> --item-type spec` (naming the type keeps a same-named change from answering instead). Every other canonical candidate goes into the answer by name, as not read.

   No canonical candidate → skip this step.

4. **Read the in-flight deltas**

   For every change whose `deltaCapabilities` holds a candidate capability, run `speclink artifact cat specs/<capability> --change <name>`. Read at most 3 deltas, those on the capabilities you read in step 3 first; every other such change goes into the answer by name, as not read. When the list entry of the change carries a `worktree` object, run the command from its `worktree.path`: that copy is the one being worked on.

   A delta is a proposal, not a rule in effect: it becomes canonical when the change is archived.

5. **Search the discussions — only when the specs leave part of the question open**

   - Steps 3 and 4 answer the whole question → skip this step.
   - Otherwise → run `speclink discuss search <keyword>... --json`, then read at most 3 records with `speclink discuss show <slug>`, topic hits first; every other hit goes into the answer by its slug. Take decisions from the Conclusion of a record. A record without a Conclusion decides nothing: say that the topic is still under discussion.

6. **Compose the answer**

   Reply in the conversation. Put every statement in one of three source classes and name its source:

   | Source | What to say about it | What to name |
   | --- | --- | --- |
   | canonical spec | in effect | the capability and the requirement title |
   | change in flight | not in effect yet — it becomes canonical when the change is archived | the change and the capability |
   | discussion | decided, not written into a spec yet | the slug |

   - The canonical spec and a delta differ on the same point → give both: the rule now, and what it becomes when that change is archived.
   - No canonical spec covers the topic, and a change in flight does → start the answer with one sentence that says no canonical spec covers it yet, then give what the change proposes as not in effect.
   - A statement you cannot source → leave it out. Do not fill a gap from code, from general knowledge or with a guess.
   - A `speclink` command failed → name the command and its error message, and say which part you did not check. Do not report that part as "not covered".
   - Nothing answers the question → say that you found nothing, and list what you searched: how many canonical specs you compared the keywords against, the changes in flight you looked at (or that there are none), and the keywords of the discussion search.
   - Never say that the specs do not cover a topic, or that a document is not a canonical spec, before step 2 listed the canonical specs.

**Output**

```
## <topic>

**In effect (canonical specs)**
- <statement> — `<capability>`: <requirement title>

**Not in effect yet (changes in flight)**
- <statement> — change `<name>`, `<capability>`

**Decided, not in a spec yet (discussions)**
- <statement> — discussion `<slug>`

**Searched**: <N> canonical specs compared · changes: <names, or none> · discussions: <keywords, or not searched>
**Not read**: <names past a limit, or none>
```

Leave out a section that has no statement. When nothing answers the question, write the heading, one sentence that says so, and the `**Searched**` line.

**Related skills** (suggestions only — this skill never starts another skill)

- How a capability came to be, or why it is designed this way → `/speclink:trace`.
- A guided walk through how to operate the system → `/speclink:manual`.

**Guardrails**

Check these before you answer:

- [ ] Every statement names its source and sits in the right class; no delta and no discussion is presented as a rule in effect.
- [ ] `speclink list --specs --json` ran before any sentence about what the specs do not cover.
- [ ] At most 3 specs, 3 deltas and 3 discussion records were read; everything past a limit is named as not read.
- [ ] The answer lists what was searched.
- [ ] No file and no record was created or changed, and no code was read.
````

**介面與資料形狀**

- 沒有新的動詞、旗標、`--json` 欄位、設定欄位或 SDK 匯出。`Skill` 結構不加欄位。
- 技能用到的既有欄位：`speclink list --json` 每個變更的 `name`、`deltaCapabilities`、`worktree.path`；`speclink list --specs --json` 每份規格的名稱與 `--detail` 的目的摘要；`speclink discuss search --json` 的命中清單。
- 沒有序列化格式或設定檔的變動，既有專案的檔案照舊可讀。

**失敗模式**

- 找不到 `speclink` CLI：技能回報錯誤並停下。
- 其他指令失敗（例如遠端專案離線或認證失效時動詞回報的錯誤）：答案寫出指令與錯誤訊息，說明哪一部分沒有查；已查到的部分照常回答。
- 名稱與目的摘要都沒有命中、討論也沒有命中：答案說明沒有查到，並列出查過的範圍。
- 原稿寫了解析不了或只能在 CLI 執行的指令：`cargo test -p speclink-verbs` 失敗，訊息指名 lookup 與該指令。

**驗收**

- `cargo test -p speclink-verbs --test skill_commands` 通過；把原稿的 `--specs` 暫時改成 `--canon` 會讓它失敗（實作時手動確認一次後還原）。
- `cargo test -p speclink-core --test it` 通過，其中：`skill_authoring::`（新原稿已登記上限、六項檢查通過）、`skill_verbization::`（新技能不含規格資料夾路徑）、`render_golden::`（十份快照與 `assets.lock`，並有新測試以字串比對確認渲染產物含 delta spec `lookup-skill` 各需求指名的指令與規定）。
- `npm --prefix crates/adapters/speclink-node run build` 之後 `npm --prefix crates/adapters/speclink-node test -- render` 通過，其中新增：`skills.list()` 含 `lookup`；`skills: ['lookup']` 加 `checkout: false` 的渲染符合 delta spec 的 scenario「宿主只提供這一支技能」。
- `node --test scripts/*.test.mjs scripts/*/*.test.mjs` 通過（兩張分頁表、評測涵蓋度、文件的詞彙與中英對照）。
- 再執行一次 `./target/debug/speclink update` 之後 `git status` 沒有新的改動。

**範圍界線**

- 範圍內：`speclink-core` 的技能原稿、技能清單、`ASSET_VERSION`、快照與守門測試；`speclink-verbs` 的一個新測試檔；`speclink-node` 的 `render.spec.ts`；兩個面板的分頁表與其測試；一題評測；六份文件；repo 內重新產生的技能檔。
- 範圍外：`speclink-cli`、`speclink-host`、`speclink-server`、apps/desktop 的程式；各動詞的 clap 定義；既有 19 支技能的原稿；`speclink/manual/` 下的手冊頁（封存後由 manual 技能的過期檢查處理）；內嵌宿主那一側的技能清單與提示詞。

## Risks / Trade-offs

- [回歸對照：golden 與 assets.lock] 新增技能會讓十份快照與 `assets.lock` 一起變 → 照 D4 的順序更新；更新後檢查 diff 只有 speclink-lookup 的新段落與 version 行，再不帶更新開關重跑一次確認穩定。
- [回歸對照：repo 內的技能檔漏更新] golden 比對的是 `tests/golden/`，不是 repo 內安裝的技能檔；漏跑 `speclink update` 時 `cargo test` 仍是綠的 → D4 第 4 步與驗收的最後一項（再跑一次 update 後 `git status` 沒有改動）；`speclink update` 重新產生的技能檔不會被記進 evidence，提交前以 `git status` 盤點。
- [回歸對照：兩個面板的分頁表] `speclink update` 寫出新技能檔之後，`skill-groups.test.mjs` 與 `panel-model.test.mjs` 會失敗，直到分頁表補上 `lookup` → 同一個變更內完成（D5）。
- [平行工作] 提案當下，`integrations/herdr/mods/speclink/model.js` 與 `scripts/herdr/panel-model.test.mjs` 有另一個工作階段尚未提交的修改 → 實作開工時先看 `git status`；那些修改還在時，只加 `lookup` 那一行與它的測試，提交時以行為單位只收這個變更的改動。
- [與 agent-tool-flags-and-help 改同一份文件] 兩個變更都改 `docs/sdk-node.md` 與 `docs/sdk-node.zh-TW.md`，段落不同 → 兩者沒有功能上的先後；後合併的一方在合併時處理同檔的差異。
- [技能版號對撞] 另一個平行變更也改技能原稿時，兩邊都會從 `v1.67.0` 進版 → 合併時把版號設成高於兩邊的新值，重新產生快照、`assets.lock` 與技能檔，不手動挑衝突。
- [模型不照上限讀] 上限寫在技能文字裡，沒有程式強制 → 評測題檢查答案有標來源、有指出進行中的變更；上限靠技能結尾的檢查清單。
- [大型規格] 單份規格最大約 19 萬字元，3 份的上限仍可能讀進很多內容 → Claude 版在子代理執行（D1）；其他工具與內嵌宿主沒有這層隔離，這是已知的取捨，只讀單一 Requirement 的動詞列為暫緩。
- [跨平台] 技能原稿是純文字，渲染快照的比對已經正規化換行；新測試只做字串處理，不碰路徑與 git。worktree 那條規則用的是 `speclink list --json` 給的 `worktree.path` 原值，不自己組路徑。評測腳本需要 bash，只在本機執行，不進 CI。

## Open Questions

目前沒有未決的問題。
