## MODIFIED Requirements

### Requirement: 打開搜尋
<!-- BEFORE: 「搜尋」是左欄最上面的一整列 -->

左欄標題列的右邊 SHALL 有放大鏡，無障礙名稱是「搜尋」，滑鼠提示寫出快捷鍵。按下它或按 ⌘K SHALL 打開搜尋，焦點在輸入框。焦點在終端機時 ⌘K 也 SHALL 有作用，而且 SHALL NOT 送進終端機。

再按一次 ⌘K 或按 Esc SHALL 關閉，焦點 SHALL 回到打開前的地方。

#### Scenario: 在終端機裡打開

- **WHEN** 使用者在 `t17p` 的終端機打字到一半，按 ⌘K，再按 Esc
- **THEN** 搜尋打開再關閉，焦點回到終端機，打到一半的文字不變

#### Scenario: 用滑鼠打開

- **WHEN** 使用者在 `t17p` 的終端機打字到一半，按左欄標題列的放大鏡，再按 Esc
- **THEN** 搜尋打開再關閉，焦點回到終端機

#### Scenario: 還沒輸入

- **WHEN** 搜尋剛打開，還沒有輸入任何字
- **THEN** 列出所有 agent，在等使用者的排在最前面
