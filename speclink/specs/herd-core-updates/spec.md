# herd-core-updates Specification

## Purpose

Speclink Herd 怎麼知道 herdr-core 有新版、怎麼告訴使用者，以及在什麼情況下替使用者更新。邊界在於此 capability 只管 herdr-core，不含 Speclink Herd 自己、Speclink 指令或 Herdr 視窗的更新，也不含第一次安裝。

## Requirements

### Requirement: 自動檢查新版

連上 herdr-core 後，距離上次成功檢查滿 24 小時，或還沒有成功檢查過時，Speclink Herd SHALL 檢查一次官方發佈的最新版。app 一直開著時也一樣，每小時看一次是不是該檢查了。檢查 SHALL NOT 送出使用者、專案或電腦的識別資料。

檢查失敗時 SHALL NOT 跳出提示，一小時後再試一次。

#### Scenario: 打開 app 時檢查

- **WHEN** 使用者打開 app，距離上次檢查 30 小時
- **THEN** app 檢查一次，設定頁的上次檢查時間更新

#### Scenario: 剛檢查過

- **WHEN** 使用者打開 app，距離上次成功檢查 2 小時
- **THEN** app 不再檢查，沿用上次的結果

#### Scenario: 沒有網路

- **WHEN** 檢查時沒有網路
- **THEN** 左欄沒有任何變化，設定頁寫出上次成功檢查的時間與這次失敗

#### Scenario: 失敗之後網路恢復

- **WHEN** 上一次檢查失敗，一小時後網路已經恢復，app 還開著
- **THEN** app 自己再檢查一次，成功之後設定頁不再提上次的失敗


<!-- @trace
source: add-herd-core-updates
updated: 2026-12-25T02:14:35+08:00
-->

---
### Requirement: 有新版時在左欄下方提示

官方的最新版比執行中的 herdr-core 新時，左欄下方 SHALL 顯示有新版與版本號。按下後 SHALL 顯示目前版本、最新版本與官方的更新說明。

使用者 SHALL 能略過這一版；略過後左欄 SHALL NOT 再提示這一版，設定頁仍看得到。

#### Scenario: 有新版

- **WHEN** 執行中的是 0.1.23，官方最新是 0.1.24
- **THEN** 左欄下方出現「hc 0.1.24 可以更新」，按下去看得到更新說明

#### Scenario: 略過這一版

- **WHEN** 使用者略過 0.1.24，三天後官方發佈 0.1.25
- **THEN** 三天內左欄沒有提示，之後提示的是 0.1.25

#### Scenario: 已經是最新

- **WHEN** 執行中的和官方最新都是 0.1.24
- **THEN** 左欄下方沒有提示，設定頁寫「已經是最新」


<!-- @trace
source: add-herd-core-updates
updated: 2026-12-25T02:14:35+08:00
-->

---
### Requirement: 使用者按了才更新

Speclink Herd SHALL 只在使用者按下「更新」後更新 herdr-core，SHALL NOT 自動更新。更新 SHALL 使用 herdr-core 自己的更新方式，執行中的 agent SHALL NOT 因此中斷。

按下之前，畫面 SHALL 說明 agent 會繼續執行、畫面會短暫重新連線。

#### Scenario: 有 agent 在工作時更新

- **WHEN** 三個 agent 在工作，使用者按「更新」
- **THEN** 更新完成後三個 agent 都還在工作，左欄恢復連線，版本是新的

#### Scenario: 更新失敗

- **WHEN** 下載到一半網路中斷
- **THEN** herdr-core 仍是原本的版本，畫面顯示失敗的原因，可以再試一次

#### Scenario: 更新中關掉視窗

- **WHEN** 更新進行中，使用者結束 Speclink Herd
- **THEN** 更新仍會做完，下次打開 app 時顯示的是實際的版本

#### Scenario: 更新太久

- **WHEN** 按下「更新」10 分鐘後還沒有做完
- **THEN** 畫面說明更新還在背景進行，使用者可以關閉它繼續工作；更新結束後，畫面顯示新的版本或失敗的原因


<!-- @trace
source: add-herd-core-updates
updated: 2026-12-25T02:14:35+08:00
-->

---
### Requirement: 用套件管理程式安裝的只給指令

herdr-core 回報自己由套件管理程式安裝時，Speclink Herd SHALL NOT 顯示「更新」按鈕。有新版而且 app 支援它的溝通方式時，SHALL 顯示是哪一種套件管理程式與怎麼更新；那一種有固定的更新指令時，SHALL 附上指令和複製按鈕。

#### Scenario: 用 Homebrew 安裝

- **WHEN** herdr-core 回報由 `homebrew` 安裝，而且有新版
- **THEN** 畫面說明要用 Homebrew 更新並提供指令，沒有「更新」按鈕

#### Scenario: 用 Nix 安裝

- **WHEN** herdr-core 回報由 `nix` 安裝，而且有新版
- **THEN** 畫面說明要改自己的 Nix 設定來更新，沒有提供指令，也沒有「更新」按鈕

#### Scenario: 不認得的安裝方式

- **WHEN** herdr-core 回報的安裝方式不在 app 認得的清單裡
- **THEN** 畫面寫出它回報的名稱，說明用原本的安裝方式更新，沒有提供指令


