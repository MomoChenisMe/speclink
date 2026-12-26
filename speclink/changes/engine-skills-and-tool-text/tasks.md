## 1. 共用的產生程式

- [x] 1.1 工具說明依能執行的動詞產生（D4 工具說明由引擎能執行的動詞產生；「createEngine 提供自己的 Agent 工具定義」）：先在 `crates/adapters/speclink-verbs/src/tool.rs` 的測試寫出三組期望：沒有 checkout（既有的常數，逐位元不變）、規格在本機資料夾、規格在 Server。再讓走訪動詞定義的函式收「這個動詞或旗標能不能執行」的判斷與關於 `path` 的那一句。判斷由 speclink-checkout 的宣告層提供。驗證：`cargo test -p speclink-verbs tool` 通過，既有常數的期望值沒有改；`cargo test -p speclink-checkout` 通過。 <!-- speclink-task:tsk_01MAQGDKHT93MVR3J48T1EC96A -->
- [x] 1.2 取得一組技能的函式（D1 技能由引擎的方法給，一次給整組、D3 來源與過濾和 CLI 安裝時相同；「createEngine 提供符合環境的技能」）：先在 speclink-checkout 的技能模組寫出失敗測試：本機資料夾、Server 有宣告、Server 沒有宣告、Server 給的技能沒有全文、途中離線。再提供「給一個工具，回傳版本、來源與整組全文」的函式。向 Server 要內容的那一段和 CLI 的更新動詞共用（它一次要好幾個工具），安裝照舊。驗證：`cargo test -p speclink-checkout` 與 `cargo test -p speclink-cli --test it` 通過，CLI 的輸出與寫下的檔案沒有變。 <!-- speclink-task:tsk_01MAQGDKHTGK32MX0RWMA003AC -->
- [x] 1.3 技能原稿（D5 `instructions --skill` 在 `createEngine` 執行；「createEngine 印出技能原稿」）：先寫出「不讀規格、不連線、名稱不認得時是 `not_found`」的失敗測試，再把 `crates/adapters/speclink-cli/src/main.rs` 裡印原稿的那一段移到 speclink-checkout，回傳原稿的文字，CLI 改成呼叫它並印出。驗證：`cargo test -p speclink-cli --test it` 通過；在沒有專案的資料夾執行 `speclink instructions --skill tdd`，結果和搬移前相同。 <!-- speclink-task:tsk_01MAQGDKHTNG4190867QR4JBDD -->

## 2. createEngine 的方法

