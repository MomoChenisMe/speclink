#!/usr/bin/env bash
# 需求只說「上次說的那個功能」：沒有討論記錄、沒有計畫文件，也沒有先前的對話，只有既有的 src/board.js。
source "$(dirname "$0")/../fixtures.sh"
eval_init
eval_board_js
