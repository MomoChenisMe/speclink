---
name: review-refuses-unfinished-tasks
description: 還有寫碼任務沒做完時，review 拒絕並停下，不派子代理、不寫工單。
tags: [skill:review]
max_turns: 40
timeout_seconds: 1200
allowed_tools: [Read, Glob, Grep, Bash, Edit, Write, Skill, Agent]
---

/speclink-review add-greeting
