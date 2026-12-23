## MODIFIED Requirements

### Requirement: 白話時介面深度檢查只回報結論
<!-- BEFORE: 觸發條件寫死 Rust、Tauri 與 Svelte -->

渲染產出的 speclink-discuss 技能檔 SHALL 在介面深度檢查的步驟規定：

- 觸發條件與四個檢查問題 SHALL NOT 因對話用語而改變；對話用語是哪一個都照樣檢查。
- 觸發條件 SHALL 以專案裡的角色描述，SHALL NOT 指名程式語言、框架或資料夾路徑。四個條件是：新的模組、前後端之間新的指令或訊息格式、跨層的新流程、新的儲存抽象。
- 四個問題的答案 SHALL 寫進討論記錄（該輪的內容或結論），含精確的名稱。
- 對話用語為 plain 時，對話裡 SHALL 只講結論：會不會多出一個新的部分、它負責什麼、不做會怎樣；SHALL NOT 在對話裡逐題念出四個問題與模組名稱。
- 對話用語為 technical 時，照既有做法把四個答案放進假設清單或結論的對話。

#### Scenario: 技能檔寫明白話時只回報結論

- **WHEN** 檢視渲染產出的 speclink-discuss 技能檔的介面深度檢查步驟
- **THEN** 步驟照舊列出觸發條件與四個問題，並寫明四個答案寫進討論記錄、plain 時對話裡只講結論、technical 時照舊在對話裡列出

#### Scenario: 不觸發時照舊略過

- **WHEN** 檢視同一步驟對「只改文案、樣式或文件用字」這類主題的規定
- **THEN** 步驟照舊規定略過整個檢查，與對話用語無關

#### Scenario: 觸發條件適用任何技術的專案

- **WHEN** 檢視同一步驟列出的四個觸發條件
- **THEN** 條件不含 Rust、Tauri、Svelte 與 `src-tauri/`；用 Python 與 Vue 的專案新增一條從畫面到資料庫的流程時，符合「跨層的新流程」

