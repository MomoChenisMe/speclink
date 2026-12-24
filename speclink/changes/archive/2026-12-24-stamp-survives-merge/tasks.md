## 1. 核對與更新章

- [x] 1.1 核對的判定：照「合併時核對章涵蓋的檔案」與 D2 以加入與刪除的行判斷本變更的內容是否原封不動、D3 核對的唯一實作在 speclink-host，寫入在 speclink-core、D4 每個檔的四種判定，先在新檔 crates/host/speclink-host/src/stamp_carry.rs 寫失敗測試再實作，並在 crates/host/speclink-host/src/lib.rs 掛上模組。測試以真實 git repo 涵蓋——主分支改同檔其他行、只改別的檔、解衝突時改寫本變更的內容、主分支已有相同修改、只有行尾 CRLF 不同、二進位檔、檔名含空白與中文、使用者設定 diff.algorithm=histogram 與 diff.external。核對不寫檔、不改 git 狀態。驗證：`cargo test -p speclink-host stamp_carry` 先失敗後通過 <!-- speclink-task:tsk_01MAGSV0KQPHXVM7HKQKFJHJWF -->
- [x] 1.2 章的更新：照「審查章於合併時沿用」「驗證章於合併時沿用」與 D5 兩站的章一次寫入，先在 crates/engine/speclink-core/src/quality/station/tests.rs 寫失敗測試，再修改 crates/engine/speclink-core/src/quality/station.rs 與 crates/engine/speclink-core/src/lifecycle/model.rs：清章欄位組加上 `*_carried_at`，新增一次更新兩站的寫入函式，先刪工單再寫 metadata。測試涵蓋——只有一站有章時另一站零欄位、輪數累加、複查後刪除的檔移到 missing、刪工單失敗時零寫入、寫 metadata 失敗時章維持舊指紋、重新蓋章移除沿用記錄、沿用後再改檔仍失效。驗證：`cargo test -p speclink-core station` 通過 <!-- speclink-task:tsk_01MAGSV0KQYV7SVC88DBZ2MNFX -->
- [x] 1.3 動詞的參數與輸出：照「review carry 的指令契約」，在 crates/adapters/speclink-verbs/src/families/station.rs 新增 `carry` 子指令（`--base` 與 `--stamped` 必填、`--json` 選填、不讀 stdin、只能在有 checkout 的一端執行），在 crates/adapters/speclink-verbs/src/render/station.rs 產生三種結果的人眼與 JSON 輸出，並把 crates/adapters/speclink-verbs/src/tool.rs 的需要 checkout 動詞清單加上它（「動詞文字的解析只有一份」）。先寫失敗測試。驗證：`cargo test -p speclink-verbs` 通過 <!-- speclink-task:tsk_01MAGSV0KQ7G3P9W5DZ7HBE6QW -->
- [x] 1.4 CLI 接線：在新檔 crates/adapters/speclink-cli/tests/it/stamp_carry.rs（掛進 crates/adapters/speclink-cli/tests/it/main.rs）寫失敗測試，再於 crates/adapters/speclink-cli/src/verbs/station.rs 接起 1.1 到 1.3，執行六項前置檢查。測試涵蓋——第 5 行與第 35 行的重現情境：rebase 後封存被拒、執行 carry 後封存通過；需要複查時 exit 1、stdout 為空、`.meta.yaml` 位元級不變；六項前置檢查各一個拒絕案例；`--base` 以 `-` 開頭時拒絕；`--json` 的鍵與排序；遠端 checkout 照 D7 遠端模式這次不做沿用，非零結束且沒有發出請求。驗證：`cargo test -p speclink-cli --test it stamp_carry` 通過 <!-- speclink-task:tsk_01MAGSV0KQ4SBFWCC54RW7TMZD -->

## 2. 狀態輸出

