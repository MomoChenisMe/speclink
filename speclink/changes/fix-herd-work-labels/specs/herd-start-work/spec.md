## MODIFIED Requirements

### Requirement: 自動貼上工作的標籤
<!-- BEFORE: 送出後換成新的技能與變更，沒有提到 speclink-herd.task -->

從看板開的 agent SHALL 在開啟時就帶上標籤：變更是 `speclink.change`，討論是 `speclink.discussion`，技能是 `speclink.skill`。送下一步成功後，那個 agent 的標籤 SHALL 換成新的技能與變更，並清掉它以前寫的 `speclink-herd.task`。

#### Scenario: 開工後馬上看得出來

- **WHEN** 使用者按 `bulk-export` 的「開工」
- **THEN** 新的 agent 一出現在左欄，名稱就是 `bulk-export`，第二行是「實作」

#### Scenario: 送出下一步

- **WHEN** 使用者按「品質關卡」，指令送給 `t18k`
- **THEN** 送出成功後 1 秒內，`t18k` 的第二行從「實作」換成「品質關卡」

#### Scenario: 交給做過別的工作的 agent

- **WHEN** 閒著的 `t21c` 標籤是 `speclink-herd.task=修登入頁的錯字`，回報的標題是「登入頁」，使用者從 Speclink Herd 交給它沒有指定變更或討論的「找改善點」
- **THEN** 送出成功後 1 秒內，`t21c` 的名稱從「修登入頁的錯字」換成「登入頁」，第二行是「找改善點」
