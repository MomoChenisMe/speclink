## ADDED Requirements

### Requirement: 提交主旨照專案寫明的規範

speclink-commit 技能 SHALL 先照專案寫明的提交規範產生提交訊息的主旨，專案沒有寫明時才用預設格式。

| 專案的指引檔（例如 CLAUDE.md、AGENTS.md） | 主旨 |
| --- | --- |
| 寫明提交規範 | 格式與語言照規範 |
| 沒有寫明，或看不出主旨的格式 | `speclink(<change-name>): <summary>` |

- 技能 SHALL NOT 從過去的提交推測規範。
- 規範也規定內文的寫法時，內文 SHALL 照規範寫。
- 確認畫面、先封存子流程的更新畫面與成功回報 SHALL 顯示實際採用的主旨。

#### Scenario: 專案寫明提交規範

- **WHEN** 專案的 AGENTS.md 寫明用 Conventional Commits、描述用繁體中文，使用者對變更 add-github-login 執行 commit 技能
- **THEN** 確認畫面的主旨是 Conventional Commits 格式的繁體中文，例如 `feat(auth): 新增 GitHub 登入`；不是 `speclink(add-github-login): …`

#### Scenario: 專案沒有寫明規範

- **WHEN** 專案沒有指引檔，或指引檔沒有提到提交訊息，使用者對變更 add-github-login 執行 commit 技能
- **THEN** 確認畫面的主旨是 `speclink(add-github-login): <summary>`

#### Scenario: 舊提交不算規範

- **WHEN** 專案的指引檔沒有提到提交訊息，過去的提交都是 `feat: …` 格式
- **THEN** 技能指示使用 `speclink(<change-name>): <summary>`，不從過去的提交推測

#### Scenario: 渲染產物的各處範本一致

- **WHEN** 檢視為 claude 與 codex 產生的 commit 技能檔
- **THEN** 預設格式 `speclink(<change-name>): <summary>` 只出現在產生訊息的步驟；確認畫面、更新畫面與成功回報的範本指向該步驟決定的主旨

### Requirement: 提交內文固定保留變更名與進度

speclink-commit 技能產生的提交訊息 SHALL 在內文固定保留變更名與任務進度，不論主旨採用哪一種格式。

- `Change: <change-name>`
- `Tasks: <completed>/<total> complete`
- `Archived: yes`，只在先封存子流程真的封存了變更時加上

專案規範另外要求內文時，這幾行 SHALL 接在該內文之後。使用者在確認畫面改寫訊息時，SHALL 以使用者改寫的內容提交。

#### Scenario: 主旨照專案規範時仍有固定行

- **WHEN** 主旨是 `feat(auth): 新增 GitHub 登入`，變更 add-github-login 的 8 個任務都完成，沒有走先封存子流程
- **THEN** 內文含 `Change: add-github-login` 與 `Tasks: 8/8 complete`，不含 `Archived: yes`

##### Example: 主旨與固定行的組合

| 專案規範 | 封存子流程 | 主旨 | 內文固定行 |
| --- | --- | --- | --- |
| Conventional Commits、繁體中文 | 沒有走 | `feat(auth): 新增 GitHub 登入` | `Change: add-github-login`、`Tasks: 8/8 complete` |
| Conventional Commits、繁體中文 | 真的封存 | `feat(auth): 新增 GitHub 登入` | `Change: add-github-login`、`Tasks: 8/8 complete`、`Archived: yes` |
| 沒有寫明 | 真的封存 | `speclink(add-github-login): <summary>` | `Change: add-github-login`、`Tasks: 8/8 complete`、`Archived: yes` |
| 沒有寫明 | 走了但略過封存 | `speclink(add-github-login): <summary>` | `Change: add-github-login`、`Tasks: 5/8 complete` |

#### Scenario: 使用者改寫訊息

- **WHEN** 使用者在確認畫面選擇自訂，改寫了訊息並再次確認
- **THEN** 技能指示以使用者改寫後的訊息提交