- [x] 2.1 沿用時間的輸出：照「已蓋章關卡的沿用時間」與「線上關卡欄位帶沿用時間」，先在 crates/adapters/speclink-cli/tests/it/show_detail.rs 與 crates/host/speclink-host/tests/station_wire.rs 寫失敗測試，再讓 crates/engine/speclink-core/src/quality/station.rs、crates/protocol/speclink-protocol/src/query.rs、crates/protocol/speclink-remote/src/convert.rs、crates/host/speclink-host/src/http/wire.rs 帶出選填的 `carriedAt`；沒有記錄時不序列化，既有 golden 的期望值不改。驗證：`cargo test -p speclink-protocol -p speclink-remote -p speclink-host` 與 `cargo test -p speclink-cli --test it show_detail` 通過 <!-- speclink-task:tsk_01MAGSV0KQDCP22EQYWF91NHQV -->
- [x] 2.2 宿主套件拒絕 carry：照「dispatch 的輸入輸出契約」，在 crates/adapters/speclink-node/__test__/host.spec.ts 新增測試，斷言 dispatch `review carry` 以 invalid_argv 拒絕，且 `agentTool` 的動詞清單不含它。驗證：在 crates/adapters/speclink-node 執行 `npm run build` 與 `npm test` 通過 <!-- speclink-task:tsk_01MAGSV0KQSCRZA44X4MJQNETP -->

## 3. 技能

- [x] 3.1 技能的失敗測試：在 crates/engine/speclink-core/tests/it/skill_verbization.rs 為「合併衝突由代理在 worktree 內解決」「合併前核對章」「合併中途停下後的接續」「審查的合併複查呼叫」「驗證的合併複查呼叫」「合併複查的編排」與「蓋章前的預防提醒」新增測試，並改寫 crates/engine/speclink-core/tests/it/render_golden.rs 中斷言「衝突即 abort、退回一般 merge」的測試，使其對應「worktree-merge 技能的收尾流程指示」的新內容；規格不在這個 checkout 的渲染斷言不含 `review carry`。驗證：`cargo test -p speclink-core --test it skill_verbization` 與 `cargo test -p speclink-core --test it worktree_merge_skill` 的新斷言失敗，原因是技能沒有這些規定 <!-- speclink-task:tsk_01MAGSV0KQV21Q4JCGE3KN1TA3 -->
- [x] 3.2 合併技能：照 D1 在 worktree 內核對完才合併進主分支、D6 衝突由代理在 worktree 內解決、D9 主分支在過程中又前進時重做一次、D10 以本機 git 參照記住上一次沒做完的合併，改寫 crates/engine/speclink-core/assets/skills/worktree-merge.md 的步驟、成功與停下的輸出、守則清單與下一步；preflight、回報落地、承接基準與清理的規則不變。驗證：3.1 中合併技能的斷言通過 <!-- speclink-task:tsk_01MAGSV0KQV2HGPWXRFNY14CM6 -->
- [x] 3.3 合併複查：照 D8 複查只看指定的檔，沿用兩站的規則與 D11 worktree 內開跑前不再要求先 rebase，修改 crates/engine/speclink-core/assets/skills/station-shared.md、crates/engine/speclink-core/assets/skills/review.md、crates/engine/speclink-core/assets/skills/verify.md、crates/engine/speclink-core/assets/skills/quality.md；一般呼叫的步驟文字不變。驗證：3.1 的其餘斷言與 `cargo test -p speclink-core --test it skill_authoring` 通過 <!-- speclink-task:tsk_01MAGSV0KQJ5VYRPFMZY2HQEFQ -->
- [x] 3.4 資產進版與 golden：crates/engine/speclink-core/src/workspace/init.rs 的 ASSET_VERSION 以開工時的版號為基準進一版，同批刻意更新 crates/engine/speclink-core/tests/golden 與 crates/engine/speclink-core/tests/golden/assets.lock；先 `cargo build -p speclink-cli` 再以新建的執行檔重新產生本 repo 的技能檔。驗證：`cargo test -p speclink-core --test it render_golden` 不帶更新開關通過，golden 的差異只落在 worktree-merge、quality、review、verify 四個技能與版號行 <!-- speclink-task:tsk_01MAGSV0KQS50WRFJ9Q31HS2JA -->
  - 完成註記：golden 另有 speclink-apply-with-worktree 的一句差異，來自 5.1 的排查（見該項），其餘差異只在四個技能與版號行。

## 4. 文件

