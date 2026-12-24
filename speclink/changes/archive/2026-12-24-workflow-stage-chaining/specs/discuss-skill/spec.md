## MODIFIED Requirements

### Requirement: 結論後交棒單推 propose 入口
<!-- BEFORE: 結論值得開變更時只以文字建議 propose 的 --from-discussion 入口 -->

技能檔的下一步建議段 SHALL 規定：討論已寫入結論且結論值得自己開變更時，出口為 propose 技能的 --from-discussion 入口，SHALL NOT 於該邊並列 promote。討論全部定案時，技能 SHALL 以詢問工具提供「開提案」與「先停在這裡」兩個選項；使用者選了「開提案」，技能 SHALL 於同一個對話執行 propose 的 --from-discussion 入口。全部定案的條件為：結論已寫入，且最後一輪的 Open 沒有未決問題。問題已由結論決定，或列在結論的 Deferred，SHALL NOT 算未決；Open 寫明沒有問題（例如 none 或「無」）或沒有 Open 行，等同沒有未決問題。條件不成立時，技能 SHALL NOT 提供「開提案」，並列出還沒決定的問題。promote 的教學 SHALL 僅保留於中途轉出段（多需求討論中單項談定、討論未完時先立案）。其餘既有出邊（結論併入既有變更走 link 與 ingest、結論為不做仍照常結案後走 archive、無實質內容走 discard）SHALL 維持不變。

#### Scenario: 結論邊僅推 propose 入口

- **WHEN** 檢視 discuss 技能資產的下一步建議段
- **THEN** 「結論值得自己開變更」的邊僅含 propose 的 --from-discussion 入口；promote 僅出現於中途轉出教學段

#### Scenario: 全部定案後提供開提案

- **WHEN** 結論已寫入、規劃了三刀，最後一輪的 Open 為 none
- **THEN** 技能詢問「開提案」或「先停在這裡」，並寫明會一次寫完三個提案；使用者選「開提案」後在同一個對話開始建立

#### Scenario: 還有未決問題時不提供

- **WHEN** 使用者要求先寫結論，而最後一輪的 Open 還列著一個問題，結論沒有決定它，也沒有列入 Deferred
- **THEN** 技能不提供「開提案」，報告列出該問題

#### Scenario: 最後一輪的問題已由結論處理

- **WHEN** 最後一輪的 Open 列著兩個問題，結論決定了其中一個，另一個列在 Deferred
- **THEN** 技能視為全部定案，提供「開提案」與「先停在這裡」

#### Scenario: 結論是不做時不提供

- **WHEN** 結論為「不做」
- **THEN** 技能不提供「開提案」，照既有出邊建議封存這份討論
