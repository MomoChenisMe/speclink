## ADDED Requirements

### Requirement: 點卡片打開整頁詳情，點 agent 進入終端機

點變更或討論的卡片時，主區 SHALL 換成它的整頁詳情，不看有沒有 agent、agent 在做什麼。

點卡片下方 agent 的那一列時，主區 SHALL 換成那個 agent 的終端機。

點卡片時，正在做它的 agent SHALL NOT 受影響。

#### Scenario: 有 agent 在做的變更

- **WHEN** `bulk-export` 有 `t17p`（工作中）與 `t19a`（在等使用者），使用者點卡片的名稱或空白處
- **THEN** 主區是 `bulk-export` 的整頁詳情，兩個 agent 照舊

#### Scenario: 點其中一列

- **WHEN** 使用者點 `bulk-export` 卡片上 `t17p` 那一列
- **THEN** 主區是 `t17p` 的終端機

#### Scenario: 還有刀沒轉出的討論

- **WHEN** `export-plan` 已經轉出兩刀、還有一刀沒轉出，寫完提案的 `t20b` 停下來列在它的卡片上，使用者點卡片
- **THEN** 主區是 `export-plan` 的整頁詳情，不是 `t20b` 的終端機

#### Scenario: 正在談的討論

- **WHEN** `t21d` 正在談 `background-exports`，使用者點那張討論卡，再點詳情裡的 `t21d`
- **THEN** 主區先是 `background-exports` 的整頁詳情，再換成 `t21d` 的終端機

## MODIFIED Requirements

### Requirement: 沒有下一步可按時不多占一列

<!-- BEFORE: 有好幾個 agent 時，「⋯」的項目併進點卡片會進入的那一個；「⋯」裡有「看整頁詳情」 -->

有 agent 在做的卡片，沒有下一步的按鈕、也沒有原因要寫時，SHALL NOT 有下一步那一列。agent 在工作中或在等使用者時就是這樣。變更與討論的卡片 SHALL 相同。

這時卡片「⋯」裡的項目 SHALL 併進 agent 的「⋯」，有哪些項目、能不能按與寫出的原因 SHALL NOT 改變。有好幾個 agent 時，SHALL 併進在等使用者的那一個，都沒有在等時 SHALL 併進最早開的。那一列因此消失時，還在那一列或它的選單裡的鍵盤焦點 SHALL 移到這顆「⋯」。

下列情況 SHALL 仍然有這一列：

- 有下一步的按鈕，或正在開工、排著等開工
- 剛送出建議的下一步，agent 還沒開始
- 有建議的下一步，但 agent 出錯或看不出它在做什麼，要寫出不能送的原因

#### Scenario: agent 正在實作

- **WHEN** `t17p` 正在實作 `bulk-export`，狀態是工作中
- **THEN** `bulk-export` 的卡片最下面是 `t17p` 那一列，沒有「停下來之後才有下一步」，也沒有只放「⋯」的一列

#### Scenario: 停下來之後

- **WHEN** `t17p` 做完 `bulk-export` 的程式任務，停下來閒著
- **THEN** 1 秒內卡片下面出現「品質關卡」與卡片自己的「⋯」，`t17p` 的「⋯」只剩它自己的項目

#### Scenario: 用鍵盤送出別的技能

- **WHEN** 閒著的 `t17p` 在做 `bulk-export`，使用者用鍵盤從卡片的「⋯」選「審查」，`t17p` 開始工作，下一步那一列消失
- **THEN** 鍵盤焦點在 `t17p` 的「⋯」上，按 Enter 就打開同樣的項目

#### Scenario: 要等前面的變更

- **WHEN** `bulk-export` 要等 `add-export-queue` 做完，還沒有下一步可以做，正在做它的 `t17p` 出錯停下來
- **THEN** 卡片沒有下一步那一列，`t17p` 那一列寫出「出錯了」，它的「⋯」裡每個不能按的技能旁邊寫出原因

#### Scenario: 忙的時候看整頁詳情

- **WHEN** `t17p` 正在實作 `bulk-export`，使用者打開 `t17p` 的「⋯」，關掉選單後點卡片
- **THEN** 選單裡有「更多技能」與「退回提案中」，沒有「看整頁詳情」；主區換成 `bulk-export` 的整頁詳情，`t17p` 繼續工作

#### Scenario: 兩個 agent 都在忙

- **WHEN** `bulk-export` 有 `t17p`（工作中）與 `t19a`（在問使用者問題）
- **THEN** 「更多技能」在 `t19a` 的「⋯」裡，`t17p` 的「⋯」沒有

#### Scenario: agent 出錯

- **WHEN** 正在做 `bulk-export` 的 `t18k` 遇到錯誤停下來
- **THEN** 卡片仍有下一步那一列，寫出 `t18k` 遇到錯誤，旁邊是卡片的「⋯」

## REMOVED Requirements

### Requirement: 點卡片進入 agent

**Reason**: 同一張卡片會到終端機還是詳情，要看有沒有 agent 才知道，和 Speclink Desktop、終端機右邊的看板清單都不同。

**Migration**: 點卡片下方 agent 的那一列進入終端機；點卡片看內容。見「點卡片打開整頁詳情，點 agent 進入終端機」。
