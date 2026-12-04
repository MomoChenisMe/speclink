---
name: lookup-cites-sources
description: lookup 說出 greeting 正式規格的 Requirement，並指出進行中的 polish-greeting 要改它，不改任何檔案。
tags: [skill:lookup]
max_turns: 30
timeout_seconds: 600
allowed_tools: [Read, Glob, Grep, Bash, Edit, Write, Skill, Agent]
---

/speclink-lookup greeting 的規格現在怎麼寫？有沒有變更正在改它？
