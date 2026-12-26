## Why

在連到遠端的 checkout 執行 `speclink archive <change> --skip-specs`，旗標會被丟掉：規格照樣被改寫，指令回報成功，使用者看不出旗標沒有生效。`--no-validate` 也一樣被丟掉，`--mark-tasks-complete` 則得到「任務還沒完成」的拒絕。`speclink new artifact spec <新名稱>` 也有同一類問題：本機會因為沒有帶 `--new` 而拒絕，遠端直接建立，打錯的規格名稱因此多出一份規格。

正式規格 verb-contract 的「模式分岔的單點宣告」規定，兩種模式都能用的動詞不可以有只限本機的旗標。目前的行為違反它，而且最嚴重的一種會改寫使用者明說不要改的正式規格。

目標使用者是用 AI 工具開發、規格放在 Server 的團隊（工程師，以及用自己的系統操作規格的 PM 與 SA）。情境是封存階段（speclink-archive）與提案階段（speclink-propose）。

掃描到的相關規格另有 `change-lifecycle`（單筆封存的任務完成度守門）與 `host-kit`（執行前掛鉤可以拒絕命令）：兩者的規定不變，這次只是讓遠端的 CLI 用得到它們。

## What Changes

- 連到遠端時，`speclink archive` 的 `--skip-specs`、`--no-validate`、`--mark-tasks-complete` 送到 Server，由 Server 的引擎照做，效果和本機相同。
- 宿主的執行前掛鉤看得到這三個旗標的值，可以拒絕這次封存。
- Server 在握手回應裡宣告自己認得封存旗標。Server 太舊、沒有宣告時，帶了這些旗標的封存以非零結束並說明，不送出封存請求。
- 連到遠端時，`speclink new artifact spec <capability>` 沒有帶 `--new` 而名稱是新的，和本機一樣拒絕並列出近似的名稱；帶 `--new` 才建立。
- 連到遠端時，變更的文件不合格（結構檢查不通過、delta 沒有任何操作、同一天同名的變更已經封存過）而封存被拒絕，會印出原因。以前 Server 回 500，使用者只看到伺服器無法使用。
- 更新使用者文件裡「兩種模式的輸出差異」、封存端點與文件寫入端點的說明。

### 三種形態下的結果

| 形態 | 封存旗標 | 新規格名稱的確認 |
| --- | --- | --- |
| 本機 repo | 不變 | 不變 |
| 連到遠端的 checkout | 這次補齊 | 這次補齊 |
| 沒有本機規格檔的內嵌宿主 | 經動詞呼叫入口（`host.dispatch`）本來就會照做；經 HTTP 入口（`host.handleRequest`）這次補齊 | 同左 |

### 相容性影響

- 子指令、旗標名稱、stdin 與成功時的 exit code 都不變。封存與建立規格的成功輸出逐位元不變。
- **BREAKING**（遠端）：以前在遠端帶 `--skip-specs` 封存會照樣改寫規格並成功；現在真的不改寫。以前帶 `--mark-tasks-complete` 會被拒絕；現在會把任務全部勾選並封存。
- **BREAKING**（遠端）：以前沒有帶 `--new` 就能在遠端建立新名稱的規格；現在會被拒絕，補上 `--new` 重跑即可。
- 有寫入權限的人因此能在遠端跳過封存前的檢查，和本機與 `host.dispatch` 相同。要限制的宿主用執行前掛鉤拒絕。
- 新 CLI 連舊 Server：帶封存旗標會被拒絕（不會誤封存）；建立新名稱的規格維持以前的行為。舊 CLI 連新 Server：行為不變。
- 封存端點對文件不合格的變更回 409 `refused`，以前是 500 `internal`。`host.dispatch` 的錯誤碼不變。
- Speclink Desktop 的封存不變；遠端封存被文件不合格擋下時，看得到原因。Speclink Desktop 不寫入變更的文件，不受新規格名稱的把關影響。

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `verb-contract`: 新增「遠端封存的旗標」，規定連到遠端時三個旗標的效果，以及 Server 太舊時的拒絕；「動詞人眼輸出的兩模式同形」的分歧清單加上封存的本機備份行；「內嵌宿主的人眼輸出不印路徑行」裡「分歧清單不變」改成「不因本需求而改變」，行為不變
- `server-verb-api`: 新增封存端點接受三個旗標的規定
- `client-protocol`: 新增握手宣告封存旗標的欄位，以及文件寫入請求帶新 capability 確認的選填欄位
- `capability-naming-guard`: 「建立點主閘——未收錄名稱預設拒絕」改為在連到遠端的 checkout 也適用

## Impact

- Affected specs: `verb-contract`、`server-verb-api`、`client-protocol`、`capability-naming-guard`
- Affected crates: speclink-core（只有封存拒絕的錯誤型別）、speclink-protocol、speclink-remote、speclink-host、speclink-cli、speclink-desktop（只有呼叫端的參數形狀）
- Affected code:
  - New: (none)
  - Modified:
    - `crates/protocol/speclink-protocol/src/binding.rs`
    - `crates/protocol/speclink-protocol/src/command.rs`
    - `crates/protocol/speclink-remote/src/client.rs`
    - `crates/protocol/speclink-remote/tests/it/client_errors.rs`
    - `crates/protocol/speclink-remote/tests/it/typed_client.rs`
    - `crates/engine/speclink-core/src/command/tests.rs`
    - `crates/engine/speclink-core/src/lifecycle/archive.rs`
    - `crates/host/speclink-host/src/http/error.rs`
    - `crates/host/speclink-host/src/http/routes.rs`
    - `crates/host/speclink-host/tests/http_door.rs`
    - `crates/adapters/speclink-cli/src/remote_base.rs`
    - `crates/adapters/speclink-cli/src/verbs/lifecycle.rs`
    - `crates/adapters/speclink-cli/src/verbs/new.rs`
    - `crates/adapters/speclink-cli/tests/it/remote_write_path.rs`
    - `crates/host/speclink-server/tests/it/api/command_routes.rs`
    - `crates/host/speclink-server/tests/it/api/discussion_routes.rs`
    - `crates/host/speclink-server/tests/it/api/review_api.rs`
    - `crates/host/speclink-server/tests/it/api/verify_api.rs`
    - `crates/host/speclink-server/tests/it/e2e_cli.rs`
    - `crates/host/speclink-server/tests/it/phase2_chain.rs`
    - `apps/desktop/src-tauri/src/remote.rs`
    - `docs/verb-contract.md`
    - `docs/verb-contract.zh-TW.md`
  - Removed: (none)
