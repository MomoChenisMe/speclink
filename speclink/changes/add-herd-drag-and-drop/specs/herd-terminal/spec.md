## Purpose

Speclink Herd 主區的終端機：使用者在這裡直接和 agent 或 shell 對話，包含輸入、顯示、貼上、連結、大小、斷線接回，以及終端機卡上方的動作。邊界在於此 capability 不含開啟與結束 agent，也不含左欄的內容。

## ADDED Requirements

### Requirement: 把圖片拖進終端機

使用者把圖片拖進終端機卡放開時，Speclink Herd SHALL 把圖片存到那個終端機旁邊，再把檔案路徑貼進去，和貼上圖片相同。支援 PNG、JPEG、GIF 與 WebP，每張上限是 8 MB。一次拖好幾張時 SHALL 依序貼進去。

拖著東西經過終端機卡時，卡片 SHALL 標示可以放開。貼進去後 SHALL NOT 代替使用者送出。

#### Scenario: 拖截圖後的縮圖

- **WHEN** 使用者截圖後，把螢幕角落的縮圖拖進 `t17p` 的 Claude Code
- **THEN** 輸入框出現那張圖片的檔案路徑，agent 讀得到，還沒有送出；原本的檔案之後被移走也不影響

#### Scenario: 不是支援的圖片

- **WHEN** 使用者把一個 PDF 拖進終端機
- **THEN** 終端機沒有收到任何內容，畫面說明只能拖這四種圖片

#### Scenario: 圖片太大

- **WHEN** 使用者拖進兩張圖片，其中一張是 9 MB
- **THEN** 另一張的路徑照常貼進去，畫面說明有一張超過 8 MB

#### Scenario: 正在重新連線

- **WHEN** 終端機正在重新連線，使用者把圖片拖進去
- **THEN** 終端機沒有收到任何內容，畫面說明要等連線恢復
