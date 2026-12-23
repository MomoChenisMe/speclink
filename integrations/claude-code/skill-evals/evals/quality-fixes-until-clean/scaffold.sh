#!/usr/bin/env bash
# add-greeting 的程式任務已勾，但規格的 farewell 沒有任務也沒有實作（見 fixtures.sh）。
source "$(dirname "$0")/../fixtures.sh"
eval_greeting_repo
eval_untasked_farewell_committed
