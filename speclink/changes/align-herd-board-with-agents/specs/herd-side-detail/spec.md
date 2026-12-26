## ADDED Requirements

### Requirement: 在看板清單與正在看的一項之間切換

右欄的標題列 SHALL 有「看板清單」的切換圖示，排在「查規格和手冊」左邊，樣子與行為和它相同。詳情與清單上 SHALL 在同一個位置，螢幕閱讀器 SHALL 念得出現在是不是在看清單。

- 正在看一項時按下，右欄 SHALL 換成看板清單；再按一下 SHALL 回到按之前的那一項
- 清單與那一項 SHALL 各自停在原本的捲動位置，那一項 SHALL 停在原本的文件
- 終端機、agent 的標記與右欄的寬度 SHALL NOT 改變，鍵盤焦點 SHALL 留在這顆圖示

沒有可以回去的一項時，清單上 SHALL NOT 有這顆圖示：agent 沒有標記，也還沒從清單打開過任何一項。

agent 有標記時，從清單點它標記的那一項 SHALL 等於切回去，看到的和切換之前相同。點別的項目 SHALL 照「從看板清單打開一項」。

agent 的標記換成別的變更或討論時，右欄 SHALL 換成新的那一項，不論當時在看清單還是別的項目。在看哪一個 SHALL 每個終端機各記一份，關掉 app 就忘記。

#### Scenario: 看一眼清單再回來

- **WHEN** `t18k` 標記的是 `bulk-export`，使用者在右欄把任務捲到一半，按「看板清單」，往下捲看完別的變更，再按一次
- **THEN** 右欄先是看板清單，再回到 `bulk-export` 的任務，停在原本捲到的地方；左邊一直是 `t18k`，它的標記沒有變

#### Scenario: 從清單點自己標記的那一項

- **WHEN** `t18k` 標記的是 `bulk-export`，右欄切換成看板清單，使用者點 `bulk-export` 的卡片
- **THEN** 右欄回到 `bulk-export`，標題可以換掉標記，下一步也和看清單之前相同

#### Scenario: 有標記時看別的變更

- **WHEN** `t18k` 標記的是 `bulk-export`，使用者從清單打開 `docs-links`，再按「看板清單」
- **THEN** 右欄先是 `docs-links` 的詳情，標題是一般文字，再回到清單；`t18k` 的標記仍是 `bulk-export`

#### Scenario: 在有標記的 agent 旁邊開工

- **WHEN** `t18k` 標記的是 `bulk-export` 而且閒著，使用者切換到清單，按 `add-export-queue` 的「開工」
- **THEN** 開了一個新的 agent 做 `add-export-queue`，`t18k` 沒有收到任何文字

#### Scenario: 看清單時標記換掉了

- **WHEN** 使用者正在 `t18k` 旁邊看清單，`t18k` 的標記從 `bulk-export` 換成 `add-team-invites`
- **THEN** 1 秒內右欄換成 `add-team-invites`

#### Scenario: 剛開的 agent

- **WHEN** 使用者按「＋」開了 `t21c`，它還沒有標記
- **THEN** 右欄是看板清單，標題列沒有「看板清單」的切換圖示；使用者打開 `docs-links` 之後才有

#### Scenario: 只用鍵盤

- **WHEN** 使用者用 Tab 移到「看板清單」的圖示，按 Enter 兩次
- **THEN** 右欄換成清單再換回來，焦點都在這顆圖示，螢幕閱讀器先念出已按下，再念出沒有按下

## MODIFIED Requirements

### Requirement: 終端機旁邊顯示正在做的變更或討論

<!-- BEFORE: agent 有標記時，右欄只能是標記的那一項 -->

主區是 agent 時，終端機右邊 SHALL 顯示它標記的變更或討論的詳情。它沒有標記時，SHALL 顯示這個專案的看板清單。算在討論上的 agent（`herd-app`）SHALL 顯示那場討論。使用者自己換成清單或別的項目時，SHALL 照「在看板清單與正在看的一項之間切換」。

下列情況終端機 SHALL 用整個寬度：

- 一般終端機
- 專案沒有 Speclink
- 專案的規格在團隊的伺服器上
- agent 離開了專案的資料夾（`herd-app`）

