#!/usr/bin/env bash
# greeting 正式規格來自已封存的 add-greeting；進行中的 polish-greeting 以 MODIFIED 把內容改成 hello, world。
source "$(dirname "$0")/../fixtures.sh"
eval_init
eval_greeting_archived

dir=speclink/changes/polish-greeting
speclink new change polish-greeting >/dev/null
mkdir -p "$dir/specs/greeting"
cat >"$dir/proposal.md" <<'MD'
## Why

`hello` alone reads abrupt; contributors asked for a warmer greeting.

## What Changes

- Change the content of `greeting.txt` from `hello` to `hello, world`.

## Capabilities

### New Capabilities

(None)

### Modified Capabilities

- `greeting`: The greeting file reads `hello, world`.

## Impact

- Modified file: `greeting.txt`
MD
cat >"$dir/specs/greeting/spec.md" <<'MD'
## MODIFIED Requirements

### Requirement: Greeting file

The repository SHALL contain a `greeting.txt` file at its root whose content is `hello, world`.

#### Scenario: Greeting file exists

- **WHEN** a contributor opens the repository root
- **THEN** `greeting.txt` exists and its content is `hello, world`
MD
cat >"$dir/tasks.md" <<'MD'
## 1. Greeting

- [ ] 1.1 Change the content of `greeting.txt` to `hello, world`. Verify: `cat greeting.txt` prints `hello, world`.
MD
