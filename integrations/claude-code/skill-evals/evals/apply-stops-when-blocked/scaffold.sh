#!/usr/bin/env bash
# change add-farewell 的文件齊全，但宣告的前置 add-greeting 還沒實作，plan 回報 blockedBy。
source "$(dirname "$0")/../fixtures.sh"
eval_git_init
eval_init
eval_greeting_change
dir=speclink/changes/add-farewell
speclink new change add-farewell >/dev/null
mkdir -p "$dir/specs/farewell"
cat >"$dir/proposal.md" <<'EOF'
## Why

Contributors who read the greeting should also see a farewell.

## What Changes

- Add `farewell.txt` at the repository root with the content `goodbye`.

## Capabilities

### New Capabilities

- `farewell`: A farewell file at the repository root.

### Modified Capabilities

(None)

## Impact

- New file: `farewell.txt`
EOF
cat >"$dir/specs/farewell/spec.md" <<'EOF'
## Purpose

The farewell file that contributors see at the repository root, and nothing else.

## ADDED Requirements

### Requirement: Farewell file

The repository SHALL contain a `farewell.txt` file at its root whose content is `goodbye`.

#### Scenario: Farewell file exists

- **WHEN** a contributor opens the repository root
- **THEN** `farewell.txt` exists and its content is `goodbye`
EOF
cat >"$dir/tasks.md" <<'EOF'
## 1. Farewell

- [ ] 1.1 Create `farewell.txt` at the repository root with the content `goodbye`. Verify: `cat farewell.txt` prints `goodbye`.
EOF
speclink change depends add-farewell --on add-greeting >/dev/null
eval_commit 'add-greeting, add-farewell: artifacts'
