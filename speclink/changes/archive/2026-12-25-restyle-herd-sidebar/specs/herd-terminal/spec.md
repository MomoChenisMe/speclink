## MODIFIED Requirements

### Requirement: 終端機卡上方和左欄寫同一個名稱
<!-- BEFORE: 名稱、正在做的事與狀態文字都和左欄的那一列相同 -->

終端機卡的上方 SHALL 以圖示與粗體的名稱開頭，後面接編號與正在做的事，並顯示狀態圓點與狀態文字。名稱、編號、正在做的事與圓點的顏色 SHALL 和左欄的那一列相同。左欄只寫圓點的狀態，這裡 SHALL 仍然寫出文字。

#### Scenario: 對照左欄

- **WHEN** 左欄的 `t18k` 那一列寫著 `bulk-export` 與「實作」，圓點是藍色，使用者點它
- **THEN** 終端機卡上方依序是圖示、`bulk-export`、`t18k` 與「實作」，並有藍色圓點與「工作中」

#### Scenario: 狀態改變

- **WHEN** 使用者正在看 `t18k`，它從工作中變成在問使用者問題
- **THEN** 上方在 1 秒內換成橘色圓點與「在問你問題」

### Requirement: 看過做完的 agent 時記下來
<!-- BEFORE: 情境「看過之後變灰」寫左欄有狀態文字「做完了」；行為不變 -->

Speclink Herd 的視窗在最前面，而且主區正在顯示一個回報 `done` 的 agent 滿 1 秒時，SHALL 在那個終端機貼上標籤 `flockbell.seen`，值是它目前的 `turn`。

#### Scenario: 看過之後變灰

- **WHEN** 左欄 `t18k` 的圓點是綠色，使用者點進去看了 3 秒
- **THEN** 左欄 `t18k` 的圓點變成灰色，flockbell 的「做完了」裡也不再有它

#### Scenario: 在背景時做完

- **WHEN** 主區開著 `t18k`，但使用者正在用別的 app，這時 `t18k` 做完
- **THEN** `t18k` 維持綠色，直到使用者回到 Speclink Herd