- [x] 2.1 `engine.skills()`（D1 技能由引擎的方法給，一次給整組、D2 選項只有工具的形式，環境由引擎決定、D3 來源與過濾和 CLI 安裝時相同；「createEngine 提供符合環境的技能」）：先新增 `crates/adapters/speclink-node/__test__/engine-skills.spec.ts`，寫出該需求每個情境與選項表每一列的失敗測試；和 CLI 比對時，在暫存的 checkout 執行 `speclink init` 或 `speclink update`，逐檔比對全文。再在 `crates/adapters/speclink-node/src/render.rs`、`crates/adapters/speclink-node/src/lib.rs` 與 `crates/adapters/speclink-node/index.js` 接上。驗證：先跑 `npm --prefix crates/adapters/speclink-node run build` 再跑 `npm --prefix crates/adapters/speclink-node test` 通過；執行前後 `root` 的檔案清單相同。 <!-- speclink-task:tsk_01MAQGDKHT6NQC3E32206YM4JS -->
- [x] 2.2 `engine.agentTool()`（D4 工具說明由引擎能執行的動詞產生；「createEngine 提供自己的 Agent 工具定義」）：先在 `crates/adapters/speclink-node/__test__/agent-tool.spec.ts` 寫出該需求每個情境的失敗測試。「技能用到的動詞都在清單裡」的測試從每一支技能全文取出模型要執行的動詞，安裝、更新、連線與登入的動詞列成具名的例外。再接上方法。驗證：`npm --prefix crates/adapters/speclink-node test` 通過；套件匯出的 `agentTool.description` 和改動前逐位元相同。 <!-- speclink-task:tsk_01MAQGDKHTB9CE7HD7G556KYKR -->
- [x] 2.3 `dispatch` 接受 `instructions --skill`（D5 `instructions --skill` 在 `createEngine` 執行；「createEngine 印出技能原稿」「dispatch 的輸入輸出契約」）：先把 `crates/adapters/speclink-node/__test__/dispatch-contract.spec.ts` 裡引擎拒絕它的案例改成四個新情境，`host.dispatch` 的案例保留；再接上。驗證：`npm --prefix crates/adapters/speclink-node test` 通過；兩種規格位置的 `output` 都等於 CLI 的 stdout。 <!-- speclink-task:tsk_01MAQGDKHTV5JX2QSKNB6V02P8 -->
- [x] 2.4 跑完整個流程的測試（D3 來源與過濾和 CLI 安裝時相同；「createEngine 提供自己的 Agent 工具定義」）：在 `crates/adapters/speclink-node/__test__/engine-skills.spec.ts` 用連到 Server 的引擎，只以 `engine.dispatch` 依序走完建立變更、寫文件、開工、完成任務、兩站的審查與蓋章、封存；每一步的 argv 都要在 `engine.agentTool()` 的清單裡。驗證：`npm --prefix crates/adapters/speclink-node test` 通過；測試期間沒有執行 `speclink` 執行檔。 <!-- speclink-task:tsk_01MAQGDKHT7HSATC96GAQBE881 -->

## 3. 文件與檢查

