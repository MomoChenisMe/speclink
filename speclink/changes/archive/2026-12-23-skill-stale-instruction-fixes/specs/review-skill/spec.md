## MODIFIED Requirements

### Requirement: 審查子代理簡報的查找紀律
<!-- BEFORE: 首輪簡報把回報限制在 400 字以內 -->

技能派出的 Standards 與 Correctness 子代理簡報 SHALL 遵守下列查找紀律：

- 鎖定 patch 在 25 KB 以內時 SHALL 直接貼入簡報；超過時 SHALL 只給檔案路徑與 hunk 的行號範圍。
- 自動產生的檔案（golden snapshot、assets.lock、由 `speclink update` 再生的技能檔）SHALL 只給路徑，並指示子代理對它們最多搜尋一次。
- SHALL 指示子代理不得整份讀取大檔（以行號範圍讀取），不得做沒有指定目標的遞迴搜尋（只搜尋簡報列出的函式名、型別名與檔案）。
- discovery SHALL NOT 設工具呼叫次數上限；validation SHALL 指示工具呼叫上限 5 次。
- 簡報 SHALL NOT 對回報設字數上限；SHALL 指示子代理列出全部發現與沒查完的部分，不重述差異的內容。
- 簡報結尾 SHALL 指示「沒查完就直說，不要猜」；子代理回報未查完的部分 SHALL 原樣列入結果呈現，由使用者決定是否補查。
- finding 指向鎖定 patch 以外的呼叫端時，SHALL 錨定在 patch 內被呼叫的檔案，路徑 SHALL NOT 帶行號（配合 review-station「finding 路徑落在工單範圍內」）。
- 於 quality 時序中，簡報照本條組成，由編排方與驗證站的簡報於同一則訊息派出。

#### Scenario: 小差異直接貼入簡報

- **WHEN** discovery 的鎖定 patch 為 18 KB
- **THEN** 兩軸簡報都直接含該 patch 全文，並列出要查的函式名，不要求子代理自行讀取 patch 檔

#### Scenario: 大差異只給範圍

- **WHEN** discovery 的鎖定 patch 為 60 KB，其中 40 KB 是 golden snapshot
- **THEN** 簡報只給各檔路徑與 hunk 行號範圍，golden snapshot 只給路徑並註明最多搜尋一次

#### Scenario: 複驗輪限五次工具呼叫

- **WHEN** validation 輪派出子代理
- **THEN** 簡報載明工具呼叫上限 5 次與「沒查完就直說，不要猜」

#### Scenario: 未查完的部分照實呈現

- **WHEN** Correctness 子代理回報有兩個呼叫端未查完
- **THEN** 結果呈現原樣列出未查完的兩個呼叫端，不把它們當成已確認無問題

#### Scenario: 回報不設字數上限

- **WHEN** 檢視產生的 speclink-review 技能中，首輪與複驗輪交給子代理的回報規定
- **THEN** 規定不含字數上限，並寫明列出發現與沒查完的部分、不重述差異的內容

### Requirement: 審查流程的技能行為
<!-- BEFORE: 兩個子代理各以 400 字內回報 -->

技能文件 SHALL 指示主線 orchestrator 依序執行:(1) 選定 change;(2) 守門自檢改判寫碼任務——自 instructions apply payload 讀寫碼進度,codeRemaining 大於零即停止;寫碼任務全完成而僅餘 `[M]` 手動測試任務未勾時 SHALL 繼續,並於結果呈現向使用者點名尚餘的手動測試任務與「蓋章可先落、手動測試完成後封存」的時序;(3) 呼叫 review scope 取得 frozen patch——無工單時 phase=discovery,有工單時 phase=validation;needsInput(僅發生於 discovery)時 SHALL 等待使用者提供可信 base、hash-pinned hunk selection 或隔離 worktree,不得以 touched 整檔替代;(4) 讀取 change artifacts 作判準脈絡;(5) 依 phase 執行以下分流;(6) 並列呈現結果與 remediation triage;(7) 以 review add-round 寫入相同 phase、patchHash、Scope 與 findings。

