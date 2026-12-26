# 設定說明

**繁體中文** · [English](configuration.md)

Speclink 的設定分三層：工作流政策寫在 `speclink/config.yaml`，跟著規格走；這個 checkout 接哪些 AI 工具、連哪個遠端，寫在 `.speclink.yaml`；登入憑證放在使用者層，不進專案。環境變數可以在單次執行時蓋過政策。

## <a id="layers"></a>設定放在哪裡

| 位置 | 放什麼 | 誰會讀 | 進版本控制 |
| --- | --- | --- | --- |
| `speclink/config.yaml` | 工作流政策：`schema`、`locale`、`spec_locale`、`tdd`、`audit`、`worktree`、`conversation`、`context`、`rules`、`review`、`subagent_model` | CLI、桌面 app；技能透過 `speclink instructions` 取得生效值，透過 `speclink workflow-config conversation` 取得對話用語 | 是 |
| `.speclink.yaml` | 這個 checkout 的綁定：`tools`、`spec_dir`、`remote` | CLI、桌面 app | 是（裡面沒有憑證） |
| `.speclink/` | 本機工作資料：封存與品質關卡用的快照、生成工具的記錄、遠端專案的唯讀內容快照 | CLI、桌面 app | 否（`speclink init` 會把它加進 `.gitignore`） |
| 使用者層設定目錄 | `credentials.yaml`（這台機器沒有鑰匙圈時，CLI 把存取金鑰存在這裡）、`skill-notice.json`（CLI 技能版本提醒的狀態檔）、`schemas/`（使用者層自訂 schema）、`config.yaml`（`speclink config` 的鍵值） | CLI、桌面 app | 否 |
| 系統鑰匙圈 | 瀏覽器登入與裝置登入的憑證、CLI 與桌面 app 存的存取金鑰（PAT） | CLI 與桌面 app 共用 | 否 |
| `SPECLINK_*` 環境變數 | 單次執行的覆寫 | CLI、Node SDK | 否 |

使用者層設定目錄的位置：

- macOS：`~/Library/Application Support/speclink/`
- Linux：`$XDG_CONFIG_HOME/speclink/`；沒設 `XDG_CONFIG_HOME` 時是 `~/.config/speclink/`
- Windows：`%USERPROFILE%\AppData\Roaming\speclink\`

桌面 app 自己的介面語言與伺服器連線清單存在 app 的資料夾，憑證存在系統鑰匙圈，都不寫進專案。

桌面 app 的「設定」以設定模式開啟：左欄列出分類，「應用程式」下有一般、更新、CLI、伺服器，「關於」下有「關於 Speclink」。一般與 CLI 頁的內容只存在這台機器，「伺服器」頁管理伺服器連線清單。

![桌面 app 的設定模式，左欄是設定分類，右邊是「一般」頁](assets/screenshots/zh-TW/desktop-settings.png)

新設定該放哪裡，照這三條判斷：

- 會改變產出內容的設定（語言、TDD、audit、worktree 流程）是**政策**，放 `speclink/config.yaml`，全隊讀到同一份。
- 只跟這個 checkout 有關的設定（接哪些 AI 工具、連哪個遠端）放 `.speclink.yaml`。
- 個人或 CI 的臨時差異用環境變數，不改任何檔案。

`speclink config` 與 `speclink workflow-config` 是兩回事。`speclink config` 管使用者層 `config.yaml` 的通用鍵值，Speclink 的其他指令都不讀它。工作流政策一律用 `speclink workflow-config` 改。

## <a id="resolution"></a>解析順序

政策值由上往下找，先找到的生效：

| 順序 | 來源 | 說明 |
| --- | --- | --- |
| 1 | `SPECLINK_LOCALE`、`SPECLINK_SPEC_LOCALE`、`SPECLINK_TDD`、`SPECLINK_AUDIT`、`SPECLINK_WORKTREE`、`SPECLINK_CONVERSATION` | 布林變數只認 `true`／`false`（不分大小寫）。`1`、`yes`、空字串都當成沒設，往下一層找。`SPECLINK_CONVERSATION` 只認 `plain`／`technical`（不分大小寫），其他值都當成沒設 |
| 2 | `speclink/config.yaml` | 專案的正式值 |
| 3 | 內建預設 | `locale` 與 `spec_locale` 為 English；`tdd`、`audit`、`worktree` 為關閉；`conversation` 為 `plain`；`schema` 為 `spec-driven` |

另外三件事：

- `.speclink.yaml` 裡的政策鍵（`locale`、`tdd` 等）不會生效，也不會警告。請照原值搬到 `speclink/config.yaml`。
- 環境變數只影響你這台機器上執行的 CLI 與 Node SDK。遠端模式的指引由 server 依團隊設定產生，本機環境變數蓋不過團隊政策。`SPECLINK_CONVERSATION` 是例外：遠端模式下，`speclink workflow-config conversation` 先讀 server 上的那一份，再套用執行 CLI 那台電腦的環境變數，因為講話的方式是個人的選擇。
- 要不要產生兩個 worktree 技能，只看 `speclink/config.yaml` 的 `worktree`。`SPECLINK_WORKTREE` 不影響技能檔。

遠端連線另有兩條順序：

- **連線網址**：`SPECLINK_STORE_URL` 優先，其次是 `.speclink.yaml` 的 `remote.url`。是不是遠端模式只看 `.speclink.yaml` 有沒有 `remote:` 區段，`SPECLINK_STORE_URL` 不會把本機專案切成遠端模式。有 `remote:` 區段、兩邊卻都沒有網址時，指令直接報錯，不會退回本機模式。
- **憑證**：依序找 `SPECLINK_TOKEN` → 鑰匙圈裡的瀏覽器登入或裝置登入 → 鑰匙圈裡的存取金鑰 → 使用者層的 `credentials.yaml`。憑證以伺服器根區分：連線網址在 `/api/speclink/v1` 之前的部分。server 掛在網域根時，伺服器根就是 origin（`scheme://host:port`）；掛在路徑前綴底下時還帶那段前綴，例如 `https://host.example.com/team`。同一台 server 上的專案共用一份登入；同一個主機、不同路徑前綴的兩台 server 各自登入。`speclink auth status` 會告訴你目前用的是哪一層。

