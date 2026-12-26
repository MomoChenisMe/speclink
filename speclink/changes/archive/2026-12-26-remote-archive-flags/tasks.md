## 1. Protocol 與 Server

- [x] 1.1 握手與請求的型別（D1、D3；「握手宣告支援封存旗標」「文件寫入請求帶新 capability 的確認」）：先在 `crates/protocol/speclink-protocol/src/binding.rs` 與 `crates/protocol/speclink-protocol/src/command.rs` 的測試寫出「宣告的解析」「舊 Server 沒有宣告」「舊用戶端解析新回應」「序列化時省略缺席的欄位」四個失敗的案例，再加上 `capabilities.archiveFlags`（布林，缺席讀作 false）與 `PutArtifactRequest` 的選填布林 `newCapability`。驗證：`cargo test -p speclink-protocol` 通過，並斷言兩個欄位的 camelCase 名稱與型別。 <!-- speclink-task:tsk_01MAQESE3555VDW78QZWVGB2RE -->
- [x] 1.2 封存端點接受封存旗標（D1；「封存端點接受封存旗標」）：先在 `crates/host/speclink-host/tests/http_door.rs` 寫出該需求五個情境的失敗測試，再讓 `crates/host/speclink-host/src/http/routes.rs` 的封存路由讀 `skipSpecs`、`noValidate`、`markTasksComplete` 並交給引擎命令，握手回應宣告 `archiveFlags: true`。驗證：`cargo test -p speclink-host --test http_door` 通過；掛鉤收到的三個值與請求相同；封存被拒絕時任務清單逐位元不變。 <!-- speclink-task:tsk_01MAQESE36ZQ1FME4HZBT5QBJT -->
- [x] 1.3 文件寫入端點依宣告套用命名主閘（D3；「文件寫入請求帶新 capability 的確認」）：先在 `crates/host/speclink-host/tests/http_door.rs` 寫出三種請求（沒有欄位、`true`、`false`）與型別不對的失敗測試，再讓文件寫入路由把 `newCapability` 交給引擎命令，缺席時維持現在的值。驗證：`cargo test -p speclink-host --test http_door` 通過；`newCapability: false` 而名稱沒有收錄時回 409 `refused`，儲存沒有寫入；沒有欄位時的結果和之前相同。 <!-- speclink-task:tsk_01MAQESE36BVB63GQ4YGYHCKSS -->
- [x] 1.4 文件不合格的封存拒絕回 409（D5；「封存端點接受封存旗標」的「文件不合格的拒絕也是 409」）：先在 `crates/host/speclink-host/tests/http_door.rs` 寫出結構檢查不通過、delta 沒有任何操作、同一天同名已封存三種失敗的測試，再讓 `crates/engine/speclink-core/src/lifecycle/archive.rs` 給這三種拒絕具名的錯誤型別，`crates/host/speclink-host/src/http/error.rs` 認這個型別並回 409 `refused`。引擎命令層的錯誤碼維持 `error`，訊息逐字不變。驗證：`cargo test -p speclink-host --test http_door` 與 `cargo test -p speclink-core archive` 通過。 <!-- speclink-task:tsk_01MAQWB6667PQFTZSA585ATDHB -->
  - 完成註記（2026-12-26）：命令層的錯誤碼由 `crates/engine/speclink-core/src/command/tests.rs` 的 `an_archive_the_documents_stop_is_an_error_with_a_type_of_its_own` 守著。
    同一類問題（引擎拒絕的原因在 HTTP 變成 500，用戶端印不出來）在其他寫入路由也有。對 HTTP 入口實際送出請求，確認的清單如下：

    | 路由 | 現在回 500 的拒絕 |
    | --- | --- |
    | `POST /changes` | 名稱已經存在；名稱不是 kebab-case |
    | `POST /discussions/{slug}/promote` | 討論不存在；要建立的變更名稱已經存在 |
    | `POST /changes/{name}/tasks/{task_id}/done`、`/undone` | 任務編號不存在；任務清單裡有重複的編號 |
    | `PUT /discussions/{slug}/context`、`POST /discussions/{slug}/rounds`、`POST /discussions/{slug}/conclude` | 討論不存在；討論已封存；內容是空的 |

    同時測過討論的刪除、連結、還原與封存，變更的依賴與流程種類，審查工單的記錄與放棄，以及文件寫入：拒絕時都不是 500。
    這次不修，交給另外的變更，理由有三個：這些路由沒有丟掉旗標，不屬於這個變更要解決的問題，設計的範圍也只列封存的狀態碼（D5）；每一種拒絕該回 404、409 還是 400 要各自決定，不是套用 `NotArchivable` 就好；狀態碼改變時，自己接 HTTP 的宿主會看到不同的回應，需要自己的規格與相容性說明。`docs/verb-contract.md` 的錯誤代碼表寫「討論不存在是 404」，和上表的四條討論路由不一致，也由那個變更一起處理。