- [x] 3.1 型別與 SDK 文件（「Node SDK 文件說明兩種角色的技能與工具定義」）：`crates/adapters/speclink-node/index.d.ts` 加上兩個方法的型別與說明，並改掉「`instructions --skill` 會被拒絕」的句子；`docs/sdk-node.md` 與 `docs/sdk-node.zh-TW.md` 的「給 Agent 工具用」與「產生技能檔」兩節加上兩種角色的對照表、完整範例、`source` 與 `version`、`invocation` 的預設不同；`crates/adapters/speclink-node/README.md` 的「What the package contains」表同步。驗證：型別檢查通過；兩個語言版本的內容一致；範例照貼可以執行。 <!-- speclink-task:tsk_01MAQGDKHTNQCKSB0NZKRZ5QGF -->
- [x] 3.2 動詞參考與能力狀態：`docs/verb-contract.md` 與 `docs/verb-contract.zh-TW.md` 說明帶 `--skill` 的 `instructions` 的段落改成「`createEngine` 可以、`host.dispatch` 不可以」；`docs/product-status.md` 與 `docs/product-status.zh-TW.md` 的 Node SDK 一列加上兩個方法，已解決清單裡關於需要 checkout 的動詞那一項補上 `instructions --skill`。驗證：兩個語言版本的內容一致；在 `docs/` 搜尋 `--skill`，每一處都已對照過。 <!-- speclink-task:tsk_01MAQGDKHT248W1MV8QJ2YWZJ1 -->
- [x] 3.3 排查同類的落差：列出 `createEngine` 的 `dispatch` 在兩種規格位置還會拒絕的每一個動詞與旗標，和 CLI 在同一個位置的行為並排；每一項判定為「CLI 也拒絕」「安裝或登入，不屬於 SDK」或「新發現」。新發現的修掉，或寫進文件的已知差異並說明原因。驗證：清單寫進本任務的完成註記，涵蓋每一個末端動詞。 <!-- speclink-task:tsk_01MAQGDKHTFJFP4HJPVRDBYWNJ -->
  - 完成註記：把 CLI 說明裡的 93 個末端動詞與每一個旗標，在兩種規格位置各交給 `engine.dispatch` 執行一次（共 528 次），並和 CLI 在同樣的專案的結果並排比較。安裝與登入類的 25 個會改到這台電腦，只問引擎，沒有執行 CLI。引擎會執行的 68 個動詞裡，沒有 CLI 接受而引擎以「不認得」或「不能在這裡執行」拒絕的動詞或旗標。
    - CLI 也拒絕、訊息相同：規格在本機資料夾時的 `claim`（含 `--release`、`--json`）；規格在 Server 時的 `archive --all` 與一次給多個變更、`status --schema`、`instructions --schema`。
    - 兩種位置都能執行、拒絕與否和 CLI 相同：`list`、`show`、`validate`、`analyze`、`drift`、`trace`、`plan`、`change depends|schema|rank|landed`、`change field set|unset`、`archive`、`discard`、`artifact cat`、`evidence show`、`language show|replace`、`status`、`instructions`、`new change|artifact`、`workflow-config show|conversation|set|context|rules`、`workflow-config review critical|warning|suggestion|baseline`、`workflow-config subagent-model review|verify|choices`、`task done|undone`、`in-progress add|remove`、`discuss new|list|show|search|context|add-round|conclude|archive|restore|set-cut|discard|promote|link|seal`、`discuss field set|unset`、`review prepare|scope|add-round|show|stamp|discard|carry`、`verify scope|add-round|show|stamp|discard`；規格在 Server 時另有 `claim`。
    - 安裝、登入或這台電腦的設定，不屬於 SDK，兩種位置都以 `invalid_argv` 拒絕（25 個）：`init`、`update`、`link`、`unlink`、`auth login|status|logout`、`config path|list|get|set|unset|reset|edit`、`completion generate|install|uninstall`、`feedback`、`schemas`、`templates`、`schema which|validate|fork|init`、`demo`。
    - 新發現，已寫進 Node SDK 文件：文件原本沒有列出上面這 25 個動詞在 `dispatch` 沒有；`validate` 查出錯誤時，CLI 以非零結束，`dispatch` 照樣回傳報告（`valid` 是 `false`）。
    - 其餘的不同都是既有規格寫明的：`review scope` 與 `verify scope` 需要輸入時回傳物件並帶 `failure`；Server 內部失敗時引擎的訊息帶 Server 給的原因。
- [x] 3.4 安全檢查：用 speclink-audit 的銳邊檢查看這次改到的程式，重點是 Server 給的技能名稱與全文怎麼用（名稱含路徑、全文當成給模型的指示）、選項沒有檢查的鍵、失敗時會不會回傳部分結果。驗證：每一項發現都已修正或寫明不修的理由，文件寫明技能的內容來自你指定的 Server；最後執行 `node --test scripts/*.test.mjs scripts/*/*.test.mjs` 通過。 <!-- speclink-task:tsk_01MAQGDKHT14TV3KHKCS841DF6 -->
  - 完成註記：
    - 技能名稱：Server 給的名稱在交出去之前用安裝時的同一套規則檢查，路徑、反斜線與重複的名稱整次拒絕，訊息裡的名稱經過跳脫。不必修。
    - 技能全文是給模型的指示：只能來自宿主指定的 Server，型別說明與文件都寫明只連到信任的 Server。
    - 選項：不認得的鍵、不是一般物件的選項、`undefined` 與其他不是字串的值、配錯 `target` 的選項都在連線之前拒絕；`toolName` 進到技能內文，只收小寫英數與連字號。
    - 失敗：不回傳部分結果，也不改用套件的技能；登入失敗的訊息不含 token。補上 token 中途失效、換新之後成功的測試。
    - 修正：`engine.agentTool({ exclude })` 只是不列動詞，而引擎沒有掛鉤，容易被當成禁止。型別說明與文件改為寫明它不禁止動詞，並說明怎麼禁止。
    - 不修：回應的大小沒有上限。Server 由宿主指定，其他動詞也一樣沒有上限。