Discovery SHALL 將同一 frozen patch 平行交給 Standards(repo 慣例文件＋smell baseline,repo 文件優先)與 Correctness(bug hunting)兩個 read-only sub-agent,各列出全部發現與沒查完的部分,並以 CRITICAL/WARNING/SUGGESTION 分級。兩軸 SHALL 只以 change hunks 與判斷直接影響所需的呼叫端、測試為審查面;兩份報告 SHALL 原樣並列,不合併、不跨軸重排。Spec compliance SHALL NOT 在審查站裁決。

Validation SHALL 只把上輪未解 findings、accepted 清單、remediation patch 與必要脈絡交給對應 axes;sub-agent SHALL 逐筆判定原 finding 已解/未解,並只回報 remediation patch 直接引入的 regression。remediation patch 內 attribution 為 "adjacent" 的段落 SHALL 由 sub-agent 逐段確認確屬本次修復——不屬於本次修復的 adjacent 段 SHALL 以 regression 回報,SHALL NOT 靜默採認。未解 finding SHALL 由主線以原文寫入新輪;已解 finding SHALL 從新輪 findings 移除;未修改區域的新 smell、SUGGESTION 或既存問題 SHALL NOT 加入。scope 回報的 outOfScopeChanged 非空時,主線 SHALL 於呈現結果時原樣轉知使用者,SHALL NOT 將其列入審查面或工單 findings。

artifacts 稀薄時 sub-agent SHALL 僅憑 code 與測試判斷,不臆造需求。locale SHALL 沿用既有「審查產出的語言綁定」契約;phase、patchHash、severity、axis prefix 與 path 保持英文 token。

#### Scenario: 寫碼任務未完成即停

- **WHEN** 對寫碼任務 3/5 的 change 執行 speclink-review
- **THEN** 技能停止並說明審查站要求寫碼任務全數完成,不呼叫 review scope、不派出 sub-agent、不寫工單

#### Scenario: 僅餘手動任務時照常開審

- **WHEN** 對寫碼任務全勾、僅一個 `[M]` 任務未勾的 change 執行 speclink-review
- **THEN** 技能照常進入 review scope 與 discovery 流程,並於結果呈現點名尚餘的手動測試任務與後續時序

#### Scenario: 首輪只審 frozen change hunks

- **WHEN** touchedFiles 含一份 300 行檔案,而 resolved discovery patch 只含其中兩個 hunks
- **THEN** Standards 與 Correctness 都收到相同兩個 hunks及必要上下文,不把其餘未修改內容當 discovery 面

#### Scenario: 續輪只驗收上輪 findings 與 remediation patch

- **WHEN** Round 1 有兩筆未解 findings,修正 patch 只改其中一檔並新增一個呼叫端
- **THEN** validation 只判定兩筆原 finding 與該 patch 的直接 regression,不重新掃描整個 finding 檔案或 change

#### Scenario: adjacent 段須確認歸屬

- **WHEN** 驗證輪的 remediation patch 含一個 attribution "adjacent" 的段落
- **THEN** sub-agent 簡報載明須逐段確認該段確屬本次修復,不屬於者以 regression 回報

#### Scenario: 末輪零 findings 時重試蓋章而非重審

- **WHEN** 工單末輪 findings 為空但先前 stamp 因外部守門失敗而留下工單
- **THEN** 技能在守門恢復後直接重試 review stamp,不派出新的 discovery 或 validation

#### Scenario: legacy 工單缺 snapshot 時 fail closed

- **WHEN** 工單有 findings但 lastRound.patchHash 為 null,且 host 沒有可對應 snapshot
- **THEN** 技能說明無法精確重建 remediation delta,保留工單並等待使用者明示 discard 後重新 discovery,不得重審整檔