## <a id="workflow-config"></a>修改工作流政策

用 `speclink workflow-config`。本機模式改 `speclink/config.yaml`，遠端模式改 server 上的那一份。

| 子指令 | 作用 |
| --- | --- |
| `show [--json]` | 顯示檔案裡的值。不套用環境變數 |
| `conversation [--json]` | 顯示對話用語的有效值 `plain` 或 `technical`，已套用 `SPECLINK_CONVERSATION`。技能跟你說話之前會先執行它 |
| `set <key> <value>` | 改 `locale`、`spec_locale`、`tdd`、`audit`、`worktree`、`conversation` 其中一個 |
| `context --stdin` | 用 stdin 的內容整段取代 `context`。內容只有空白時移除這個鍵 |
| `rules <artifact> --stdin` | 用 stdin 整段取代一個 artifact 的規則，一行一條，空行略過。stdin 為空時移除這一節。`<artifact>` 必須是目前 schema 的 artifact id |
| `review <list> --stdin` | 用 stdin 整段取代一個審查規則清單，一行一條，空行略過。stdin 為空時移除這個清單。`<list>` 是 `critical`、`warning` 或 `suggestion` |
| `review baseline <mode>` | 設定審查關卡要不要檢查內建的 12 條 code smell。`<mode>` 是 `extend`（預設，寫入時移除這個鍵）或 `replace` |
| `subagent-model <station> <tool> <model>` | 設定一個品質關卡在一個 AI 工具裡派出的子代理用哪個模型。`<station>` 是 `review` 或 `verify`；`<tool>` 是 kebab-case 的工具名稱，例如 `claude`、`codex`。`<model>` 給空字串（`""`）時移除這個設定，子代理回到沿用主對話的模型 |
| `subagent-model choices <tool> --stdin` | 用 stdin 整段取代一個 AI 工具的自訂模型清單，一行一個名稱，空行略過。stdin 為空時移除這個清單 |

寫入規則：