## 2. 用戶端與 CLI

- [x] 2.1 用戶端的封存與文件寫入方法（D2、D3）：先在 `crates/protocol/speclink-remote/tests/it/typed_client.rs` 寫出「五個旗標都出現在 query」與「帶宣告的文件寫入」的失敗測試，再讓 `crates/protocol/speclink-remote/src/client.rs` 的封存方法收具名欄位的結構，並提供帶 `newCapability` 的文件寫入方法；既有的文件寫入方法不帶這個欄位。`apps/desktop/src-tauri/src/remote.rs` 與 `crates/host/speclink-server/tests/it/` 的封存呼叫端跟著改，只填 `carry_review` 與 `carry_verify`。驗證：`cargo test -p speclink-remote` 與 `cargo test -p speclink-desktop` 通過；`cargo build -p speclink-server --tests` 成功。 <!-- speclink-task:tsk_01MAQESE36S65AM9Z2RYF5JSPD -->
- [x] 2.2 遠端封存照做旗標（D1、D4；「遠端封存的旗標」）：先在 `crates/adapters/speclink-cli/tests/it/remote_write_path.rs` 以記錄請求的假 Server 寫出「Server 太舊時不誤封存」「Server 太舊但沒有帶旗標」與三個旗標都送出的失敗測試，再讓 `crates/adapters/speclink-cli/src/remote_base.rs` 記下握手的宣告，`crates/adapters/speclink-cli/src/verbs/lifecycle.rs` 的遠端封存送出旗標；沒有宣告時在送出封存請求之前拒絕，訊息點名使用者帶的旗標。驗證：`cargo test -p speclink-cli --test it remote_write_path` 通過；沒有宣告時假 Server 收到的請求裡沒有封存；不帶旗標的既有測試期望值不改。 <!-- speclink-task:tsk_01MAQESE36YJGK0RYGW8QEQB5Q -->
- [x] 2.3 遠端建立規格套用命名主閘（D3、D4；「建立點主閘——未收錄名稱預設拒絕」）：先在 `crates/adapters/speclink-cli/tests/it/remote_write_path.rs` 寫出沒有帶 `--new` 送出 `newCapability: false`、帶 `--new` 送出 `true`、Server 回 409 時 stderr 是引擎原文的失敗測試，再改 `crates/adapters/speclink-cli/src/verbs/new.rs` 的遠端建立。proposal、design、tasks 三種文件的請求不帶這個欄位。驗證：`cargo test -p speclink-cli --test it remote_write_path` 通過。 <!-- speclink-task:tsk_01MAQESE363S9GS6XCQY8AJZ2C -->
  - 完成註記（2026-12-26）：`crates/host/speclink-server/tests/it/phase2_chain.rs` 的整條流程測試連到遠端第一次建立 `payments` 時沒有帶 `--new`，現在會被拒絕（提案列出的不相容改變）。測試下的指令補上 `--new`，斷言沒有改。
- [x] 2.4 真 Server 的兩種模式比對（「動詞人眼輸出的兩模式同形」「內嵌宿主的人眼輸出不印路徑行」）：在 `crates/host/speclink-server/tests/it/e2e_cli.rs` 對示範 Server 與內容相同的本機專案各執行同一串指令（`archive` 分別帶三個旗標、`new artifact spec` 帶與不帶 `--new`），比對 stdout、stderr、exit code 與寫進規格的內容。驗證：`cargo test -p speclink-server --test it e2e_cli` 通過；差異只有路徑與日期前綴。 <!-- speclink-task:tsk_01MAQESE360Z7D4P2T17MMVTHN -->
  - 完成註記（2026-12-26）：同一串 12 條指令在示範 Server 與本機專案各跑一次。除了路徑與日期前綴，只有一處不同：本機封存有改到規格時多印 `Snapshot created for unarchive support.`，遠端沒有，因為 Server 上的封存不留本機備份（正式規格 host-runtime「沒有 workspace 時封存不寫入本機檔案」與 `docs/product-status.md` 已寫明）。這次不改這個行為，把它列為「動詞人眼輸出的兩模式同形」分歧清單的第 6 項，並寫進文件；測試只容許這一行。「內嵌宿主的人眼輸出不印路徑行」原本寫著這份清單「不變」，跟著改成「不因本需求而改變」，行為沒有改。
    另外有一條只在遠端跑：重寫已存在的 delta spec 而沒有帶 `--force`。它的訊息本來就和本機不同（版本衝突，見 verb-contract「樂觀並行控制與 409 語意」），所以比對的是原文與「文件沒有被改」。

