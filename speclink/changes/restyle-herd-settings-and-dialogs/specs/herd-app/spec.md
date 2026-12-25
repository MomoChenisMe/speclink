## MODIFIED Requirements

### Requirement: 加入專案
<!-- BEFORE: 只列出現在有終端機在裡面的 git 專案，寫出終端機數量 -->

「加入專案」SHALL 提供兩種方式：選一個資料夾，或勾選 app 找到的專案。

app 找到的專案 SHALL 有兩種來源，同一個資料夾只列一次：

- 現在有終端機在裡面的 git 專案
- Speclink Desktop 最近開啟過的本機專案

已經在清單上的、已經不存在的資料夾與家目錄本身 SHALL NOT 列入。有終端機在裡面的 SHALL 排在前面，其他的最近開啟的在前。

每一項 SHALL 寫出名稱、路徑、有沒有 Speclink，以及下表中第一個成立的說明：

| 情況 | 說明 |
| --- | --- |
| 裡面有 agent | 有幾個 agent 在跑 |
| 裡面只有一般終端機 | 有幾個終端機在跑 |
| 都沒有 | Speclink Desktop 開過 |

確認的按鈕 SHALL 寫出要加入幾個，沒有勾選時 SHALL 停用。

沒有安裝 Speclink Desktop，或讀不到它開過的專案時，SHALL 只列出有終端機的，不說明原因。

#### Scenario: 選資料夾

- **WHEN** 使用者選了 `/work/acme-web`
- **THEN** 左欄多一組 `acme-web`，已經在那個資料夾裡的 agent 立刻列在底下

#### Scenario: 勾選找到的專案

- **WHEN** 有三個 agent 在 `/work/acme-api` 裡工作，使用者打開「加入專案」、勾選 `acme-api` 並按「加入 1 個」
- **THEN** 左欄多一組 `acme-api`，底下有三列

#### Scenario: 加入在 Speclink Desktop 開過的專案

- **WHEN** 使用者在 Speclink Desktop 開過 `/work/mobile-app`，現在沒有終端機在裡面，打開 Speclink Herd 的「加入專案」
- **THEN** 清單上有 `mobile-app`，寫著已經有 Speclink 與「Speclink Desktop 開過」；勾選並加入後，左欄多一組 `mobile-app`

#### Scenario: 兩種來源都有

- **WHEN** `/work/infra` 在 Speclink Desktop 開過，現在也有一個 agent 在裡面，專案沒有 Speclink
- **THEN** `infra` 只有一項，寫著還沒有 Speclink 與「有 1 個 agent 在跑」

#### Scenario: 開過的資料夾已經刪除

- **WHEN** 使用者在 Speclink Desktop 開過的 `/work/old-site` 已經被刪除
- **THEN** 清單上沒有 `old-site`

#### Scenario: 選到 worktree

- **WHEN** 使用者選的資料夾是 `/work/acme-web` 的 git worktree
- **THEN** 加入清單的是主資料夾 `/work/acme-web`

#### Scenario: 選到已經在清單上的專案

- **WHEN** 使用者選的資料夾已經在清單上
- **THEN** 清單不變，畫面告訴使用者這個專案已經加入

#### Scenario: 沒有找到專案

- **WHEN** 沒有終端機在清單以外的 git 專案裡，Speclink Desktop 開過的也都已經加入，使用者打開「加入專案」
- **THEN** 對話框只提供選資料夾，並寫出沒有找到其他專案

### Requirement: 換到收起來的終端機時展開
<!-- BEFORE: 用「完成」離開設定 -->

主區換成收起來的終端機時，左欄 SHALL 展開它上面的每一層，讓它成為看得到的選取列；它這時已經換到別的專案也一樣。其他收起來的 SHALL 維持原樣。

從設定或專案設定回到原本的終端機不算換，收起來的 SHALL 維持原樣。

⌘J 與搜尋 SHALL 仍包含收起來的 agent，順序和展開時相同。

#### Scenario: ⌘J 跳到收起來的

- **WHEN** `t1` 與 `t30` 底下的都收起來，`t1` 開的 `t218` 在等使用者，使用者按 ⌘J
- **THEN** 主區是 `t218`，`t1` 底下的展開，`t218` 是選取的列；`t30` 底下的仍是收起來的

#### Scenario: 從搜尋打開收起來的

- **WHEN** `t1` 開了 `t218`，`t218` 開了 agent `t219`，兩層都收起來，使用者在搜尋選 `t219`
- **THEN** 兩層都展開，`t219` 是選取的列

#### Scenario: 從設定回到收起來的終端機

- **WHEN** 主區是 `t1` 開的 `t218`，`t1` 底下的收起來，使用者打開設定再按返回
- **THEN** 主區仍是 `t218`，`t1` 底下的仍是收起來的，左欄沒有選取的列

#### Scenario: 專案設定有沒儲存的修改

- **WHEN** 專案設定有沒儲存的修改，使用者按 ⌘J 要到收起來的 `t218`，被問到要不要捨棄時選擇不捨棄
- **THEN** 主區仍是專案設定，`t1` 底下的仍是收起來的