- `locale` 只收 `tw`、`ja`、`en`；`spec_locale` 另外收 `auto`（跟著 `locale`）。大小寫要相同。寫「繁體中文」這類名稱會被拒絕，錯誤訊息會列出可用的代碼。
- `tdd`、`audit`、`worktree` 只收 `true`／`false`。設成 `false`（或把 `locale` 設成空字串）會刪掉那一行，回到預設值。
- `conversation` 只收 `plain`／`technical`，大小寫要相同。設成空字串會刪掉那一行，回到 `plain`；設成 `plain` 則保留那一行。
- 寫入只檢查這次改動的值。有人手改檔案、寫了 Speclink 不認得的值（例如 `conversation: casual`）時，Speclink 把那個鍵當成沒設定，改別的鍵的寫入會原樣保留它。`set` 不接受對那個鍵寫入這種值：要修正，用合法的值或空字串再 `set` 一次。`locale`、`spec_locale`、`conversation` 都適用這條規則。
- 所有寫入子指令都有 `--dry-run`：只印出差異，不寫檔。差異逐行比對新舊內容：只有被刪除、新增或移動位置的行會標 `-`／`+`；改動範圍內其餘沒改的行以前後文呈現，夾在兩處改動之間的也一樣。範圍前後另外最多各帶三行沒改的內容。
- `review` 的寫入會整塊取代 `review` 區塊：`extend` 不寫 `baseline` 鍵、清單清空就移除該鍵、整塊沒有內容時移除 `review` 鍵。`review` 區塊內的註解不會保留。
- `review` 或 `subagent-model` 寫入後，指令會檢查本機專案的技能檔。技能檔比引擎舊時，寫入照樣成功，但 stderr 會多一行警告，提示執行 `speclink update`——舊版技能可能不套用審查規則或子代理模型。
- `review` 區塊採嚴格解析：出現不認得的鍵（例如打錯成 `critcal`）、`baseline` 不是 `extend` 或 `replace`、或清單裡有不是字串的條目時，整份檔案視為無法解析。讀這份檔案的指令都會失敗並點名出錯的鍵，直到你改正。
- `subagent-model` 的寫入會整塊取代 `subagent_model` 區塊：某一站或某個清單清空就移除該鍵，整塊沒有內容時移除 `subagent_model` 鍵。工具名稱依字母序寫出，區塊內的註解不會保留。寫入結果和原本相同時（例如移除一個本來就沒有的設定），檔案保持原樣，並印出 `unchanged`。
- `subagent_model` 區塊同樣採嚴格解析：出現不認得的鍵（例如打錯成 `reveiw`）、工具名稱不是 kebab-case 或在同一個 map 裡重複、或值不是字串時，整份檔案視為無法解析。模型名稱不檢查：工具不認得某個名稱時，品質關卡會停在派出子代理的那一步，並顯示工具的錯誤。
- 只改目標那幾行，其他內容與註解原樣保留。檔案無法解析時讀寫都會拒絕，不會蓋掉你的內容。
- 改 `worktree` 會同時產生或移除這個 checkout 的兩個 worktree 技能。還有 worktree 沒收尾時，不能從 `true` 改成 `false`；指令會列出那些 worktree，請先用 `speclink-worktree-merge` 收掉。遠端模式也一樣，但只看得到這個 checkout 的 worktree，見[切換 worktree 政策](verb-contract.zh-TW.md#remote-worktree-policy)。
- 遠端模式下，如果別人剛好同時寫入，指令會失敗並請你重跑，不會蓋掉別人的修改。離線或憑證失效也會直接失敗，不會排隊。

```bash
speclink workflow-config set tdd true --dry-run   # 先看差異
speclink workflow-config set tdd true             # 再寫入
cat CONTEXT.md | speclink workflow-config context --stdin
```

在剛 `speclink init` 完的專案跑第一行，**預期輸出**：

```text
--- a/speclink/config.yaml
+++ b/speclink/config.yaml
@@ -1,5 +1,7 @@
 schema: spec-driven
 
+tdd: true
+
 # Workflow policy (optional)
 # Personal/CI overrides: SPECLINK_LOCALE, SPECLINK_SPEC_LOCALE, SPECLINK_TDD, SPECLINK_AUDIT, SPECLINK_WORKTREE, SPECLINK_CONVERSATION
 #
```

`workflow-config set` 不收 `schema`。要換 schema，用下列任一種方式：

- 直接編輯 `speclink/config.yaml` 的 `schema:` 那一行。
- `speclink schema init <name> --default`：建立一個新的自訂 schema，並設成專案預設。
- 桌面 app「專案設定」的「產出流程」頁。

桌面 app 的「專案設定」改的是同一份檔案，規則也相同；其中「專案設定 › 品質關卡 › 子代理模型」頁改的是同一個 `subagent_model` 區塊。內建技能 `speclink-config` 會從程式碼整理出 `context` 與 `rules`，先給你看差異，你同意後才寫入。政策欄位（含 `worktree`）它會用一張表列出現值，只問你要不要改。審查規則是選用的：可以不設定、附加在內建檢查之後（`extend`），或取代內建檢查（`replace`）。你可以交給它一份提醒清單（貼上或給檔案路徑），它會逐條判斷要放進審查規則、某個 artifact 的產出規則（`rules`），還是不收，並說明理由。審查規則只收你給的，不從程式碼推導。

審查關卡要套用 `review` 區塊，需要這個版本以後的 CLI 與技能檔；升級後請執行 `speclink update`。舊版 CLI 會略過這個區塊。

審查與驗證兩站在執行時透過 `speclink workflow-config show --json` 讀取 `subagent_model`，改了設定不必跑 `speclink update` 就生效；但舊版的技能檔不會讀它，升級後請執行 `speclink update`。工具沒辦法替子代理指定模型時，該站沿用主對話的模型並寫明這一點。Codex 要在 `~/.codex/config.toml` 設 `expose_spawn_agent_model_overrides = true` 才能指定。

### <a id="conversation"></a>技能怎麼跟你說話

`conversation` 決定技能跟你說話的方式：

- `plain`（預設，白話）：技能講這個東西做什麼、對你有什麼不同，不講程式內部的名稱，例如函式名稱、檔案路徑、標記的寫法。你要親手輸入的指令、畫面上看得到的名稱、你自己先講的詞，以及要你親手打開的檔案，照樣會講名稱。
- `technical`（技術）：技能照程式的名稱講。

這個鍵只管技能對你說的話。文件、記錄與工單照樣寫精確的名稱：`plain` 時對話裡省略的檔案路徑與函式名，只要步驟要求寫出依據或位置，照樣寫進記錄。`plain` 不會少問一件事，也不會少回報一件事。

沒有設定這個鍵的專案是 `plain`。所以升級到這一版並執行 `speclink update` 之後，技能會改用白話跟你說話。要改回技術用語，執行一行指令：

```bash
speclink workflow-config set conversation technical
```

也可以在桌面 app 改：「專案設定」的「產出流程」頁、「產出政策」卡的「對話用語」列。在那裡選「白話」等同未設定：儲存時會刪掉 `conversation` 那一行，原本寫 `plain` 也一樣，有效值不變。

只想改自己的，設定 `SPECLINK_CONVERSATION=technical`，不必改任何檔案。遠端模式下，這個鍵讀 server 上的那一份，環境變數取自執行 CLI 的那台電腦。技能每次執行時才讀這個值，所以改了設定不必跑 `speclink update` 就生效；讀不到時（例如離線）用 `plain`。你也可以在對話裡要求換個說法，只管那一次對話。

## <a id="tools"></a>AI 工具與自訂工具

`.speclink.yaml` 的 `tools` 決定要為哪些 AI 工具產生技能檔：

| 值 | 技能檔位置 |
| --- | --- |
| `claude` | `.claude/skills/` |
| `codex`（`agents` 是它的別名） | `.agents/skills/` |
| `copilot` | `.github/skills/` |
| `pi` | `.pi/skills/` |
| `cursor` | `.cursor/skills/` |
| 自訂工具描述子 | 描述子的 `skills_dir` |

GitHub Copilot 也會讀 `.claude/skills/` 與 `.agents/skills/`，但它先讀 `.github/skills/`。所以選了 `copilot`，Copilot 用的就是寫給它的那一份。pi 也會讀 `.agents/skills/`，但它先讀 `.pi/skills/`，同名技能用先讀到的那一份；所以同時選 `codex` 與 `pi` 時，pi 啟動會對每個同名技能顯示一則警告，用的仍是 pi 版。pi 要先信任專案才讀專案裡的技能。Cursor 也會讀 `.agents/skills/`、`.claude/skills/` 與 `.codex/skills/`。

改完 `tools` 後執行 `speclink update`。新加的工具會產生技能檔；從清單拿掉的工具，它的 `speclink-*` 技能目錄會被刪除，因此變空的目錄也一併移除。在桌面 app「專案設定」的「AI 工具」頁勾選內建工具時，會自動做同樣的同步。

升級到支援 pi 與 Cursor 的版本後，如果 `tools` 沒有列 `pi` 或 `cursor`，第一次同步會把 `.pi/skills/`、`.cursor/skills/` 下名稱以 `speclink-` 開頭的目錄當成取消勾選的工具刪除，即使那是你以前手動放的。要保留，請在 `tools` 加上 `pi` 或 `cursor`。

已勾選工具的 skills 目錄不能經 symlink 和另一個工具共用同一個目錄（例如把 `.cursor/skills` 連到 `.claude/skills`）：兩個工具會互相覆寫或刪掉對方的技能，所以同步會在寫入任何檔案前以一行錯誤拒絕。請拿掉連結，或取消勾選其中一個工具。連到專案外共用資料夾的 symlink 不受影響。

其他 AI 工具用描述子接上：

```yaml
tools:
  - claude
  - name: my-harness
    skills_dir: .my-harness/skills
    invocation: tool-call
```

| 欄位 | 必填 | 規則 |
| --- | --- | --- |
| `name` | 是 | kebab-case，2–50 個字元，只能用 `a-z`、`0-9`、`-`。不能是 `claude`、`codex`、`agents`、`copilot`、`pi`、`cursor` |
| `skills_dir` | 是 | 專案根目錄下的相對路徑。不能跑出專案、不能是專案根目錄本身，也不能是 `.claude/skills`、`.agents/skills`、`.github/skills`、`.pi/skills` 或 `.cursor/skills`（不分大小寫） |
| `invocation` | 否 | `cli`（預設）：技能寫「執行 `speclink <動詞>`」。`tool-call`：技能寫「呼叫 speclink 工具，參數是 argv 陣列」 |
| `instructions_file` | 否，已棄用 | 不再產生任何內容，只用來讓 `speclink update` 清掉舊版留下的 `SPECLINK` 區塊。留著會在 stderr 印一行棄用提示 |

欄位不合法時，指令印出一行指出欄位的錯誤，並以非零結束。描述子產生的技能沒有 `/speclink-` 斜線指令，也不提 plan mode；內建的 claude、codex、copilot、pi、cursor 不受影響。

舊版允許名為 `copilot`、或 `skills_dir` 是 `.github/skills` 的描述子。升級後 `speclink update` 會拒絕它並以非零結束。刪掉這個描述子，改在 `tools` 寫 `copilot` 即可。名為 `pi` 或 `cursor`、或 `skills_dir` 是 `.pi/skills`、`.cursor/skills` 的描述子也一樣：刪掉描述子，改在 `tools` 寫 `pi` 或 `cursor`。

## <a id="remote"></a>遠端專案

遠端專案的規格由一台 Server 持有。每個設定的歸屬不變，只是「規格放在哪裡」換成 Server：

- `speclink link <url> --repo <name>` 在 `.speclink.yaml` 寫入 `remote:` 區段（`url` 與 `repo`），`speclink unlink` 移除它。有這個區段，這個 checkout 就是遠端專案。
- 工作流政策存在 Server 上。`speclink workflow-config` 讀寫 Server 那一份，本機的 `speclink/config.yaml` 不生效。
- 技能檔由 Server 提供。`speclink update` 向 Server 取得 `tools` 所列工具的技能，版本跟著 Server；Server 沒有宣告技能時，改用 CLI 內建的範本，並在 stderr 說明。
- `.speclink/context/` 是遠端內容的唯讀快照。不要手改：下一次執行 `speclink instructions apply` 會發現它被改過，重新下載並蓋掉你的改動。要刷新也是執行這個指令。
- 憑證不寫進任何專案檔案，所以 `.speclink.yaml` 可以放心 commit。
- CLI 與 Speclink Desktop 用作業系統的信任庫（系統記錄「信任哪些 CA」的清單）檢查 Server 與登入服務的 TLS 憑證。TLS 憑證由組織自己的 CA 簽發時，把那個 CA 裝進作業系統的信任庫就能連線。Speclink 沒有另外指定 CA 的設定，也沒有略過檢查的設定。作業系統完全沒有提供 CA 時（例如沒有安裝 CA 憑證套件的精簡 Linux 容器），改用程式內建的公開 CA 清單。

怎麼啟動示範用 server、三種登入方式、取得技能、斷線後怎麼恢復，見 [Remote 入門](remote-getting-started.zh-TW.md)。啟動示範用 server 用的環境變數（例如 `SPECLINK_PORT`）也在那裡。

### CLI 的技能版本提醒

遠端專案的技能來自 Server。CLI 內建的技能範本比 Server 的舊時，CLI 會提醒你更新 Speclink：

- **什麼時候出現**：在遠端專案執行動詞時，CLI 的技能範本版本比 Server 宣告的舊，stderr 多一行，寫出兩邊的版本與更新的方式：

  ```text
  speclink: this CLI's skill templates (v1.57.0) are older than this server's (v1.58.0) — update Speclink: npm i -g @speclink/cli, brew upgrade speclink, the install script, or the desktop app's updater
  ```

- **多久一次**：同一台 Server 一天最多一次，日期以這台機器的時間為準。
- **不擋操作**：指令照常完成，stdout、`--json` 的輸出與 exit code 都不變。CLI 不會自己更新。
- Server 沒有宣告技能版本時不提醒。`speclink update` 也不印這一行，它的輸出本來就有技能的來源與版本。

提醒的狀態檔是使用者層設定目錄的 `skill-notice.json`（macOS 上是 `~/Library/Application Support/speclink/skill-notice.json`，其他平台的目錄見[設定放在哪裡](#layers)）。它記錄每台 Server 位址上次提醒的日期，不含憑證。刪掉它，當天會再提醒一次。這個檔案讀不到或寫不進去時，CLI 不提醒，也不報錯。

## <a id="free-fields"></a>自由欄位

自由欄位是你掛在變更或討論記錄上的鍵與值，例如工單編號。Speclink 只存放、讀回，不依它們做任何決定。不要把機密放進去。

- 建立時帶入：`speclink new change <name> --field <key>=<value>`、`speclink discuss new <topic> --field <key>=<value>`。`--field` 可以重複。
- 之後修改：`speclink change field set <name> <key>=<value>...`、`speclink change field unset <name> <key>...`；討論記錄用 `speclink discuss field set` 與 `speclink discuss field unset`。
- 第一個 `=` 之後的全部內容都是值。

| 項目 | 規則 |
| --- | --- |
| 鍵 | 以小寫英文字母開頭，之後只能用 `a-z`、`0-9`、`_`、`.`、`-`；最長 64 個字元 |
| 值 | 單行文字，最多 1024 位元組，不能有控制字元（換行也算） |
| 數量 | 一個變更或一份討論記錄最多 32 個鍵 |

不合規則時，指令以非零結束，不寫入任何東西；錯誤訊息只寫出鍵，不寫出值。

本機專案把自由欄位存在變更的 `.meta.yaml` 與討論記錄開頭的 `fields:` 區塊；遠端專案存在 Server 上。規則只在寫入時檢查：你手動寫進 `fields:` 區塊的內容照樣讀得出來。連到還不支援自由欄位的舊版 Server 時，建立照常成功，但 stderr 會警告這些欄位沒有被保存。

已封存的變更與討論記錄不能再改自由欄位，也還沒有依欄位查詢的動詞，見[已知缺口](product-status.zh-TW.md#known-gaps)。

## <a id="reference"></a>完整鍵值參考

### `speclink/config.yaml`

| 鍵 | 值 | 預設 | 用途 |
| --- | --- | --- | --- |
| `schema` | schema 名稱 | `spec-driven` | 新變更使用的產出流程（產出哪些文件、什麼順序） |
| `locale` | `tw`、`ja`、`en` | English | AI 產出文件與報告的語言；review、verify 也用它呈現結果。其餘時候 Agent 用你的語言跟你對話 |
| `spec_locale` | `tw`、`ja`、`en`、`auto` | English | 規格檔的語言；`auto` 跟著 `locale`。`speclink instructions specs` 的 `locale` 欄位回報解析後的規格語言（沒有設定時是 English，`auto` 時是 `locale` 的值），技能照這個欄位的語言寫規格。需求與情境的名稱也用這個語言寫；指向正式規格的名稱（MODIFIED 與 REMOVED 的需求名稱、RENAMED 的舊名稱、沿用的情境名稱）照正式規格的原文，`speclink instructions specs` 的指示會寫明這條規則 |
| `tdd` | `true`／`false` | `false` | 實作時先寫會失敗的測試，再寫程式（紅→綠） |
| `audit` | `true`／`false` | `false` | 實作時對新 API 與參數處理做 sharp-edges 安全檢查 |
| `worktree` | `true`／`false` | `false` | 開啟 worktree 平行實作流程，並產生兩個 worktree 技能 |
| `conversation` | `plain`、`technical` | `plain` | 技能跟你說話的方式：`plain` 不講程式內部的名稱，`technical` 照程式的名稱講。只管技能對你說的話，不影響文件與記錄。見[技能怎麼跟你說話](#conversation) |
| `context` | 多行文字 | 無 | 產生 artifact 時提供給 AI 的專案背景 |
| `rules` | artifact id → 規則清單 | 無 | 各 artifact 的撰寫規則 |
| `review.baseline` | `extend`、`replace` | `extend` | 審查關卡檢查內建 12 條 code smell 再加上專案規則（`extend`），或只用專案規則（`replace`） |
| `review.critical`、`review.warning`、`review.suggestion` | 規則清單 | 無 | 審查關卡 Standards 軸的專案審查規則。規則放在哪個清單，違反時就記成那個嚴重度 |
| `subagent_model.review.<tool>`、`subagent_model.verify.<tool>` | 模型名稱 | 無（沿用主對話的模型） | 在該 AI 工具裡跑審查關卡時兩個子代理用的模型，或跑驗證關卡時子代理用的模型。`/speclink-quality` 沿用這兩個值。Claude Code 收 `sonnet`、`opus`、`haiku`、`fable` |
| `subagent_model.choices.<tool>` | 模型名稱清單 | 無 | 專案共用的某個 AI 工具的自訂模型清單。`speclink workflow-config show --json` 會連同內建清單一起帶出 |

其他鍵會被忽略。

### `.speclink.yaml`

| 鍵 | 值 | 預設 | 用途 |
| --- | --- | --- | --- |
| `spec_dir` | 相對路徑 | `speclink` | 規格目錄的位置，相對於專案根目錄。沒寫時，舊版建立、只有 `openspec/` 的專案照常讀 `openspec/`，直到 `speclink update` 把它搬到 `speclink/`；搬移與 OpenSpec 匯入都不會寫入這個鍵。寫明這個鍵的專案不會自動搬移。這個值目前不檢查，見表格下方的說明 |
| `tools` | 清單 | 無 | 要產生技能檔的 AI 工具：`claude`、`codex`、`copilot`、`pi`、`cursor` 或自訂工具描述子 |
| `remote.url` | 網址 | 無 | 遠端專案的連線網址（project-scoped URL） |
| `remote.repo` | 名稱 | 無 | 這個 repo 在遠端專案裡的註冊名稱；只有一個 repo 的專案可以省略 |

`spec_dir` 目前不檢查絕對路徑與 `../`。寫成絕對路徑，或用 `../` 指到專案根目錄之外，行為未定義：Speclink 不保證這樣的規格目錄能正常運作。唯一的例外是 Node SDK 的 `engine.exportScope()`：它遇到這種寫法會直接拒絕，見[匯出本機專案](sdk-node.zh-TW.md#export-local)。請只寫專案根目錄底下的相對路徑。把規格放在 checkout 之外還不支援，見[已知缺口](product-status.zh-TW.md#known-gaps)。

### 環境變數

| 變數 | 值 | 作用 |
| --- | --- | --- |
| `SPECLINK_LOCALE` | 語言代碼 | 覆寫 `locale` |
| `SPECLINK_SPEC_LOCALE` | 語言代碼或 `auto` | 覆寫 `spec_locale` |
| `SPECLINK_TDD` | `true`／`false` | 覆寫 `tdd` |
| `SPECLINK_AUDIT` | `true`／`false` | 覆寫 `audit` |
| `SPECLINK_WORKTREE` | `true`／`false` | 覆寫 `worktree`；不影響技能檔要不要產生 |
| `SPECLINK_CONVERSATION` | `plain`／`technical`（不分大小寫） | 覆寫 `conversation`；遠端模式下由 CLI 在你的電腦上讀取 |
| `SPECLINK_STORE_URL` | 網址 | 取代 `remote.url`；不會把本機專案切成遠端模式 |
| `SPECLINK_TOKEN` | 存取金鑰 | 遠端憑證，優先於鑰匙圈與 `credentials.yaml`，適合 CI |
| `SPECLINK_TERMINAL_REPORT` | `true`／`false` | `false` 關掉 CLI 在 Herdr 終端機裡貼「正在做哪個變更或討論」標籤的回報；不設或其他值都是開著 |
