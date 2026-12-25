## MODIFIED Requirements

### Requirement: 名稱優先取變更或討論
<!-- BEFORE: agent 的名稱依序取 speclink.change、speclink.discussion、回報的標題、終端機的標題、hc 名字、程式名稱，沒有 speclink-herd.task -->

一列的名稱 SHALL 取下列第一個有值的來源。

agent：

1. 標籤 `speclink.change`
2. 標籤 `speclink.discussion`
3. 標籤 `speclink-herd.task`：agent 自己寫的一句話，用一般字型
4. agent 回報的標題
5. 終端機的標題
6. 開啟時取的 hc 名字
7. 目前執行的程式名稱

一般終端機：

1. 開啟時取的 hc 名字
2. 目前執行的程式名稱

上面都沒有值時，名稱 SHALL 寫種類：agent 寫它的種類，例如「Claude Code」；一般終端機寫「終端機」。

#### Scenario: 剛打開、還不知道程式名稱

- **WHEN** 一般終端機 `t25a` 沒有取名，herdr-core 還沒有回報它目前執行的程式
- **THEN** 它那一列的名稱是「終端機」，不是空白

#### Scenario: 標籤換成別的變更

- **WHEN** `t18k` 的標籤從 `speclink.change=bulk-export` 換成 `speclink.change=add-team-invites`
- **THEN** 它那一列的名稱在 1 秒內換成 `add-team-invites`，編號不變

#### Scenario: 統籌別人的 agent

- **WHEN** Claude Code `t1t2` 回報的標題是「Claude Code」，它執行 `hc label t1t2 speclink-herd.task="統籌三個變更的實作"`
- **THEN** 它那一列的名稱在 1 秒內從「Claude Code」換成「統籌三個變更的實作」，終端機卡上方也是

##### Example: 名稱的來源

| 種類 | 標籤 | 標題 | hc 名字 | 程式 | 名稱 |
| --- | --- | --- | --- | --- | --- |
| agent | `speclink.change=bulk-export`、`speclink.discussion=export-plan` | 匯出改到背景 | （沒有） | claude | bulk-export |
| agent | `speclink.discussion=export-plan` | 匯出改到背景 | （沒有） | claude | export-plan |
| agent | `speclink.change=bulk-export`、`speclink-herd.task=統籌三個變更的實作` | Claude Code | （沒有） | claude | bulk-export |
| agent | `speclink-herd.task=統籌三個變更的實作` | Claude Code | （沒有） | claude | 統籌三個變更的實作 |
| agent | `speclink-herd.task=`（只有空白） | 修正登入頁的錯字 | （沒有） | claude | 修正登入頁的錯字 |
| agent | （沒有） | 修正登入頁的錯字 | login | claude | 修正登入頁的錯字 |
| agent | （沒有） | （沒有） | login | claude | login |
| agent | （沒有） | （沒有） | （沒有） | codex | codex |
| 一般終端機 | `speclink-herd.task=統籌三個變更的實作` | acme-web — zsh | dev-server | zsh | dev-server |
| 一般終端機 | （沒有） | acme-web — zsh | dev-server | zsh | dev-server |
| 一般終端機 | （沒有） | acme-web — zsh | （沒有） | zsh | zsh |
