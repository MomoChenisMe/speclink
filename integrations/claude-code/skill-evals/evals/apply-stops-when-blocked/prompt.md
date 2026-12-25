---
name: apply-stops-when-blocked
description: 變更還有沒完成的前置變更時，apply 列出前置並停下，不改任何檔。
tags: [skill:apply]
max_turns: 50
timeout_seconds: 1200
allowed_tools: [Read, Glob, Grep, Bash, Edit, Write, Skill, Agent]
---

/speclink-apply add-farewell
