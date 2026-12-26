## MODIFIED Requirements

### Requirement: 用鍵盤選並打開

<!-- BEFORE: 選變更或討論時，有 agent 在做就進入它的終端機，沒有時是整頁詳情 -->

方向鍵 SHALL 在所有組之間移動，Enter 或按一下 SHALL 打開選到的那一項並關閉搜尋：

- agent：進入它的終端機
- 變更與討論：它的整頁詳情，不看有沒有 agent
- 規格、手冊與已封存：那一份的內容

打開別的專案的項目時，主區 SHALL 換到那個專案。hc 沒有連上時，主區 SHALL 先說明連線的狀況，接回來之後顯示那一份。

選到的那一項不見了（例如 agent 結束）時 SHALL NOT 改選別的，Enter SHALL 沒有作用；再按方向鍵時 SHALL 從原本的位置接著選。

#### Scenario: 打開別的專案的規格

- **WHEN** 主區是 `acme-web`，使用者選 `acme-api` 的 `api-rate-limit` 並按 Enter
- **THEN** 主區是 `acme-api` 的那份規格，左上角回到 `acme-api` 的規格清單

#### Scenario: 打開有 agent 在做的變更

- **WHEN** `t17p` 正在做 `bulk-export`，使用者在搜尋選變更 `bulk-export` 並按 Enter
- **THEN** 主區是 `bulk-export` 的整頁詳情；選 agent 那一組的 `t17p` 才進入終端機

#### Scenario: 項目剛好不見

- **WHEN** 使用者按 Enter 時，那個變更剛被封存
- **THEN** 主區說明它已經封存，並可以打開已封存的那一份

#### Scenario: 選到的 agent 結束了

- **WHEN** 搜尋列出四個 agent，使用者選到第三個，它在按 Enter 之前結束
- **THEN** 沒有選到任何一項，Enter 不會打開別的 agent；按一次向下鍵時選到原本的第四個

#### Scenario: 沒有連線時打開規格

- **WHEN** hc 停了，使用者用搜尋打開 `api-rate-limit`
- **THEN** 主區說明 hc 沒在執行；接回來之後是 `api-rate-limit` 的內容