<!-- @trace
source: add-herd-core-updates
updated: 2026-12-25T02:14:35+08:00
-->

---
### Requirement: 新版不相容時先更新 Speclink Herd

官方最新版的溝通方式版本比 app 支援的新時，Speclink Herd SHALL NOT 顯示「更新」按鈕，SHALL 說明要先更新 Speclink Herd。

#### Scenario: 溝通方式換了

- **WHEN** app 支援第 1 代，官方最新版是第 2 代
- **THEN** 提示寫出有新版但要先更新 Speclink Herd，使用者沒有辦法從 app 裡按到更新


<!-- @trace
source: add-herd-core-updates
updated: 2026-12-25T02:14:35+08:00
-->

---
### Requirement: 有新版時標示設定的「更新」分類

左欄下方正在提示有新版時，設定的「更新」分類旁 SHALL 有一個圓點，螢幕閱讀器 SHALL 念出有新版。使用者略過這一版後 SHALL NOT 顯示圓點。

#### Scenario: 打開設定時看到圓點

- **WHEN** 執行中的是 0.1.23，官方最新是 0.1.24，使用者打開設定
- **THEN** 分類「更新」旁有圓點，其他分類沒有

#### Scenario: 略過之後

- **WHEN** 使用者略過 0.1.24，再打開設定
- **THEN** 「更新」旁沒有圓點，頁面裡仍看得到有 0.1.24


<!-- @trace
source: add-herd-core-updates
updated: 2026-12-25T02:14:35+08:00
-->

---
### Requirement: 設定頁顯示版本與檢查時間

設定 SHALL 有「更新」分類，顯示執行中的版本、官方最新版、上次檢查的時間，以及「再檢查一次」。

#### Scenario: 手動檢查

- **WHEN** 使用者按「再檢查一次」，這時沒有網路
- **THEN** 頁面說明檢查失敗的原因，上次成功檢查的時間不變

#### Scenario: 還沒連上 herdr-core

- **WHEN** herdr-core 沒有在執行，使用者打開「更新」
- **THEN** 頁面說明連上之後才能比較版本，沒有「更新」按鈕

<!-- @trace
source: add-herd-core-updates
updated: 2026-12-25T02:14:35+08:00
-->

---
### Requirement: 有新版時右下角出現提示卡

左欄下方開始提示有新版時，右下角 SHALL 出現一張提示卡，寫出新版本，以及：

| hc 的狀態 | 卡片另外寫出 |
| --- | --- |
| 可以從 app 裡更新 | 目前的版本；更新時 agent 和終端機不會中斷，畫面會短暫重新連線 |
| 由套件管理程式安裝 | 目前的版本；要用原本的安裝方式更新 |
| 要先更新 Speclink Herd | 要先更新 Speclink Herd |

卡片 SHALL 留到使用者按下按鈕；別的通知出現時可以先蓋住它，那一則不見後 SHALL 再回來。卡片出現，或使用者按卡片上的按鈕時，SHALL NOT 拿走終端機的鍵盤焦點；按鈕打開對話框時，關閉後焦點 SHALL 回到終端機。

| 按鈕 | 做什麼 |
| --- | --- |
| 更新 | 開始更新，並顯示進度 |
| 改了什麼 | 顯示官方的更新說明 |
| 知道了 | 收起卡片，這一版之後不再出現，重開 app 也一樣 |

不能從 app 裡更新時（表的後兩列），卡片 SHALL NOT 有「更新」。

按「知道了」之後，左欄下方的那一行與設定的圓點 SHALL 仍在；略過這一版時，卡片 SHALL 一起收起。

對話框開著時 SHALL 等它關閉才出現。卡片 SHALL NOT 蓋住右欄最下面的按鈕與終端機下方的快捷鍵提示。

#### Scenario: 從卡片更新

- **WHEN** 執行中的是 0.1.23，官方最新是 0.1.24，使用者按卡片上的「更新」
- **THEN** 開始更新並顯示進度，完成後卡片與左欄那一行都不見

#### Scenario: 知道了

- **WHEN** 使用者按「知道了」，之後重開 app
- **THEN** 沒有卡片，左欄下方仍寫著「hc 0.1.24 可以更新」

#### Scenario: 又出了一版

- **WHEN** 使用者在 0.1.24 按過「知道了」，之後官方發佈 0.1.25
- **THEN** 卡片再出現一次，寫的是 0.1.25

#### Scenario: 用 Homebrew 安裝

- **WHEN** herdr-core 回報由 `homebrew` 安裝，而且有新版
- **THEN** 卡片寫出要用原本的安裝方式更新，只有「改了什麼」與「知道了」

#### Scenario: 要先更新 Speclink Herd

- **WHEN** 官方最新是 0.2.0，這一版的 Speclink Herd 還不能用它
- **THEN** 卡片寫「hc 0.2.0 推出了」與「要先更新 Speclink Herd。」，只有「改了什麼」與「知道了」

#### Scenario: 正在和 agent 工作

- **WHEN** 主區是 `t17p`，旁邊有右欄，這時發現有新版
- **THEN** 卡片在終端機的右下角，右欄最下面的按鈕按得到，使用者打的字照樣送進 `t17p`；按「知道了」之後接著打的字也是

<!-- @trace
source: restyle-herd-settings-and-dialogs
updated: 2026-12-26T06:06:11+08:00
-->