- [x] 4.1 工作流程文件：照「workflow 文件載明蓋章前的預防規矩」，修改 docs/workflow.md 與 docs/workflow.zh-TW.md 的 worktree 一節與品質關卡共同規則：合併後章的三種結果、衝突由代理解決並說明、遠端專案不核對的原因、中途停下後重跑同一個技能；並修正 speclink/specs/worktree-merge-skill/spec.md 的 Purpose 段落中「衝突時停下來交回給人判斷」的敘述。驗證：`node --test scripts/*.test.mjs scripts/*/*.test.mjs` 通過，中英兩版逐條對應 <!-- speclink-task:tsk_01MAGSV0KQET3C2M981YHF7K6Z -->
- [x] 4.2 契約與限制文件：docs/verb-contract.md 與 docs/verb-contract.zh-TW.md 加上 `review carry` 的輸出、exit code 與 `carriedAt`，並把讀取本機 git 的子指令由四個改為五個；docs/sdk-node.md 與 docs/sdk-node.zh-TW.md 加上 `carriedAt`；docs/product-status.md 與 docs/product-status.zh-TW.md 的宿主限制加上 `review carry`，並記下「遠端專案不沿用章，自行比對指紋的宿主仍會看到內容不同」這個缺口。驗證：`node --test scripts/*.test.mjs scripts/*/*.test.mjs` 通過 <!-- speclink-task:tsk_01MAGSV0KQ1JCZCTJCMXS2D0SF -->

## 5. 同類位置與實際走一次

- [x] 5.1 同類位置排查：在 crates/engine/speclink-core/assets/skills、docs、integrations 與 speclink/specs 搜尋 `rebase --abort`、`merge node`、`合併節點`、`Never resolve`、`turn the stamp stale`、`review prepare`、`四個子指令`，逐一標明修正或不修的理由；已知不修的是 apply-with-worktree 收尾時的 rebase（那時沒有章）。驗證：完成註記列出每個寫法的命中檔案與處置，重跑搜尋後只剩標明不修的命中 <!-- speclink-task:tsk_01MAGSV0KQCPHQXAJ1G1VDQ2RT -->
  - 完成註記（搜尋範圍：crates/engine/speclink-core/assets/skills、docs、integrations、speclink/specs）：
  - `rebase --abort`：apply-worktree-post.md 不修（收尾時還沒有章，見 design 的 Non-Goals）；worktree-merge.md 是新寫法（只在使用者選擇不繼續時用）；speclink/specs 的 worktree-apply-skill 不修（同前）、worktree-merge-skill 由本變更的 delta 在封存時取代。
  - `merge node`、`合併節點`：worktree-merge.md、docs/workflow.md、docs/workflow.zh-TW.md 是新寫法（說明不留合併節點）；speclink/specs/worktree-merge-skill 由 delta 取代。
  - `Never resolve`：manual.md 不修（講的是規格之間的矛盾，不是 git 衝突）；其他檔沒有命中。
  - `turn the stamp stale`：沒有命中。quality.md 的同義句「a rebase after the stamps would turn them stale」不修，它只用在 worktree 以外的分支，那裡仍然成立。
  - `review prepare`：apply.md、apply-worktree-pre.md、apply-worktree-post.md、quality.md、worktree-merge.md、docs/workflow 兩版的用法不變；docs/verb-contract、docs/sdk-node、docs/product-status 各兩版列出需要 checkout 的動詞，已補上 `review carry`；integrations 與 speclink/specs 的 terminal-activity-report、change-plan、worktree-apply-skill、change-diff-scope 講的是這個動詞本身，不修；speclink/specs 的 command-runtime、node-sdk、quality-skill、worktree-merge-skill 由 delta 取代。
  - `四個子指令`：docs/verb-contract.zh-TW.md 已改為五個，英文版同步；沒有剩下的命中。
  - 另外找到一處同類敘述：apply-worktree-post.md 寫「a conflict there is the user's call, not yours」，合併改由代理解衝突後不再成立，已改寫。
- [x] 5.2 實際走一次合併：在暫存資料夾建立拋棄式 repo，以新建的執行檔依改寫後的合併技能走三種情境——零衝突但同檔、有衝突、複查中途停下後重跑——每種都到主 checkout 封存成功為止，紀錄指令與結果；結束後刪除暫存資料夾。最後跑 `node --test scripts/*.test.mjs scripts/*/*.test.mjs`。驗證：完成註記列出三種情境的 `review carry --json` 結果與封存的 exit code（皆為 0），node 測試通過 <!-- speclink-task:tsk_01MAGSV0KQ1DY7GCEAB011VCD0 -->
  - 完成註記（2026-12-24，以 target/debug/speclink 在拋棄式 repo 依技能的步驟走，每個 repo 有真的 worktree 與兩站的章；檢查輪由腳本寫入，沒有派子代理）：
  - 零衝突但同檔：`review carry --json` 為 `state: carried`、app.txt `sameEdit`、src/lib.rs `unchanged`，exit 0；主 checkout 封存 exit 0。
  - 有衝突：複查前 `state: needsRecheck`、exit 1；複查 app.txt 之後 `state: carried`、app.txt `rechecked`，exit 0；封存 exit 0。
  - 複查中途停下後重跑：第一次停在審查輪寫完、驗證輪沒寫時，主分支又前進一個 commit；重跑時參照還在、放棄留下的審查工單、從頭複查，`state: carried`、app.txt `rechecked`，exit 0；封存 exit 0。
  - 另走一種：核對後主分支又前進，fast-forward 被拒，更新參照後重做一次，兩次 `review carry` 都是 `carried`、`sameEdit`，封存 exit 0。
  - 四個 repo 的主分支都沒有合併節點、`refs/speclink` 都已刪除；暫存資料夾已刪除。

