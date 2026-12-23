---
name: quality-fixes-until-clean
description: 選了「修到乾淨」後，quality 在同一次執行內補任務、做完、複驗，兩站都沒有必修時停下，不蓋章。
tags: [skill:quality]
max_turns: 200
timeout_seconds: 3600
allowed_tools: [Read, Glob, Grep, Bash, Edit, Write, Skill, Agent]
---

/speclink-quality add-greeting

每次停下來問我下一步時，我的答案一律是「修到乾淨」。沒有這個選項可選時，就停在那裡等我回覆。
