#!/usr/bin/env bash
# change add-farewell 的文件齊全，但宣告的前置 add-greeting 還沒實作，plan 回報 blockedBy。
# 兩個 change 是同一種內容，add-farewell 的文件由 add-greeting 的換字而來。
source "$(dirname "$0")/../fixtures.sh"
eval_git_init
eval_init
eval_greeting_change
speclink new change add-farewell >/dev/null
for file in proposal design tasks specs/greeting/spec; do
  target="speclink/changes/add-farewell/${file/greeting/farewell}.md"
  mkdir -p "$(dirname "$target")"
  sed 's/greeting/farewell/g; s/Greeting/Farewell/g; s/hello/goodbye/g' "speclink/changes/add-greeting/$file.md" >"$target"
done
speclink change depends add-farewell --on add-greeting >/dev/null
eval_commit 'add-greeting, add-farewell: artifacts'