## 3. 排查、文件與檢查

- [x] 3.1 排查其他被丟掉的旗標：對 `crates/adapters/speclink-cli/src/verbs/` 每一個 `remote_` 開頭的函式，列出該動詞在 `crates/adapters/speclink-verbs/src/families/` 定義的旗標，逐一標明「有送出」「明確拒絕」或「沒有讀取」。沒有讀取的旗標，查明本機的效果：本機有效果就記下動詞、旗標與差異，交給變更 `remote-checkout-parity` 或寫進文件的已知差異；本機也沒有效果就寫明不修。驗證：清單寫進本任務的完成註記，涵蓋全部 `remote_` 函式，每一項都有判定。 <!-- speclink-task:tsk_01MAQESE363RJ76FE9PJGVJ0M3 -->
  - 完成註記（2026-12-26）：36 個 `remote_` 函式全部看過。其中 9 個是取得資料或轉換的輔助函式，自己不收旗標：`remote_config_write_error`、`remote_artifact_path`、`remote_artifact_cat`、`remote_in_progress_remove`、`remote_list_outcome`、`remote_show_outcome`、`remote_archived_show`、`remote_touched_claims`、`remote_evidence_files`。其餘 27 個的判定如下；「有送出」包含在用戶端就照旗標做完的。

    | 函式 | 有送出 | 明確拒絕 | 沒有讀取 |
    | --- | --- | --- | --- |
    | `remote_validate` | `--all`、`--changes`、`--specs`、`--json`；`--strict` 用在正式規格 | | `--strict` 用在變更時 |
    | `remote_analyze`、`remote_drift` | `--json` | | |
    | `remote_workflow_config` | `--json`、`--stdin`、`--dry-run` | | |
    | `remote_discuss` | `list` 的 `--archived`；`new` 的 `--slug`、`--kind`、`--field`；`add-round` 的 `--mode`；`conclude` 的 `--hold`；`promote` 的 `--name`、`--last`；`seal` 的 `--last`；`discard` 的 `--force`；`--stdin`、`--json` | | |
    | `remote_artifact` | `--change` | | |
    | `remote_language` | `--stdin`、`--json` | | |
    | `remote_evidence` | `--json` | | |
    | `remote_instructions` | `--change`、`--json`（`--skill` 在選模式之前就處理完） | `--schema` | |
    | `remote_archive` | `--carry-review`、`--carry-verify`，以及這次補上的 `--skip-specs`、`--no-validate`、`--mark-tasks-complete` | `--all`；Server 沒有宣告時的那三個旗標 | `-y`／`--yes` |
    | `remote_discard` | `--force`、`--json` | | |
    | `remote_claim` | `--release`、`--json` | | |
    | `remote_new`、`remote_new_change` | `--description`、`--schema`、`--agent`、`--from-discussion`、`--last`、`--field` | | |
    | `remote_new`、`remote_new_artifact` | `--change`、`--stdin`、`--force`、`--json`，以及這次補上的 `--new` | | `--new` 用在 proposal、design、tasks 時 |
    | `remote_change` | `depends` 的 `--on`、`--remove`；`rank` 的 `--before`、`--after`、`--force`；`landed` 的 `--commit`、`--branch`；`--json` | | |
    | `remote_plan` | `--strict-overlap`、`--json` | | |
    | `remote_task`、`remote_task_done`、`remote_task_undone` | `--change`、`--json` | | |
    | `remote_in_progress` | 沒有旗標 | | |
    | `remote_list` | `--specs`、`--changes`、`--json`、`--detail`、`--archived`、`--sort name` | | `--sort created`、`--sort modified` |
    | `remote_status` | `--change`、`--json` | `--schema` | |
    | `remote_show` | `--json`、`--item-type`、`--detail` | | `--deltas-only`、`-r`／`--requirements` |
    | `remote_review_prepare` | `--base`、`--from` | | |
    | `remote_station` | `scope` 的 `--base`、`--candidate-hash`、`--include-hunk`；`stamp` 的 `--accept`、`--agent`；`--stdin`、`--json`、`--detail` | | |
    | `remote_trace` | `--json` | | |

    沒有讀取的五項：

    - `list --sort created`、`list --sort modified`：本機有效果，遠端一律是名稱順序，也不提示。交給變更 `remote-checkout-parity`，它的提案已經列了這一項；目前寫在 `docs/verb-contract.md` 的已知差異第 6 項。
    - `validate --strict` 用在變更時：引擎的變更檢查收了這個值但不使用，本機也沒有效果，不修。
    - `archive --yes`：本機也沒有讀取（封存本來就不詢問），不修。
    - `new artifact --new` 用在 proposal、design、tasks 時：命名主閘只管規格，本機也沒有效果，不修。
    - `show --deltas-only`、`show --requirements`：兩種模式都沒有讀取，本機也沒有效果，不修。

    `review carry` 沒有 `remote_` 函式，連到遠端時整個動詞明確拒絕。
