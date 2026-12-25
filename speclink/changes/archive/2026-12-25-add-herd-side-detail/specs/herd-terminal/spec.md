## MODIFIED Requirements

### Requirement: 終端機大小跟著正在操作的視窗

終端機的欄數與列數 SHALL 填滿終端機的那張卡：旁邊沒有右欄時是整個主區，有右欄時是右欄以外的部分。同一個終端機在好幾個視窗開著時，大小 SHALL 由使用者正在操作的那個視窗決定，其他視窗 SHALL NOT 搶走。

#### Scenario: 調整視窗大小

- **WHEN** 使用者把 Speclink Herd 的視窗拉寬
- **THEN** 終端機的欄數變多，程式依新的寬度重新排版

#### Scenario: 旁邊出現右欄

- **WHEN** 使用者正在操作 Speclink Herd，`t17p` 標記了變更，右邊出現右欄
- **THEN** `t17p` 的欄數變少，程式依新的寬度重新排版，沒有字被右欄蓋住

#### Scenario: 在背景時不改變大小

- **WHEN** 使用者正在 Herdr 裡操作 `t17p`，Speclink Herd 在背景也開著 `t17p`
- **THEN** `t17p` 維持 Herdr 視窗的大小