標記改變時，右欄 SHALL 在 1 秒內跟著換；標記清掉時 SHALL 換回看板清單。右欄出現、消失或換內容時，終端機的輸入 SHALL NOT 中斷。

#### Scenario: 進入正在實作的 agent

- **WHEN** 使用者點 `t17p`，它標記的是 `bulk-export`
- **THEN** 左邊是 `t17p` 的終端機，右邊是 `bulk-export` 的任務

#### Scenario: 換標記

- **WHEN** 使用者從右欄的標題把 `t18k` 換成 `add-team-invites`
- **THEN** 右欄換成 `add-team-invites`，終端機的內容不變

#### Scenario: 寫完一部分的提案

- **WHEN** `t20b` 寫完 `export-plan` 的前兩刀停下來，還有一刀沒轉出，使用者進入 `t20b`
- **THEN** 右欄是 `export-plan` 的結論，不是它最後寫的變更

#### Scenario: 標記的變更不存在

- **WHEN** `t18k` 標記的變更已經封存
- **THEN** 右欄說明它已經封存，並提供收起來的按鈕

#### Scenario: 剛開的 agent

- **WHEN** 使用者在 `acme-web` 按「＋」開了 `t21c`，它還沒有標記
- **THEN** 左邊是 `t21c` 的終端機，右邊是 `acme-web` 的看板清單，使用者不必再按任何按鈕

#### Scenario: 開始做之後

- **WHEN** `t21c` 標記了 `add-export-queue`，之後使用者又清掉標記
- **THEN** 右欄先在 1 秒內換成 `add-export-queue`，清掉後換回看板清單

#### Scenario: 一般終端機

- **WHEN** 使用者在 `acme-web` 開一般終端機
- **THEN** 終端機用整個寬度，標題列沒有打開右欄的按鈕

#### Scenario: 離開了專案的資料夾

- **WHEN** 主區是 `acme-web` 的終端機 `t17p`，使用者切到清單以外的 `/work/playground`，再執行 Claude Code
- **THEN** 終端機用整個寬度，沒有出現 `acme-web` 的看板清單，標題列沒有打開右欄的按鈕

### Requirement: 從看板清單打開一項

<!-- BEFORE: 左上角有「‹ 看板」回到清單，回去後焦點在那張卡片的名稱 -->

點看板清單的卡片 SHALL 在右欄打開它的詳情，左邊的終端機不變。左上角 SHALL NOT 有返回的按鈕；回到清單 SHALL 用標題列的「看板清單」，照「在看板清單與正在看的一項之間切換」。用鍵盤打開時，焦點 SHALL 移到這顆圖示。

打開的詳情 SHALL 和有標記時相同：可以換文件、把選到的文字交給左邊的 agent、放大成整頁。清單本身 SHALL NOT 有最下面那一列；打開一項之後，那一列 SHALL 寫出正在做它的 agent；沒有人在做時 SHALL 只有開工或下一步，SHALL NOT 寫左邊的 agent 在做它，也 SHALL NOT 寫做完接什麼。沒有人在做，也沒有開工或下一步時（例如已轉出的討論），SHALL NOT 有那一列。

正在看的那一項不見了（封存或刪除）時，SHALL 說明原因，仍可以回到清單，焦點在「看板清單」的圖示。左邊的 agent 有了標記時，右欄 SHALL 換成標記的那一項。

#### Scenario: 先看內容再決定

- **WHEN** 使用者在 `t21c` 旁邊的清單往下捲，點 `add-export-queue`，看完規格後按「看板清單」回去
- **THEN** 終端機一直是 `t21c`；右欄先是 `add-export-queue` 的詳情，回去後清單停在原本的位置

#### Scenario: 有人在做的也先看內容

- **WHEN** 使用者點 `bulk-export` 的卡片，`t17p` 正在做它
- **THEN** 右欄打開 `bulk-export` 的詳情，最下面寫出 `t17p` 與它的狀態，主區沒有換到 `t17p`

#### Scenario: 問一段規格

- **WHEN** 使用者在打開的詳情選了一段文字，按「交給 agent」
- **THEN** 文字與出處放進 `t21c` 的輸入區，沒有送出，右欄仍是那一項