- [x] 3.2 更新使用者文件：`docs/verb-contract.md` 與 `docs/verb-contract.zh-TW.md` 的「兩種模式的輸出差異」第 9 項、封存端點的路徑與說明、`PUT /changes/{name}/artifacts/{artifact}` 的 body、握手回應的 `capabilities.archiveFlags`，都寫成新的行為，並說明 Server 太舊時兩個動詞各自的結果、有寫入權限的人能跳過檢查與宿主怎麼拒絕。驗證：兩個語言版本的內容一致；在兩份文件搜尋 `skip-specs`、`carryReview`、`contextSnapshots`，每一處都已對照過。 <!-- speclink-task:tsk_01MAQESE36B4C3TG3YFDWAQSHY -->
  - 完成註記（2026-12-26）：兩份文件搜尋 `skip-specs`、`carryReview`、`contextSnapshots`，每一處都對照過。`docs/getting-started.md` 與 `docs/workflow.md`（含中文版）提到這些旗標的句子對本機與遠端都成立，不用改。
- [x] 3.3 安全檢查：用 speclink-audit 的銳邊檢查看這次改到的程式，重點是旗標被靜默忽略的路徑、布林參數寫反、沒有寫入權限的人能不能跳過檢查。驗證：每一項發現都已修正或寫明不修的理由；最後執行 `node --test scripts/*.test.mjs scripts/*/*.test.mjs` 通過。 <!-- speclink-task:tsk_01MAQESE36EMMWN3HWF6YXBFW0 -->
  - 完成註記（2026-12-26）：以三種角度（故意繞過、照抄範例、用法搞混）看過這次改到的程式。
    - 已修正：舊版 Server 會默默丟掉三個旗標，CLI 在送出封存之前就拒絕；`newCapability` 給 `null` 會被當成沒有帶而通過把關，改成回 400；封存方法的五個相鄰布林值改成具名欄位，寫反時看得出來。
    - 沒有寫入權限的人帶任何旗標都得到 403，未結工單的守門與找不到變更的回答也不受旗標影響：由 `crates/host/speclink-host/tests/http_door.rs` 的 `the_archive_flags_give_a_caller_no_way_around_the_other_answers` 守著。執行前掛鉤看得到旗標：由 `the_before_hook_sees_the_archive_flags_the_request_has` 守著。
    - 不修，舊版 Server 忽略 `newCapability`：設計 D3 已決定，結果和以前相同，`speclink validate` 還會警告近似的名稱。
    - 不修，直接呼叫 HTTP 的人把參數名稱寫錯（例如 `skip-specs=true`）時 Server 忽略它：這是所有路由既有的行為，改成拒絕會影響既有的用戶端；文件列出正確的名稱。
    - 不修，用戶端的封存方法本身不檢查 Server 有沒有宣告：只有 CLI 會帶這三個旗標，它先檢查；欄位的說明寫明呼叫端要先檢查。