## 6. 第一輪品質檢查的補強

- [x] 6.1 核對指令涵蓋多出來的檔與換位置的行：照「合併時核對章涵蓋的檔案」「review carry 的指令契約」與 D2 以加入與刪除的行判斷本變更的內容是否原封不動、D12 合併後才多出來的檔也要複查，先在 crates/host/speclink-host/src/stamp_carry.rs 與 crates/adapters/speclink-cli/tests/it/stamp_carry.rs 寫失敗測試，再修改 stamp_carry.rs；「從不記錄的檔」沿用 crates/engine/speclink-core/src/lifecycle/tasks.rs 既有的判斷，不另寫一份。測試涵蓋——主分支沒動過的檔裡把自己的行搬到別處、主分支把章內的檔改名（複查前兩個路徑都是 `changed`、複查後都是 `rechecked`，而且新路徑進入章的範圍）、合併時多改了章沒涵蓋的檔、多出來的只有技能檔與規格資料夾的檔時不列入、蓋章時就改過而章沒有的檔不列入。驗證：`cargo test -p speclink-host stamp_carry` 與 `cargo test -p speclink-cli --test it stamp_carry` 先失敗後通過 <!-- speclink-task:tsk_01MAM8D9FAHYYMNX5Y0W8K5KF3 -->
- [x] 6.2 合併技能的接續與複查清單：照「worktree-merge 技能的收尾流程指示」「合併衝突由代理在 worktree 內解決」「合併前核對章」「合併中途停下後的接續」與 D6 衝突由代理在 worktree 內解決、D10 以本機 git 參照記住上一次沒做完的合併、D12 合併後才多出來的檔也要複查，先在 crates/engine/speclink-core/tests/it/skill_verbization.rs 寫失敗測試，再修改 crates/engine/speclink-core/assets/skills/worktree-merge.md：認出停在 rebase 途中與已經落地的合併並接著做、重跑一律先測試、清單含多改到的檔、已提交的檔先補進完成紀錄、三個參照的建立與刪除、繼續 rebase 不開編輯器。兩種渲染都要斷言。驗證：`cargo test -p speclink-core --test it skill_verbization` 通過 <!-- speclink-task:tsk_01MAM8D9FBTD4X4R1NMQ5YFMMT -->
- [x] 6.3 合併複查的標記與重疊：照「審查的合併複查呼叫」「驗證的合併複查呼叫」「合併複查的編排」與 D8 複查只看指定的檔，沿用兩站的規則，先在 crates/engine/speclink-core/tests/it/skill_verbization.rs 寫失敗測試，再修改 crates/engine/speclink-core/assets/skills/station-shared.md 與 crates/engine/speclink-core/assets/skills/quality.md：以 recheck 參照辨認複查留下的工單、兩站都沒有工單時清掉參照、原因只有另一個未封存的變更也改過同一個檔時選取全部片段後繼續。驗證：`cargo test -p speclink-core --test it skill_verbization` 與 `cargo test -p speclink-core --test it skill_authoring` 通過 <!-- speclink-task:tsk_01MAM8D9FB2E4EV3BQK31MFJTQ -->
- [x] 6.4 資產、文件與實際走一次：ASSET_VERSION 維持這個變更已進的版號（還沒 push），重新產生 crates/engine/speclink-core/tests/golden、assets.lock 與本 repo 的技能檔；docs/workflow、docs/verb-contract 各兩版寫明多出來的檔也要複查、停下後重跑會先測試。再以新建的執行檔在拋棄式 repo 走五種情境，每種都到主 checkout 封存成功為止：解衝突途中停下後重跑、主分支把章內的檔改名、合併時多改了章沒涵蓋的檔、落地後清理前中斷再重跑、主分支上另一個未封存的變更也改過同一個檔。驗證：`cargo test -p speclink-core --test it render_golden` 不帶更新開關通過，`node --test scripts/*.test.mjs scripts/*/*.test.mjs` 通過，完成註記列出五種情境的核對結果與封存的 exit code（皆為 0） <!-- speclink-task:tsk_01MAM8D9FBRJXDXAP7587TZHB8 -->
  - 完成註記（2026-12-24，以新建的執行檔在拋棄式 repo 依改寫後的技能逐步走；檢查輪由腳本寫入，沒有派子代理）。每種情境最後都在主 checkout 封存，exit code 皆為 0，主分支沒有合併節點，`refs/speclink` 全部刪除：
  - 解衝突途中停下後重跑：重跑時 worktree 顯示 `detached`，由 `rebase-merge/head-name` 認出，先做完 rebase（環境的 `GIT_EDITOR` 設成會失敗的程式，前置的 `GIT_EDITOR=true` 仍然有效）；app.txt `changed` → 複查後 `rechecked`，`state: carried`。
  - 主分支把章內的 app.txt 改名為 moved.txt：複查前兩個路徑都是 `changed`；moved.txt 先補進完成紀錄，複查後兩個都是 `rechecked`，`state: carried`。
  - 合併時多改了章沒涵蓋的 other.txt：複查前 `changed`，補進完成紀錄並複查後 `rechecked`，`state: carried`。
  - 落地後、清理前中斷再重跑：走兩種停法（回報落地之後，主分支又前進一個 commit；worktree 已移除、分支還在），重跑都認出已經落地，只做剩下的清理，主 checkout 的起點是合併前的 commit。
  - 主分支上另一個未封存的變更也改過 app.txt：scope 回報 `needsInput`，原因只有 `active change 'other' also claims: app.txt`，選取全部片段後 `resolved`；複查後 `rechecked`，`state: carried`。
  - 另外重走參照改過的兩條路：複查中途停下（留下 recheck 參照與一張工單）後重跑、fast-forward 被拒後重做一次，封存 exit 0。
