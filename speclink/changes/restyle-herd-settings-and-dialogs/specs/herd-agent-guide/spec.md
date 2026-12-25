## MODIFIED Requirements

### Requirement: 第一次寫入前先取得同意
<!-- BEFORE: 對話框只列出要寫入的內容與檔案，按鈕是「寫入」 -->

規則檔裡沒有「Herdr 用法」段落時，Speclink Herd SHALL 先顯示完整的內容與會寫入的檔案，使用者按下確認後才寫。使用者 SHALL 能逐一取消不想寫的 agent。

每一種已安裝的 agent 都還沒選過時，這是第一次開啟：對話框 SHALL 先列出找到了什麼，再列要寫入的內容，確認的按鈕是「加入並開始」。找到的 SHALL 包含連上的 herdr-core 版本、內建的 speclink，以及找到的 agent 名稱與數量。

使用者選「先不要」後，app SHALL NOT 再主動詢問那幾種 agent。還沒連上 herdr-core 時，app SHALL NOT 詢問。

#### Scenario: 同意寫入

- **WHEN** 電腦裝了 Claude Code 與 Codex，使用者第一次打開 Speclink Herd、連上 herdr-core 0.1.23，並在對話框按「加入並開始」
- **THEN** 對話框先寫出 hc 0.1.23、speclink 內建與找到 2 個 agent；按下後兩種 agent 的規則檔都多了這一段，畫面列出寫了哪兩個檔案

#### Scenario: 先不要

- **WHEN** 使用者在對話框選「先不要」，之後重開 app 三次
- **THEN** 沒有任何規則檔被建立或修改，對話框沒有再出現，設定頁仍可以打開開關

#### Scenario: 之後才裝了另一種 agent

- **WHEN** 使用者同意過 Claude Code，一週後安裝了 Pi 再打開 app
- **THEN** 對話框只詢問 Pi，沒有再列一次找到了什麼
