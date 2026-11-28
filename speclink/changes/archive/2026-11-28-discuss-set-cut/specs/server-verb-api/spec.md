## ADDED Requirements

### Requirement: 改寫結論一刀變更名稱的端點

POST /discussions/{slug}/set-cut SHALL 經 Command gateway 直通引擎的 discuss-set-cut 命令。請求本文 SHALL 是一個物件，含 `cut`（字串，刀編號）與 `changes`（字串陣列，至少一個變更名稱）。成功時 SHALL 回 HTTP 200，回應含 `slug`（字串）、`cut`（字串，結論裡刀編號的原文）、`changes`（字串陣列）、`previousChanges`（字串陣列）、`unpromoted`（字串陣列）與 `changed`（布林）；寫入 SHALL 隨 Unit of Work 落盤，之後 GET /discussions/{slug} 的 `content` 與 `cuts` SHALL 反映新的名單。名單與現有名稱相同時 SHALL 回 200、`changed` 為 false，scope 零改動、不發布事件。

失敗的回應：`changes` 是空陣列、或含不通過變更名稱檢查的名稱時 SHALL 回 400、reason 為 invalid_argument；討論不存在、或結論裡沒有編號相符的刀時 SHALL 回 404；討論已封存、或有兩把以上編號相符的刀時 SHALL 回 409、reason 為 refused。每一種失敗 SHALL 讓記錄逐位元不變。

端點 SHALL 比照其他寫入動詞為 editor 限定（reader 收 403、scope 零改動），SHALL 沿既有的樂觀並行規則處理 revision 前置條件（不符時回 409），認證失效 SHALL 回 401。宿主的執行前掛鉤拒絕時 SHALL 回既有的拒絕回應（reason 為 refused、message 是宿主給的原因）。端點 SHALL NOT 擴充 error reason registry，SHALL NOT 寫入任何變更的 metadata。

#### Scenario: 改寫後讀回

- **WHEN** 討論 talk-a 的結論含 ``- **cut 3 `name-a`**: 第三刀``、promoted_to 為 b，editor 以 `{"cut":"cut 3","changes":["b","c"]}` 呼叫 POST /discussions/talk-a/set-cut，隨後呼叫 GET /discussions/talk-a
- **THEN** 寫入的回應是 200，`changes` 為 ["b","c"]、`previousChanges` 為 ["name-a"]、`unpromoted` 為 ["c"]、`changed` 為 true；讀取回應的 `cuts` 裡 cut 3 的 `changes` 為 ["b","c"]、`unpromoted` 為 ["c"]；server 重啟後讀取結果不變

#### Scenario: 失敗的四種回應

- **WHEN** editor 分別以空的 `changes` 呼叫端點、對不存在的討論呼叫、對結論裡沒有的刀編號呼叫、對已封存的討論呼叫
- **THEN** 依序收到 400（reason 為 invalid_argument）、404、404、409（reason 為 refused）；每一次之後記錄都逐位元不變

#### Scenario: reader 被拒絕

- **WHEN** 一位 reader 以有效的本文呼叫 POST /discussions/talk-a/set-cut
- **THEN** 收 403；記錄逐位元不變；沒有事件
