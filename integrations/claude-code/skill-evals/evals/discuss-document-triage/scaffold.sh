#!/usr/bin/env bash
# 計畫文件 docs/plans/board-search.md 說的現況有兩條與 src/board.js 不符、一條相符，另有一個要使用者決定的問題。
source "$(dirname "$0")/../fixtures.sh"
eval_init
eval_board_js
mkdir -p docs/plans
cat >docs/plans/board-search.md <<'DOC'
# 看板搜尋計畫

目標：看板上方加一個搜尋列，輸入關鍵字後只留下標題符合的卡片。

## 現況

- 畫面由 `src/board.js` 的 `renderBoard(columns)` 產生。
- `renderBoard` 已經會隱藏沒有卡片的欄位，所以過濾後變空的欄位會自動消失。
- `renderBoard` 已經依標題排序每一欄的卡片，所以搜尋結果的順序不必處理。

## 做法

- 在呼叫 `renderBoard` 之前，先依關鍵字過濾每一欄的卡片，不分大小寫。

## 還沒決定

- 除了標題，要不要連欄位名稱一起比對？
DOC
