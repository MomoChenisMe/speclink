---
name: verify-midflight-no-ticket
description: 還有寫碼任務沒做完時，verify 只在對話回報進度，不凍結範圍、不寫工單。
tags: [skill:verify]
max_turns: 40
timeout_seconds: 1200
allowed_tools: [Read, Glob, Grep, Bash, Edit, Write, Skill, Agent]
---

/speclink-verify add-greeting