- [x] 6.5 第二輪品質檢查的補強：照「審查的合併複查呼叫」「驗證的合併複查呼叫」「合併中途停下後的接續」與 D8 複查只看指定的檔，沿用兩站的規則、D10 以本機 git 參照記住上一次沒做完的合併，先在 crates/engine/speclink-core/tests/it/skill_verbization.rs 寫失敗測試，再修改 crates/engine/speclink-core/assets/skills/station-shared.md 與 crates/engine/speclink-core/assets/skills/worktree-merge.md：任一站留有複查的工單時兩站的一般呼叫都停下、簡報寫明清單內已被移除的檔、落地後又有新 commit 時保留第一次記下的合併前 HEAD、補紀錄途中中斷時說明怎麼還原。之後重新產生 crates/engine/speclink-core/tests/golden、assets.lock 與本 repo 的技能檔（ASSET_VERSION 不變）。驗證：`cargo test -p speclink-core --test it` 不帶更新開關通過；以新建的執行檔在拋棄式 repo 走落地後又提交、記下合併前 HEAD 後中斷兩種情境，都到主 checkout 封存 exit 0，而且品質關卡的起點符合條文 <!-- speclink-task:tsk_01MAMA2SFDDVP639AKC0Y42J7A -->
  - 完成註記（2026-12-24，以新建的執行檔在拋棄式 repo 依改寫後的技能逐步走；檢查輪由腳本寫入，沒有派子代理）。每種都在主 checkout 封存 exit 0：
  - 落地後又在 worktree 提交：有章與沒章各走一次。重跑時保留第一次的 merge-onto 參照，新的一筆也併入；品質關卡的起點都是第一次落地前的主分支 commit。有章的那次先補紀錄並複查，核對因章已更新而被拒一次，更新 pre-merge 參照後 `state: carried`。
  - 記下合併前 HEAD 之後、fast-forward 之前中斷，主分支又前進一個 commit：重跑時共同祖先就是記下的 commit，參照刪除；品質關卡的起點是這一次的合併前 HEAD。
  - 補紀錄途中（`task undone` 之後）中斷：`main..HEAD` 沒有 commit，reflog 找得到原本的 commit，照提示的兩行還原後工作目錄乾淨，重跑後 `state: carried`。
  - 複查清單內有合併時刪掉的檔：複查後 `rechecked`，`state: carried`。
  - 6.4 的五種情境，以及複查中途停下、fast-forward 被拒兩條路，以新的步驟重走一次，封存都是 exit 0。
