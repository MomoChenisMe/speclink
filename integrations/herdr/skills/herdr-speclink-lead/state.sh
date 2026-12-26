#!/bin/sh
# What the lead reads each time it wakes up. Run it in the main folder. It changes nothing.

echo "== plan"
speclink plan --json | jq -r '.changes as $c
  | def held($n): [$c[] | select(.dependsOn | index($n)) | .name] | map(., held(.)[]) | unique;
  ($c[] | "\(.name)\t\(.stage)\tblockedBy=\(.blockedBy | join(","))\tholdsUp=\(held(.name) | length)"),
  (.unpromotedCuts[] | "cut left: \(.discussion)\t\(.cut)\t\(.unpromoted | join(","))"),
  (.skipped[] | "skipped: \(tostring)")'

# mine: the lead started it. orphan: the terminal that started it is gone. other: everything else.
# Of the terminals of others, only those that work on a change or write proposals.
echo "== agents"
for t in $(hc ls --all --json | jq -r '.terminals[].address'); do hc get "$t" --json; done |
  jq -rs --arg me "$HC_TERMINAL_ID" '[.[] | select(.state == "live") | .address] as $live | .[]
    | select(.parent == $me or (.state == "live" and (.labels["speclink.change"]
        or (.labels["speclink.discussion"] and .labels["speclink.skill"] == "speclink-propose"))))
    | [(if .parent == $me then "mine" elif .parent and (.parent | IN($live[]) | not) then "orphan" else "other" end),
       .address, .labels["speclink.change"] // .labels["speclink.discussion"], .labels["speclink.skill"],
       .state, .status.state, "turn=\(.turn)", .foreground.cwd // .cwd] | @tsv'

echo "== git"
git status --porcelain
git log --oneline -5
git worktree list
