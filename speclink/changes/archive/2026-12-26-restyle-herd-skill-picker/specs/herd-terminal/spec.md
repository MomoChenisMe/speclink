## MODIFIED Requirements

### Requirement: 按鍵和在 Herdr 裡一致
<!-- BEFORE: 沒有寫在別的地方按著的鍵移過來時怎麼辦；重複的按鍵會送給程式 -->

程式要求延伸的鍵盤模式時，按鍵 SHALL 依該模式編碼送出；沒有要求時，SHALL 依傳統編碼送出。

在終端機以外的地方按下、焦點移到終端機時還沒放開的鍵，它重複的那幾下 SHALL NOT 送給程式。在終端機裡按住的鍵 SHALL 照常重複。

#### Scenario: 在 agent 裡用組合鍵

- **WHEN** Claude Code 正在執行，使用者按下組合鍵
- **THEN** 結果和在 Herdr 裡按相同的鍵一樣

##### Example: 組合鍵

| 按鍵 | 結果 |
| --- | --- |
| Shift+Enter | 換行，不送出 |
| Ctrl+Enter | 程式收到 Ctrl+Enter，不跳出系統選單 |
| Option+P | 程式收到 Alt+P，不輸入「π」 |
| Esc | 程式收到 Esc |
| ⌘C（有選取文字） | 複製選取的文字，程式收不到按鍵 |
| ⌘V | 貼上剪貼簿 |

#### Scenario: 按著的鍵移到終端機

- **WHEN** 使用者在按鈕上按住 Enter，那個動作把一段文字放進 `t17p` 的輸入區並把焦點移過去，兩秒後才放開
- **THEN** 那段文字留在輸入區，沒有送出；放開後再按 Enter 才送出

#### Scenario: 在終端機裡按住

- **WHEN** 焦點在終端機，使用者按住方向鍵
- **THEN** 程式一直收到方向鍵，直到放開
