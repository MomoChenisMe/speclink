# Verb and Flag Contract

[繁體中文](verb-contract.zh-TW.md) · **English**

## <a id="audience"></a>Who this document is for

Read this document if you write your own client, embed Speclink in your own system, or call Speclink over HTTP. If you only use the desktop app or the CLI, skip it. The [Complete SDD Workflow](workflow.md) covers daily use.

This document answers four questions:

- Which CLI verbs work in a local project and in a remote project, and how their output differs. A local project keeps the documents in the repo's `speclink/` (or `openspec/`, for a project that an older version created). In a remote project, one Server holds the documents, and `.speclink.yaml` has a `remote:` section. Below, "local mode" and "remote mode" mean how the CLI works in these two kinds of project.
- How to use the verbs for landing reports, free fields, and evidence, and which fields `--json` has now.
- What the shared rules, error codes, and endpoints of the remote HTTP API are.
- What the request and response bodies look like.

The HTTP entry point of the host kit serves these endpoints. A host that embeds the engine gives its requests to the entry point and gets the same set of endpoints. The official demonstration server (`speclink-server`) uses the same host kit, so the CLI and Speclink Desktop work the same way with both. To connect the entry point to your own backend, see ["Serve the CLI and Speclink Desktop" in the Node SDK document](sdk-node.md#http-entry) and [Embed Speclink in your system](../README.md#embedding) in the README.

If this document and the canonical specs disagree, the canonical specs win:

- [Canonical verb-contract spec](../speclink/specs/verb-contract/spec.md)
- [Canonical client-protocol spec](../speclink/specs/client-protocol/spec.md)

To start the demonstration server and make an access key (PAT), see [Remote Getting Started](remote-getting-started.md).

## <a id="mode-assignment"></a>Mode assignment of verbs

All verbs work in local projects and in remote projects, except the "Local only" and "Remote only" rows below.

| Assignment | Verbs | In the unsupported mode |
| --- | --- | --- |
| Local only | `demo` | Remote mode refuses with a non-zero exit code. The CLI sends no request, and it refuses offline too. |
| Remote only | `claim` (also with `--release`) | Local mode refuses with a non-zero exit code. stderr says that the verb needs a remote project. |
| Both modes | `list`, `show`, `validate`, `analyze`, `drift`, `trace`, `plan` (also with `--strict-overlap`), `change` (`depends`, `schema`, `rank`, `landed`, `field`), `archive`, `discard`, `artifact`, `evidence`, `language`, `status`, `instructions`, `new`, `workflow-config`, `task`, `in-progress`, `discuss`, `review`, `verify` | Not applicable. Remote mode reads and writes only the Server. It never falls back to local files. |
| Mode-free | `init`, `update`, `link`, `unlink`, `auth`, `schemas`, `templates`, `feedback`, `schema`, `config`, `completion` | Not applicable. These verbs do not read or write spec documents. |

`demo` is local only, because it writes a demo change into the local spec folder. `claim` is remote only: a claim records who on the team works on a change, and a local project has no such state.

In a remote project, the Server runs `trace`, `change rank`, and `plan --strict-overlap`. The output is the same as in a local project:

- `trace`: the Server builds the provenance chain with the same engine (`GET /trace/{capability}`).
- `change rank`: the order goes into the board order on the Server (`POST /changes/{name}/rank`).
- `plan --strict-overlap`: the Server computes the strict-overlap plan (`GET /plan?strictOverlap=true`).

With an older Server that does not have these routes, all three stop with a non-zero exit code. `trace` and `change rank` get 404. The response to `plan --strict-overlap` has no `strictOverlap` mark, so the CLI says that this Server does not support it. It does not print the plain plan as the strict-overlap plan.

Five subcommands read git and the working tree on your machine: `drift`, `review prepare`, `review scope`, `verify scope`, and `review carry`. In the checkout of a remote project, the CLI runs all five. `review carry` needs a Server that supports it: see [in a remote project](#review-carry-remote). A host without a checkout refuses them when a call comes through the call entry point (`host.dispatch`). `instructions` with `--skill` prints skill text that is built into the engine, and the call entry point refuses it too. Thus the entry point refuses six in total. `createEngine` of the Node SDK works in a folder that has code. It runs all six as the CLI does, with the specs in that folder or on a Server. Thus a host whose specs are on a Server can use `createEngine` on the machine that has the code: see [Specs on a Server, code on this machine](sdk-node.md#remote-specs). For its results, see [What `createEngine` does in the project folder](sdk-node.md#checkout-verbs). See [Known gaps](product-status.md#known-gaps) in Product status.

**Behavior change in the CLI and in `createEngine`:** these verbs refuse a name that is not the name of a change. The exit code is 1, and nothing is written.

- `review prepare`, `review scope`, `verify scope`, `task done`, `task undone`, `discuss link`, and `discuss seal` refuse a path, that is, a name with `/`, `\`, `:`, or `..`. The message is `invalid change name: <name>`. `review add-round`, `review stamp`, and the other ticket verbs already did this. Before, the CLI ran them when the path pointed to an existing folder: `review prepare` could write its snapshot outside the project, and `task done` could change an archived change. When the path points to nothing, the message is the same as before, for example `change not found: <name>`.
- All `review` and `verify` verbs refuse an empty name, `.`, and `archive`. The message is `change not found: <name>`. Before, these names pointed to the folder of all changes or to the archive.

In a remote project these rules change nothing: the Server has no folders. For names with special characters there, see below.

**Behavior change in a remote project (breaking):** when no change is active, `artifact cat`, `new artifact`, `task done`, and `task undone` without a change name now do the same as in a local project: they print `Error: No active changes. …` to stderr and exit with 1. Before, they printed that line to stdout and exited with 0, so a script took it for the content of the document, or for a checked task. The verbs that only look, for example `status`, do not change: they print the line and exit with 0.

When no change is active and the kind of document is wrong too, for example `artifact cat notes`, the message is now the one above, as in a local project. `new artifact spec` without the name of a capability now prints the same message as in a local project.

**Behavior change in a remote project (breaking):** a name with `/`, `?`, `#`, or `%` now stands only for itself. The Server gets the name as you wrote it, finds nothing, and the CLI exits with 1, as in a local project. Before, such a name became a part of the URL and could point to something else: `speclink discard "demo#x"` discarded the change `demo` and reported success. The usual names of changes, discussions, and capabilities have none of these characters.

## <a id="output-differences"></a>Output differences between modes

For verbs that work in both modes, the human-readable output (also with `--no-color`) must be identical. The table below shows all known differences.

| # | Verb | What remote mode does differently |
| --- | --- | --- |
| 1 | `new change` | It does not print the `Path:` line. A path on the Server means nothing to you. |
| 2 | `list` | It shows no worktree marker. A worktree belongs to the local checkout. |
| 3 | `status --schema` | It refuses. The Server's workflow config decides the schema. |
| 4 | `workflow-config` | The document label is always `config.yaml`. |
| 5 | `discuss promote` | It does not print the `Path:` line or the hint line after it. |
| 6 | `instructions --schema` | It refuses, for the same reason as item 3. |
| 7 | `archive` | It archives one change at a time. It refuses `--all` and several names. In a worktree on a `speclink/<change>` branch, both modes refuse to archive, but the messages give different reasons. In local mode, the unarchive backup would go away with the worktree. In remote mode, the change would be finished on the Server before its code is on the main branch. An archive on the Server keeps no local backup, so it does not print `Snapshot created for unarchive support.`. `--skip-specs`, `--no-validate`, and `--mark-tasks-complete` do the same as in a local project, except with an older Server: see [the note below](#remote-archive-flags). Before it archives, the CLI compares the stamped files with your checkout: see [stamps in a remote archive](#remote-archive-stamps). |
| 8 | `new artifact` without `--force` when the document exists | It says that the content changed since you read it, and asks you to read it again. Local mode says that the file exists, and tells you to add `--force`. Both modes exit with 1 and write nothing. |
| 9 | `new artifact` and `discuss new`, when they succeed | They print the name of the document on the Server, for example `specs/auth`. Local mode prints the path of the file on your machine. |
| 10 | `new change` with a name that exists or is not valid | It says that the server is unavailable and tells you to check the connection URL, but the name is the cause. Local mode gives the real cause. Both modes exit with 1 and create nothing. |

The list of differences in the canonical spec has six items: items 1–5, and the local backup line of item 7. The canonical spec also states the rest of item 7. Items 6, 8, 9, and 10 show the current code; the canonical spec does not list them yet.

<a id="remote-order"></a>**Lists have the same order.** `list`, `validate` (several changes), and the message that asks you to choose one of several changes use the last modification by default in both modes. All three values of `list --sort` work. In remote mode, the modification time is the time when the Server received the write, not the time of a file. An older Server does not report this time; the order is then by name.

<a id="remote-preflight"></a>**The check before the first task is the same.** When the state in `instructions apply --json` is `ready`, both modes give `preflight`: the files that the proposal lists and this checkout does not have, and the age of the change in days. Remote mode also looks at the files of the checkout where you run the command. If the proposal has a network path (for example `//host/folder/file.md`), remote mode does not look on that host. It counts the file as missing.

<a id="remote-worktree-policy"></a>**A change of the worktree policy has the same steps.** In both modes, `workflow-config set worktree <value>` first checks, then writes, and then updates the skill files of this checkout. For remote mode, know these two points:

- It sees only the worktrees of this checkout. An open worktree of another person's checkout does not stop `false`. The skill files of that checkout change only when `speclink update` runs there.
- If an older Server supplies no skills, the CLI uses its own templates and says so on stderr. These templates do not make the two worktree skills.

<a id="remote-archive-flags"></a>Two verbs have flags that need a Server that knows them. With an older Server:

- **`archive` with `--skip-specs`, `--no-validate`, or `--mark-tasks-complete`**: the CLI does not send the archive. It stops with exit code 1, and the message names your flags and says that this Server does not support them. The change and the canonical specs stay as they are. An archive without these three flags still works.
- **`new artifact spec` without `--new`**: an older Server does not check the capability name and creates the spec. A newer Server refuses an unlisted name, as a local project does. `speclink validate` still warns about a similar name.

<a id="remote-archive-stamps"></a>**Stamps in a remote archive.** The Server has no code, so it cannot see that a file changed after the stamp. The CLI has the checkout. It compares the files before it sends the archive:

- When a file that a stamp covers has different content or is gone, `archive` stops with exit code 1. It sends no archive to the Server. The text on stderr is the same as in a local project. It names the file and the station to run again.
- The order of the checks is the same as in a local project: open tickets, then open tasks, then stale stamps. `--carry-review` and `--carry-verify` archive with an open ticket, as before. `--mark-tasks-complete` does not skip the check of the stamps.
- When the stamp names a commit that is not in the history of your checkout, stderr has one more line with that commit. A usual reason is that a colleague stamped the change, and you do not have the code yet. Update your checkout to the latest code, and archive again.
- When neither station has a stamp, the CLI compares nothing.
- In a folder without the code, the archive of a stamped change is refused: the stamped files are not there. A person without the code archives with Speclink Desktop or in a host that embeds the engine.
- An older Server can give no state for the stations. Then the CLI archives and says on stderr that it did not compare the code.
- When the Server does not know the schema of a stamped change, it cannot say what the stamp covers. `archive` stops with exit code 1 and sends no archive. Switch the change to a schema that the Server knows with `speclink change schema`, and archive again.
- An entry point without a checkout checks only the tasks: `host.dispatch`, `host.handleRequest`, and Speclink Desktop. It has no files to compare.

**Behavior change:** before, a remote archive did not compare the files, so a change could finish with code that nobody checked.

The `--json` field set and its names are a frozen contract. Fields do not change names and do not disappear. Most names are camelCase. A few fields that were there before this rule have snake_case names: the [table below](#snake-case-fields) lists all of them. No `--json` output without `--detail` contains ticket text: only `review show --json --detail` and `verify show --json --detail` give it, as `content` (see [the ticket text](#ticket-detail)). A new field is always optional, and its name is camelCase. See [the next section](#verb-reference).

### <a id="snake-case-fields"></a>Fields with snake_case names

These `--json` fields have snake_case names. They are part of the same frozen contract as the camelCase fields: they keep these names, they do not become camelCase, and they do not disappear. No other verb has a snake_case field.

| Verb | snake_case fields |
| --- | --- |
| `task done`, `task undone` | `task_id`, `task_desc` |
| `discuss archive` | `archived_to` |
| `analyze` | `change_id`, `artifacts_analyzed`, `artifacts_missing`, `finding_count`, and `summary_msg` and `recommendation_msg` of each finding |
| `drift` | `change_id`, `last_commit`, `commits_since_created`, `broken_anchors`, `tasks_maybe_resolved`, `tasks_blocked_external`, `spec_assumptions`, `total_score`, `primary_recommendation`, `contributes_to_total` |

## <a id="verb-reference"></a>Verbs, flags, and `--json` fields

This section lists the verbs for claims, writes of the shared vocabulary document, discussion restores, landing reports, free fields, and evidence, the login method flags of `auth login`, and the optional fields of `list --json` and `show --json`. `auth login` and `claim` are only for remote projects. All other verbs and flags here work in local projects and in remote projects, with the same output. Each verb accepts `--no-color`.

### `speclink evidence show <change>`

It prints the files that each completed task of the change touched. `speclink task done` writes this record. `evidence show` only reads it.

- `<change>` is an active change first. If no active change has the name, it is an archived change. For an archived change, give the archived name with its date, or only the change name (the newest archive with that name).
- Flag: `--json`.
- A change with no record gives one line of text and exit code 0. An unknown name gives a non-zero exit code.
- The `--json` fields:

| Field | Content |
| --- | --- |
| `change` | The change name |
| `archivedAs` | The archived name with its date. It appears only when the record comes from an archived change. |
| `entries` | One entry for each task: `taskId`, `taskDesc`, `touchedFiles`, and `recordedAt`. `actor`, `repo`, and `headCommit` appear only when they have a value. |
| `files` | The files of all tasks, each one once, in sorted order |

### `speclink claim <change>`

It records that you work on the change, so that other people do not start the same work. Only a remote project has claims. A local project refuses the verb, with or without `--release`.

- Flags: `--release`, `--json`.
- Without `--release`, the verb claims the change. A repeat claim by the same person succeeds and writes nothing. If another person holds the claim, the verb stops with a non-zero exit code, and stderr names the holder.
- `--release` removes the claim. After that, any person can claim the change again.
- **Any person who can write to the project can release a claim.** The person does not have to be the holder. The engine has no rule about who releases. A rule such as "only the holder releases" belongs to the host, in its `beforeCommand` hook. See [the example in the Node SDK](sdk-node.md#release-hook).
- A release prints `✓ Released claim on change: <change> (was claimed by <holder>)`.
- `--release` on a change with no claim is not an error. It prints `Change '<change>' is not claimed — nothing to release`, it writes nothing, and the exit code is 0.
- `claim --json` prints `{"change":"add-login","claimedBy":"Demo <demo@example.com>"}`.
- `claim --release --json` prints `{"change":"add-login","released":true,"previousHolder":"Demo <demo@example.com>"}`. `released` is `false` when the change had no claim. `previousHolder` appears only when the claim named a holder.
- A refused claim, an unknown change, and a local project give a non-zero exit code. The message goes to stderr, and stdout has no JSON.
- In the Node SDK, `dispatch(['claim', name])` now returns the `--json` object, as each verb with a JSON form does. Before `claim` had a JSON form, it returned `{ output }`. A host that reads `output` must read `claimedBy`.

The hook gets the release under the command name `claim-release`, with the change name in `params.name`. This name is not `claim`: a hook that refuses only `claim` does not refuse a release. For a hook that lets only the holder and an admin release, see [the Node SDK](sdk-node.md#release-hook).

To see who holds a change, read `claimed` in `speclink show <change> --json`. See [the fields below](#verb-reference).

### `speclink language replace --stdin`

Writes the content of stdin as the full shared vocabulary document of the project (`LANGUAGE.md`). The verb creates the document when there is none. It replaces the full document when there is one, and does not merge.

- Flags: `--stdin` (necessary), `--json`. A call without `--stdin` is a usage error.
- To change one entry: read the full document with `speclink language show`, change it, and write the full document back. Do no other step between the read and the write.
- A replace prints `✓ Replaced the LANGUAGE document`. A call that creates the document prints `✓ Created the LANGUAGE document`.
- `--json` prints `{"created":true}`. `created` tells if this call created a document that did not exist.
- The verb refuses content that is empty or has only whitespace. It ends non-zero, and the document does not change. The message goes to stderr, and stdout has no output.
- Write access is sufficient. The verb does not need the permission to change workflow policy.
- The hook gets the command name `language-replace`. `params` has only the size of the text in bytes (`bytes`), not the text. The event after a write is `language-replaced`.
- With an older Server that does not have this endpoint, the verb ends non-zero, and the message says that the Server does not support the verb.

### `speclink discuss restore <slug>`

Brings an archived discussion back as a live record. Use it when a discussion was archived by mistake, for example when the last-cut flag was on the wrong cut and the record was archived together with the change.

- Flags: `--json`.
- When a slug has more than one archived record, the verb brings back the newest one. This is the record that `speclink discuss show <slug>` reads. The other records stay archived. The content of the record does not change.
- Success prints two lines: `✓ Restored discussion: <slug>` and `  From: <archived file name>`.
- `--json` prints `{"slug":"board-search-bar","restoredFrom":"2026-11-10-board-search-bar.md"}`.
- The verb refuses when the slug has a live record. It reports not found when the slug has no archived record. The two cases end non-zero and write nothing.
- The verb does not change the content of the record, and it does not put the hold flag back. After the restore, do the step that was blocked: spin out the next change, or continue the discussion.
- When a verb that continues a discussion, spins out a change, `discuss link`, or `discuss seal` finds an archived discussion, its error message points at this verb.
- The hook gets the command name `discuss-restore`, with the slug in `params.slug`. The event after a restore is `discussion-restored`.
- With an older Server that does not have this endpoint, the verb ends non-zero, and the message says that the Server does not support the verb.

### `speclink discuss set-cut <slug> <cut> <change>...`

Writes the change names of one cut of the conclusion. Use it when a cut was spun out under other names: a change got another name at propose time, or one cut became several changes. `speclink plan`, the `cuts` of a discussion response, and the cut cards of Speclink Desktop count a cut as spun out only when the names in the bold of its item (``**cut 3 `name-a`**``) are in `promoted_to`. Until the bold has the real names, the cut stays in the list of cuts that are not spun out.

- Arguments: the discussion slug, the cut number as the conclusion writes it (for example `"cut 3"`, `"第 2 刀"`, or `刀二`; case and spaces do not matter, so `cut3` is the same cut), and one or more change names. Flags: `--json`. The verb does not read stdin. A call with no change name is a usage error.
- The verb removes the change names from the bold of that cut, and writes the given names at the end of the bold, in the given order. When a name repeats, the verb keeps the first one. The cut number, the scope sentence, and the text after the bold do not change. When a cut had its names after the bold, the names go into the bold. When the text between two removed names has only punctuation and spaces, the verb removes that text too: ``**cut 2 `a`、`b`**`` with the names x and y becomes ``**cut 2 `x` `y`**``. The verb keeps that text when its removal would change the cut number, the scope sentence, or the note of the cut.
- The rest of the record does not change: the frontmatter (`status`, `hold`, and `promoted_to` included), the Context, the rounds, and the other lines of the conclusion. The verb writes no change metadata, so no change gets the flag for a refresh. Do not conclude the discussion again to change a name: a new conclusion gives the flag to every change in progress that the discussion spun out.
- The names do not have to be in `promoted_to` yet. You can set the list first and create the changes one by one: `speclink plan` lists the names that are not spun out yet.
- A write prints two lines: `✓ Set cut 3 of discussion talk-a: b, c, d` and `  Was: name-a`. When the bold had no names, the second line is `  Was: (none)`. When the bold has the same names in the same order already, the verb writes nothing and prints one line: `✓ cut 3 of discussion talk-a already lists: b, c, d`. The output does not change with the `locale`.
- `--json` prints `{"slug":"talk-a","cut":"cut 3","changes":["b","c","d"],"previousChanges":["name-a"],"unpromoted":["c","d"],"changed":true}`. `cut` is the cut number as the conclusion writes it. `previousChanges` has the names that were in the bold (empty when there were none). `unpromoted` has the names of `changes` that are not in `promoted_to`. `changed` tells if the verb wrote the record.
- The verb refuses, writes nothing, and ends non-zero in these cases: a change name is not kebab-case; the discussion does not exist; the discussion is archived (the message points at `speclink discuss restore <slug>`); the conclusion has no cut with that number (the message lists the cuts that it has); two cuts have that number; the line of the cut occurs more than one time in the conclusion (a copy in a fenced block or in an HTML comment counts); the item of the cut is not a top-level `- ` line that the verb can change in place (for example, the cut is on the `**Decision**:` line, or the line has an HTML comment in it). The message goes to stderr.
- The hook gets the command name `discuss-set-cut`, with `slug`, `cut`, and `changes` in `params`. The event after a write is `discussion-cut-set`, with `slug` and `cut` in its payload.
- With an older Server that does not have this endpoint, the verb ends non-zero, and the message says that the Server does not support the verb.

### `speclink change landed <change>`

It reports the commit that the code of the change landed on.

- Flags: `--commit <sha>`, `--branch <name>`, `--json`.
- Without `--commit`, the CLI uses the HEAD of the current checkout. Outside a git checkout and without `--commit`, it stops with a non-zero exit code.
- `--branch` replaces the branch that the change records. Without it, the recorded branch stays.
- **It only records. It checks nothing.** The engine stores the commit, the branch (when you give one), the time of the report, and the reporter. It does not read git. It does not check that the commit exists or that it is on the main branch. A rule such as "no archive before the code lands" belongs to the host, in its `beforeCommand` hook.
- `--commit` must have the correct shape: 7 to 64 hexadecimal characters. A branch name has 1 to 255 characters, with no whitespace and no control characters. A wrong shape is refused, and nothing is written.
- A new report replaces the last one. You can also report for a change that is still Proposed. The report does not change its stage.
- `--json` prints `{"change":"add-login","commit":"<sha>","branch":"speclink/add-login"}`. `branch` appears only when this call has `--branch`.

The `commit` and `worktree-merge` skills run it for you after a commit or a merge. See [the workflow](workflow.md#commit).

### <a id="review-carry"></a>`speclink review carry <change>`

After a branch catches up with the main branch (a rebase), it checks whether the stamps of the two quality stations still hold. If they can carry over, it updates them. The review station and the verify station share this one command.

- Usage: `speclink review carry <change> --base <rev> --stamped <rev> [--json]`. It does not read stdin. `--base` is the commit of the main branch before the merge. `--stamped` is the commit of the branch before the rebase. Both are required.
- Run it on the branch after the rebase. `--base` must be an ancestor of HEAD, and the files that the stamps cover must be committed.
- Each file that a stamp covers gets one of four results:

  | `status` | Meaning |
  | --- | --- |
  | `unchanged` | The content is the same as at the stamp |
  | `rechecked` | The content changed, and the open ticket of this station checked the file |
  | `sameEdit` | The main branch changed the file too, and each line that this change adds or removes in it is the same as at the stamp. Only the part of the main branch is different |
  | `changed` | The content changed in another way. Check the file again first |

  The list also has files that no stamp covers: a file that this change edits after the rebase and did not edit at the stamp, for example because the main branch renamed it. Such a file is `changed` for each station with a stamp, until the ticket of that station has checked it. Files in the spec folder and files that `task done` never records are not in the list.

- `state` gives the result:

  | `state` | Exit code | What it writes |
  | --- | --- | --- |
  | `unchanged` | 0 | Nothing |
  | `carried` | 0 | One write updates each station with a stamp: the stamp records the current content, the commit, and the time. The open ticket is used up, and its rounds are added to the stamp. The time of the stamp and the person who stamped stay the same |
  | `needsRecheck` | 1 | Nothing. stderr lists the files to check again, station by station |

- `--json` prints the object below. `stations` has only the stations with a stamp, review first. With `needsRecheck`, the same JSON still goes to stdout:

  ```json
  { "change": "add-login", "state": "carried", "stations": [{ "station": "review", "files": [{ "path": "src/login.rs", "status": "sameEdit" }] }] }
  ```

- The verb refuses, writes nothing, and ends non-zero in these cases: the change does not exist; neither station has a stamp; a code task is not done, or the number of tasks is not the same as at the stamp; the last round of an open ticket still has a must-fix finding; the content at the `--stamped` commit is not the stamped content; a file that a stamp covers is not committed; `--base` or `--stamped` names no commit or starts with `-`; `--base` is not an ancestor of HEAD; the project root is not a git checkout; something else changed the metadata or a ticket of the change while this verb compared the files (run it again). The message goes to stderr. **Behavior change:** the last case is new. Before, this verb could overwrite that change.

<a id="review-carry-remote"></a>In a remote project:

- The stamps and the tickets are on the Server. The files and the commits come from your checkout. The result, the output, and the exit code are the same as in a local project.
- With `unchanged` and `needsRecheck`, the CLI sends no write.
- When somebody changes a stamp or a ticket while the verb compares the files, the Server refuses the write, and nothing changes. The message asks you to run the verb again. Another change to the metadata, for example a free field, does not stop the verb, and it is kept.
- When the connection breaks during the write, the CLI cannot know if the write is done, and stderr says so. When the Server answers again, run the verb with `--stamped HEAD`. The result `unchanged` or `carried` means that the stamps are carried over. If the verb refuses, run it with the first `--stamped` commit again.
- An older Server does not support it. The CLI says so and stops with exit code 1 before it reads git. After the merge, run the stamped stations again.

The `worktree-merge` skill runs it for you before the merge. See [the stamps after a merge](workflow.md#stamps-after-merge).

### Free fields: `change field` and `discuss field`

Free fields are your own key/value data, for example the number of the related ticket. Speclink stores them and never reads them: no verb changes its behavior because of a field. Do not put a password or a key in a field.

| Verb | What it does |
| --- | --- |
| `speclink change field set <change> <key>=<value>...` | Sets one or more fields of a change |
| `speclink change field unset <change> <key>...` | Removes fields of a change |
| `speclink discuss field set <slug> <key>=<value>...` | Sets one or more fields of a discussion |
| `speclink discuss field unset <slug> <key>...` | Removes fields of a discussion |

- All four verbs accept `--json`.
- For `set`, the value is all text after the first `=`. With several pairs, the verb writes all of them or none.
- For `unset`, a key that does not exist is not an error.
- A key starts with a lowercase letter. After that, it has lowercase letters, digits, `_`, `.`, and `-`. Its maximum length is 64 characters.
- A value is one line of text with no control characters. Its maximum size is 1024 bytes. A value is always a string.
- A change or a discussion holds 32 keys at most.
- An unknown change or discussion, a key or value that breaks the rules, or more than 32 keys gives a non-zero exit code, and nothing is written. You cannot change the fields of an archived change or discussion.
- `--json` prints all fields after the write: `{"change":"add-login","fields":{"ticket":"PROJ-1"}}`. For a discussion, the key is `discussion`.

To set fields at creation, use `--field <key>=<value>`. You can repeat it:

```bash
speclink new change add-login --field ticket=PROJ-1 --field source=portal
speclink discuss new "Board search bar" --field owner=alice
```

The fields go into the same write as the creation. An older Server that does not know free fields still creates the change or the discussion, but it ignores the fields. The CLI then prints a warning.

### Login method flags of `auth login`

Without a flag, `speclink auth login` first asks the Server which login methods it supports (`GET /api/speclink/v1/auth-methods`). Then it uses the first one in this fixed order: browser login, device login, access key. If the Server declares no methods, the CLI tries device login first, as before. Four flags select a method:

| Flag | What it does |
| --- | --- |
| `--browser` | Signs in through the login service that the Server declares, in a browser. If the Server does not declare browser login, the CLI stops with a non-zero exit code. |
| `--device` | Authorizes this device with a code |
| `--pat` | Asks you to paste an access key |
| `--token-stdin` | Reads an access key from stdin, for CI and scripts |

For the full login steps, see [Remote Getting Started](remote-getting-started.md#cli).

### <a id="status-json"></a>`speclink status --change <change> --json`

The report has `changeName`, `schemaName`, `isComplete`, `applyRequires`, and `artifacts`. Each artifact has `id`, `outputPath`, `status`, and `required`, in this order, plus `missingDeps` at the end when it is blocked. The keys come in the order of the report, not in alphabetical order.

`required` is a boolean. It is `true` when the artifact is in `applyRequires` of the schema, or when it is a prerequisite of one of those artifacts (follow the `requires` of the schema back, however deep). It is `false` in all other cases. Only the schema decides it: the value does not change when you write the artifact. In the two built-in schemas, `design` is `false`:

| Schema | `true` | `false` |
| --- | --- | --- |
| `spec-driven` | `proposal`, `specs`, `tasks` | `design` |
| `no-spec-change` | `proposal`, `tasks` | `design` |
| A custom schema | `applyRequires` and all their prerequisites | All other artifacts |

If `applyRequires` of a custom schema is empty, every artifact is `false`.

A local project, the CLI in remote mode, and the host kit (`host.dispatch`, the `read` function of the hook, and `engine.dispatch` of Node) give the same `required` for the same data. An older Server does not send `required`. Then the artifacts have no `required` key, and the command does not fail. The human output (without `--json`) does not show `required`.

```json
{
  "changeName": "add-demo",
  "schemaName": "spec-driven",
  "isComplete": false,
  "applyRequires": [
    "tasks"
  ],
  "artifacts": [
    {
      "id": "proposal",
      "outputPath": "proposal.md",
      "status": "done",
      "required": true
    },
    {
      "id": "design",
      "outputPath": "design.md",
      "status": "ready",
      "required": false
    },
    {
      "id": "specs",
      "outputPath": "specs/**/*.md",
      "status": "done",
      "required": true
    },
    {
      "id": "tasks",
      "outputPath": "tasks.md",
      "status": "done",
      "required": true
    }
  ]
}
```

### New fields of `list --json` and `show --json`

All fields below are optional, except `completedTasks` and `totalTasks` of `show --json`: a change always has those two. When an optional field has no value, its key does not appear. Thus a project that does not use these features gets the same output as before, byte for byte, apart from those two keys.

Each change in `speclink list --json` always has `completedTasks`, `name`, `status`, and `totalTasks`. It has `summary` only when the summary is not an empty string. The new fields of each change:

| Field | Content |
| --- | --- |
| `deltaCapabilities` | The capability names of the delta specs of the change, in ascending order. It appears only when the change has delta specs. An older Server that does not send it gives no key, and the command does not fail. |
| `created` | The creation date, `YYYY-MM-DD` |
| `modifiedAt` | The time of the last modification of a document of the change, as an RFC 3339 UTC time. It does not appear when the store cannot tell. In a local project, the value comes from file times, and a checkout or a copy also changes them. Use it only to estimate how long a change was idle. |
| `fields` | The free fields |

`status` has two values only: `done` when the change has at least one task and every task is checked, and `in-progress` in all other cases. For a change whose `status` is `done`, the `stage` of `--detail` is always `ready`. To tell "not started" from "half done", read `stage`.

Without `--detail`, `list --json` has no quality station fields, also in a remote project.

#### <a id="list-detail"></a>`speclink list --json --detail`

`--detail` adds what each change has on record: the two quality stations, the claim, the branch, the landing, the creator, and the source discussions, and also the stage, the first line of the proposal's Why, the start date, the creator's identifier, the ready date, and the number of open questions in the design. One call then answers questions such as "which changes passed review" and "which changes do I hold".

- `--detail` works only with `--json`, and it does not go with `--archived`. `speclink list --detail` stops with a usage error: a non-zero exit code, a message on stderr, and nothing on stdout. Through the call entry point (`host.dispatch`), the error code is `invalid_argv`.
- Without `--detail`, the output of `list --json` is the same as before, byte for byte.
- `--detail` does not change the fields that were there before or the order of the items. With `--specs`, it adds keys to each item of the `specs` section: see [`speclink list --specs --json --detail`](#list-specs-detail).

Each key below except `stage` appears only when the change has that record:

| Field | It appears when | Content |
| --- | --- | --- |
| `stage` | For each change whose metadata reads | `proposed`, `in-progress`, or `ready`: the same as the `stage` of the change in `plan --json`. The value does not come from `plan`, so it is there also when the declared dependencies make a cycle and `plan` fails. |
| `whyExcerpt` | The proposal's first `## Why` section has a line with content | That line as written (outer whitespace removed), not cut. Empty lines, lines that start with `#` (for example `### Sub-heading`), and HTML comments (from a line that starts with `<!--` to the first line that holds `-->`) are no content. When the first Why section has no content, a later `## Why` does not stand in. `summary` keeps its limit of 30 characters. |
| `startedAt` | The metadata recorded the start | The start date, `YYYY-MM-DD` |
| `createdById` | The metadata recorded the creator's identifier | As recorded. A change created through the host kit records the caller's identifier; a change created by the local CLI has none. Each person who can read the project can see it, so a host must not use a secret value as the identifier. |
| `readyAt` | The metadata recorded a ready time, and the change now has at least one task and every task is checked | The date every task got checked, `YYYY-MM-DD`. `task done` records it when it checks the last task, and it records the time before it writes the task list back: when the time cannot be recorded, the task stays unchecked, and a retry records it again. Unchecking a task does not remove the record, but the key then does not appear. Checking every task by editing tasks.md records nothing. |
| `review`, `verify` | The station has an open ticket or a stamp | The same object as in `show --json` below: a stamped station has `outstanding`, `stampedAtTime`, and `carriedAt` when the stamp recorded them, and it has no `scope` and no `missing`. An open station (`inProgress`) also has `rounds`: the number of rounds in its ticket. |
| `claimed` | A person holds the change | The same object as in `show --json` below: `by`, plus `byId` and `at` when the claim recorded them |
| `branch` | The start marker or the landing report recorded a branch | The branch name |
| `landed` | A landing report exists | `commit` only. For the report time and the reporter, use `show --json`. |
| `createdBy` | The metadata recorded a creator | The creator, as the metadata records it |
| `fromDiscussions` | The change came from a discussion | The slugs of the source discussions, in the order of `fromDiscussions` in `show --json` |
| `openQuestions` | The design has an `## Open Questions` section | The number of questions that the design leaves open: the top-level list items in the first `## Open Questions` section. A top-level item is a line with no space or tab at its start that starts with `- `, `* `, `+ `, or one to nine digits, then `.` or `)`, then a space. Nested items, lines in a fenced code block, and lines in an HTML comment do not count. A heading in a fenced code block or in an HTML comment does not start the section. The next line that starts with `## ` ends the section. The engine does not read the text of an item: the list item `- None.` counts as 1, and the sentence `None.` gives 0. So 0 means that the section has no list item, and a missing key means that the change has no design, the design has no such section, or the metadata is corrupt. The heading must be in English as written, and it must start at the start of its line: a translated heading or an indented heading is not found. The key gives the number only: read the questions from the `design` key of `show --json`. |

```json
{
  "changes": [
    {
      "completedTasks": 5,
      "name": "add-login",
      "status": "done",
      "totalTasks": 5,
      "created": "2026-11-01",
      "review": { "state": "stamped", "stampedAt": "2026-11-02", "stampedAtTime": "2026-11-02T14:03:44+08:00", "outstanding": 0, "rounds": 2, "tasksTotal": 5, "commit": "0123456789ab" },
      "verify": { "state": "inProgress", "rounds": 1 },
      "claimed": { "by": "Demo <demo@example.com>", "byId": "u_42", "at": "2026-11-18T10:00:00+08:00" },
      "branch": "speclink/add-login",
      "landed": { "commit": "0123456789ab" },
      "createdBy": "Demo <demo@example.com>",
      "fromDiscussions": ["login-flow"],
      "whyExcerpt": "Sign-in needs a second rule to stop requests that are sent twice.",
      "stage": "ready",
      "startedAt": "2026-11-01",
      "createdById": "u_42",
      "readyAt": "2026-11-02",
      "openQuestions": 0
    },
    { "completedTasks": 0, "name": "add-search", "status": "in-progress", "totalTasks": 3, "created": "2026-11-10", "stage": "proposed", "openQuestions": 2 }
  ]
}
```

- The same data gives the same keys and values in a local project, in a remote project, and through `host.dispatch`. A local project has no claims, so `claimed` does not appear there.
- In a remote project, the CLI makes these keys from the one response of `GET /changes`. It sends no request for each change.
- A missing key means that the change has no such record. An older Server does not send some of these fields: the keys are then missing too, and the command does not fail. Do not read a missing `review` or `verify` as "the station did not run".
- A change with corrupt metadata has `metaError` and none of these keys.
- The list does not tell whether files changed after a stamp. `review` and `verify` show the recorded state only, as in `show --json`.
- `claimed.byId` and `createdById` are the identifiers that the host gives for the person. Each person who can read the project can see them.
- An older Server does not send `stage`, `whyExcerpt`, `createdById`, `readyAt`, or `openQuestions`. The keys are then missing, and the command does not fail. `show --json` counts `openQuestions` from the design that it already reads, so it does not need a newer Server.
- A station whose ticket does not parse has no `rounds`, and the list does not fail. An older Server that does not send `rounds` gives `{ "state": "inProgress" }`.
- Through `host.dispatch`, `--detail` reads the open tickets to count their rounds and the designs to count their open questions: one more store read for all of them, and no read more when no change has an open ticket or a design.

#### <a id="list-specs-detail"></a>`speclink list --specs --json --detail`

With `--specs`, `--detail` adds a summary to each canonical spec:

- the purpose of the spec
- the number of its requirements
- the change that changed it last

A host screen that lists the specs can then show these facts, and it does not read each spec document.

| Field | Type | It appears when | Content |
| --- | --- | --- | --- |
| `requirementCount` | Integer | For each spec | The number of lines of the spec that start with `### Requirement:`. It is 0 when the spec document cannot be read. |
| `purposeExcerpt` | String | The `## Purpose` section has a line with content | The first non-empty line of the `## Purpose` section as written (outer whitespace removed), not cut. The section ends at the next line that starts with `## `. The placeholder text that an archive writes into a new spec appears as it is, and no other key marks it. |
| `lastChange` | String | The spec has a `@trace` block with a `source` and an `updated` that starts with a date | The name of the change that last added or modified a requirement of this spec |
| `lastChangeDate` | String | `lastChange` appears | The date of that update, `YYYY-MM-DD` |

```json
{
  "specs": [
    {
      "id": "auth",
      "lastChange": "add-sso",
      "lastChangeDate": "2026-11-20",
      "path": "specs/auth",
      "purposeExcerpt": "The contract for sign-in and sessions.",
      "requirementCount": 2
    }
  ]
}
```

- `lastChange` and `lastChangeDate` come from the `@trace` comments in the text of the spec. An archive writes one `@trace` block after each requirement that it adds or modifies. The command takes the block with the latest `updated` value. The two keys appear together, or the two do not appear.
- These two keys do not come from the modification time of a file or of the store. An import, a copy, or a clone does not change them.
- A change that only removes requirements leaves no `@trace` block. Such a change is never the `lastChange`.
- An `updated` value is a date or a full time. The command compares the calendar day first (the first 10 characters), then the full value. When two blocks have the same value, the first one in the document stays. `lastChangeDate` is the first 10 characters as written, with no time zone conversion.
- A key with no value does not appear. No key is `null` or an empty string.
- Without `--detail`, each item has `id` and `path` only. The output of `list --specs --json` and of `list --specs` is the same as before, byte for byte.
- `--changes` can go with it. `speclink list --specs --changes --json --detail` has the two sections, each with its detail.
- `id`, `path`, and the order of the items are the same with and without `--detail`.
- In a remote project, the CLI makes these keys from the one response of `GET /specs`. It sends no request for each spec. An older Server does not send these fields: the four keys are then missing, `requirementCount` too, and the command does not fail.
- Through `host.dispatch`, the command gets all the spec documents in one store read.

#### <a id="list-archived"></a>`speclink list --archived --json`

`--archived` lists the archived changes instead of the active ones, newest first. A host screen that shows the archive can then read it through a verb.

- `--archived` works only with `--json`, and it does not go with `--specs`, `--changes`, or `--detail`. `speclink list --archived` and, for example, `speclink list --archived --json --detail` stop with a usage error: a non-zero exit code, a message on stderr, and nothing on stdout. Through `host.dispatch`, the error code is `invalid_argv`.
- The output is `{ "archived": [ … ] }`, with no `changes` and no `specs`. When nothing is archived, it is `{ "archived": [] }`.
- The items are in descending order of `datedName`. `--sort` does not change this order.
- Without `--archived`, the output of `list` and of `list --json` is the same as before, byte for byte.

| Field | It appears | Content |
| --- | --- | --- |
| `datedName` | Always | The archived name with its date, for example `2026-11-22-add-two` |
| `date` | Always | The date at the start of `datedName`, `YYYY-MM-DD`. It is an empty string when the name has no date. |
| `name` | Always | `datedName` without its date. It is the whole `datedName` when the name has no date. |
| `reviewOutcome`, `verifyOutcome` | Always | `none`, `stamped`, or `notPassed`, as in [`GET /archived`](#archived-items) |
| `tasksTotal`, `tasksDone` | Both, when the archived change has a task list | The number of tasks and the number of checked tasks |
| `createdBy` | The metadata recorded a creator | The creator |
| `createdById` | The metadata recorded the creator's identifier | As recorded |
| `fromDiscussions` | The change came from a discussion | The slugs of the source discussions |
| `deltaCapabilities` | The archived change has delta specs | The capability names, in ascending order |
| `fields` | The change has free fields | The free fields |
| `whyExcerpt` | The first `## Why` section of the archived proposal has a line with content | That line as written (outer whitespace removed), not cut. The rule is the same as for the key of [`list --json --detail`](#list-detail), so a change has the same value before and after its archive. |

```json
{
  "archived": [
    {
      "createdBy": "Ann <ann@example.com>",
      "date": "2026-11-22",
      "datedName": "2026-11-22-add-two",
      "deltaCapabilities": ["auth"],
      "fromDiscussions": ["two"],
      "name": "add-two",
      "reviewOutcome": "stamped",
      "tasksDone": 3,
      "tasksTotal": 3,
      "verifyOutcome": "stamped",
      "whyExcerpt": "The board has no search bar, and you must look in each column to find a card."
    },
    { "date": "2026-11-10", "datedName": "2026-11-10-old-one", "name": "old-one", "reviewOutcome": "none", "verifyOutcome": "none" }
  ]
}
```

- An archived change whose metadata does not parse is still listed. It has no `createdBy`, `createdById`, `fromDiscussions`, or `fields`, and its two outcomes are judged as if it had no stamp. It still has `whyExcerpt`, because this key comes from the proposal only. In `list --json --detail`, a change with corrupt metadata has no `whyExcerpt`.
- `whyExcerpt` does not appear when the archived change has no proposal, when the proposal has no `## Why` section, or when the first Why section has no content. The value is the text of the proposal as written. It does not change with the `locale` setting.
- To read a document of an archived change, use `speclink artifact cat <artifact> --change <datedName>`, for example `speclink artifact cat specs/auth --change 2026-11-22-add-two`.
- The same data gives the same items in a local project, in a remote project, and through `host.dispatch`. In a remote project, the CLI makes the output from the one response of `GET /archived`. An older Server that does not send `deltaCapabilities` or `whyExcerpt` gives items without that key, and the command does not fail. When the Server cannot be reached or the login is not valid, the command fails as `list --json` does.
- Through `host.dispatch`, `beforeCommand` gets the command name `list`, with `archived: true` in its parameters. The list costs the store one list of the archive and one read. The proposals of all the archived changes come in that one read.

`speclink show <change> --json`:

| Field | Content |
| --- | --- |
| `review`, `verify` | The state of the review station and of the verify station. `state` is `inProgress` (an open ticket) or `stamped`. A stamped station also has `stampedAt` (the date of the stamp, `YYYY-MM-DD`), `rounds`, and `tasksTotal`. `stampedBy`, `stampedWith`, `commit`, `outstanding`, `stampedAtTime`, and `carriedAt` appear only when the stamp recorded them. `outstanding` is the number of must-fix findings (CRITICAL or WARNING) that the last round still had at the stamp: above 0 means that the stamp was made with `--accept`. `stampedAtTime` is the time of the stamp, RFC 3339 with the time zone, to the second. `carriedAt` is the time when a merge carried the stamp over (see [`review carry`](#review-carry)), RFC 3339 with the time zone. It does not appear when no merge did that, and `stampedAt` and `stampedAtTime` keep the time of the stamp. `commit` is the HEAD of the checkout at the stamp, or at the carry-over when there was one. The CLI records it only when each file in the Scope union of the ticket has the same content on HEAD as in the working tree, so a stamp made before its files were committed has no `commit`. A stamp from before these records has no `outstanding`, and a stamp time recorded as a date only gives no `stampedAtTime`. `missing` (the files that were gone at the stamp) appears only with `--detail`: see [below](#show-detail). A station with no ticket and no stamp has no key. |
| `branch` | The branch that the start marker recorded, or the branch from the landing report |
| `landed` | The landing record: `commit` and `at` (the report time, RFC 3339). `by` appears only when the report has a reporter. |
| `claimed` | The claim record: `by` (the holder). `byId` (the identifier of the holder) and `at` (the time of the claim, as the change data records it) appear only when the claim recorded them. A change with no claim has no key. An older Server that does not send the identifier and the time gives `by` only. |
| `fields` | The free fields |
| `stage`, `whyExcerpt`, `startedAt`, `readyAt` | The same rules and the same values as the keys of [`list --json --detail`](#list-detail). `stage`, `whyExcerpt`, and `readyAt` come from the full text of `proposal` and `tasks` in the output, so a change with no task list has the `stage` `proposed`. When the metadata is corrupt, these three keys do not appear. |
| `createdBy` | The creator that the metadata recorded. It does not appear without a record. |
| `createdById` | The creator's identifier, with the same rules as in `list --json --detail` |
| `openQuestions` | The same rule and the same value as the key of [`list --json --detail`](#list-detail), counted from the full text of `design` in the output, with or without `--detail`. An archived change that `show` reads by its name has it by the same rule. A spec has no such key. It does not appear when the metadata is corrupt. In a remote project, the CLI counts it from the design that it already reads: it sends no other request, and it does not need a newer Server. |
| `completedTasks`, `totalTasks` | The number of checked tasks and the number of all tasks, counted as `list --json` counts them for the same change. A change always has both keys, with or without `--detail`, and also when its metadata is corrupt. A change with no task list has 0 and 0. A spec has neither key. In a remote project, the CLI counts them from the task list that it already reads, and sends no other request. |

```json
{
  "name": "add-login",
  "review": { "state": "stamped", "stampedAt": "2026-11-02", "stampedAtTime": "2026-11-02T14:03:44+08:00", "outstanding": 0, "rounds": 2, "tasksTotal": 5, "commit": "0123456789ab" },
  "verify": { "state": "inProgress" },
  "branch": "speclink/add-login",
  "landed": { "commit": "0123456789ab", "at": "2026-11-03T10:10:00+08:00", "by": "Demo <demo@example.com>" },
  "claimed": { "by": "Demo <demo@example.com>", "byId": "u_42", "at": "2026-11-18T10:00:00+08:00" },
  "fields": { "ticket": "PROJ-1" },
  "stage": "ready",
  "whyExcerpt": "Sign-in needs a second rule to stop requests that are sent twice.",
  "startedAt": "2026-11-01",
  "readyAt": "2026-11-02",
  "openQuestions": 0,
  "completedTasks": 5,
  "totalTasks": 5,
  "createdBy": "Demo <demo@example.com>",
  "createdById": "u_42"
}
```

This is a deliberate change of the output: each `show --json` has `stage`, and the other keys when the change has the records. Each `show --json` of a change also has `completedTasks` and `totalTasks`: this is a deliberate change too, and the keys and the values that were there before do not change. The human `show` does not change.

The example leaves out the fields that existed before, such as `schema`, `proposal`, and `tasks`. `tasks` is the full text of tasks.md; for how to cut a task line into a title, a body, and a verification, see [The shape of a task line](#task-line-shape). The free fields also appear in the discussion data of `discuss list --json`, `discuss show --json`, and `discuss search --json`.

#### <a id="show-detail"></a>`speclink show <change> --json --detail`

`--detail` adds the scope of each stamp: the path and the fingerprint of each file that the stamp covered. It also adds the rounds of an open ticket. A host can then compare the files on its main branch with the files that passed the station, also after a squash or a rebase gives the commits new identifiers.

- `--detail` works only with `--json`. `speclink show <change> --detail` stops with a usage error: a non-zero exit code, a message on stderr that names `--json`, and nothing on stdout. Through `host.dispatch`, the `read` of a hook, and `engine.dispatch`, the error code is `invalid_argv`.
- A stamped station (`review` or `verify` with `state` `stamped`) also has `scope`: an array with one `{ "path", "hash" }` for each file, in the order of the record. `path` is the path from the repo root, with forward slashes. `hash` is the fingerprint at the stamp, in lowercase hexadecimal. A stamp that recorded no fingerprint has `"scope": []`.
- A stamped station also has `missing` when the stamp recorded at least one file that was gone from the working tree at the stamp: an array of paths from the repo root, with forward slashes, in the order of the record. Without such a file, the key does not appear: the output never has an empty `missing`. `show --json` without `--detail` and `list --json --detail` have no `missing`, as for `scope`.
- `scope` appears only in a stamped station. A station with an open ticket has `rounds` instead: the number of rounds in its ticket, as in `{ "state": "inProgress", "rounds": 2 }`. The key does not appear when the ticket does not parse, or when an older Server does not send it. A station with no record has no key, as without `--detail`.
- Without `--detail`, `show --json` has none of the keys above: `--detail` adds only `scope`, `missing`, and the `rounds` of an open ticket. `list --json --detail` has no `scope`. For a spec (`--item-type spec`, or a name that is a spec), the output is the same with and without `--detail`.
- The same data gives the same `review` and `verify` in a local project, in a remote project, and through `host.dispatch`. In a remote project, the CLI takes `scope`, `missing`, and `rounds` from the one response of `GET /changes/{name}` and sends no other request. An older Server that does not send the stations gives no `review` and no `verify`, and the command does not fail. An older Server that does not send `outstanding`, `stampedAtTime`, `carriedAt`, or `missing` gives a station without that key, and the command does not fail.
- `scope` is what the stamp recorded. The output does not tell whether a file changed after the stamp. A file that was gone at the stamp is not in `scope`: it is in `missing`. For the fingerprint function and a hook that compares the files, see [the Node SDK](sdk-node.md#stamp-scope).

```json
{
  "name": "add-login",
  "review": {
    "state": "stamped",
    "stampedAt": "2026-11-02",
    "stampedAtTime": "2026-11-02T14:03:44+08:00",
    "outstanding": 0,
    "rounds": 2,
    "tasksTotal": 5,
    "commit": "0123456789ab",
    "scope": [
      { "path": "src/auth.ts", "hash": "42c1e65b2c948bb754efb6ac171319d6e97ecb3d9afd4f20bd91b3ded25183c0" },
      { "path": "src/login.ts", "hash": "e9024f1a07d29d52ad3aa5e1a18e94db1f3a9fd32b89e39d47c472cd99071e13" }
    ],
    "missing": ["src/session.ts"]
  },
  "verify": { "state": "inProgress", "rounds": 2 }
}
```

#### <a id="show-archived"></a>`speclink show <archived change>`

`show` also reads an archived change. A host can then check the result of an archive with the verb that it uses before the archive.

- `show <name>` looks for the name in this order: an active change, then a spec (not with `--item-type change`), then an archived change. `--item-type spec` looks for a spec only. A name that an earlier step finds gives the same result as before.
- An archived change is found by its archived name (`2026-11-30-add-login`), or by its own name (`add-login`): its own name gives the newest archive of that name. This is the rule of `artifact cat --change` and `evidence show`. A name that is not one path segment is not found.
- When a change and a spec have the same name, `show <name>` reads the spec. Add `--item-type change` to read the archived change.
- When no step finds the name, the error code, the message, and the exit code are the same as before: `Item '<name>' not found as a change or spec.`, or `Change '<name>' not found.` with `--item-type change`, or `Spec '<name>' not found.` with `--item-type spec`.
- The `--json` output has the keys of an active change, with the same rules. `name` is the change's own name, without the date. The output also has `archivedAs` (the archived name), `archivedAt`, and `archivedBy` (who archived it; only when the metadata recorded it). `archivedAt` is the archive time as the metadata recorded it. An older archive without this record gives the date at the start of the archived name, and an empty string when the name has no date, as `date` in `list --archived --json`. The output has no `stage`: an archived change is in no stage. An active change has none of the three archive keys.
- `review` and `verify` show how the station ended at the archive. The stamp is not judged again. When the archive took an open ticket of the station, the station is `{ "state": "notPassed" }`. With `--detail` it also has `rounds` when the ticket parses. Otherwise, when the metadata has a stamp, the station is `stamped` with all the keys of the stamp, and with `--detail` also its `scope`. A station with neither record has no key. `notPassed` has the spelling of `reviewOutcome` in `list --archived --json`. An active change never has it.
- The human `show` has the layout of an active change, with the text of the archived documents.
- The same data gives the same result in a local project, in a remote project, and through `host.dispatch`, the `read` of a hook, and `engine.dispatch`. In a remote project, the CLI asks [`GET /archived/{name}`](#archived-change) when `GET /changes/{name}` answers 404 and the name is not a spec. It reads the documents from `GET /archived/{datedName}/artifacts/{path}`. An older Server without that route gives the same not-found message as before.

```json
{
  "name": "add-login",
  "archivedAs": "2026-11-30-add-login",
  "archivedAt": "2026-11-30T10:20:00+08:00",
  "archivedBy": "Demo <demo@example.com>",
  "completedTasks": 5,
  "totalTasks": 5,
  "fields": { "archive-reason": "the code is in another repo" },
  "review": { "state": "stamped", "stampedAt": "2026-11-29", "outstanding": 0, "rounds": 2, "tasksTotal": 5 },
  "verify": { "state": "notPassed" }
}
```

#### <a id="ticket-detail"></a>`speclink review show <change> --json --detail`

`--detail` adds the text of the ticket. A host screen that shows a review or a verification in progress can then read the whole ticket through a verb. `speclink verify show <change> --json --detail` does the same for the verify ticket.

- `--detail` works only with `--json`. `speclink review show <change> --detail` stops with a usage error: a non-zero exit code, a message on stderr that names `--json`, and nothing on stdout. Through `host.dispatch`, the error code is `invalid_argv`.
- The output has `content` beside `change`, `rounds`, and `lastRound`: the text of the ticket, the same text that `speclink review show <change>` prints. The keys are in alphabetical order, so `content` comes after `change`. The other three keys are the same as without `--detail`.
- Without `--detail`, the output of `review show --json` and `verify show --json` is the same as before, byte for byte, and has no `content`. The review and verify skills read this form, so the ticket text does not go into their context.
- When the change has no ticket, or the change does not exist, the command fails as without `--detail`.
- The same ticket gives the same output in a local project, in a remote project, and through `host.dispatch`. In a remote project, the CLI takes `content` from the one response of `GET /changes/{name}/{station}`. An older Server that does not send it gives no `content` key, and the command does not fail.

```json
{
  "change": "add-login",
  "content": "# Review — add-login\n\n## Round 1\n\n**Scope**: src/login.rs\n",
  "lastRound": { "index": 1, "phase": null, "patchHash": null, "rules": null, "scope": ["src/login.rs"], "findings": [] },
  "rounds": [{ "index": 1, "phase": null, "patchHash": null, "rules": null, "scope": ["src/login.rs"], "findings": [] }]
}
```

#### <a id="discussion-promoted-to"></a>`promotedTo` in `discuss list --json`, `discuss show --json`, and `discuss search --json`

Each item of `discuss list --json` (also with `--archived`), the `info` of `discuss show <slug> --json`, and each hit of `discuss search --json` have `promotedTo` when the discussion was promoted to a change or merged into one: the change names, in the order of the `promoted_to` list of the discussion record. A search hit is the list item plus its `matches`, so it has the same `promotedTo` as the list.

- This is a deliberate change of the output. A discussion with no promotion gives the same output as before, byte for byte. The keys are in alphabetical order, so `promotedTo` comes between `path` and `rounds`. The other keys keep their names, their order, and their values.
- The human output of the three verbs does not change.
- The same data gives the same `promotedTo` in a local project, in a remote project, and through `host.dispatch`. In a remote project, the CLI takes it from the discussion data and the search hits that the Server already sends. An older Server that does not send it gives no `promotedTo` key, and the command does not fail.

```json
{ "archived": false, "created": "2026-10-07", "path": "discussions/board-search-bar.md", "promotedTo": ["add-search-bar"], "rounds": 1, "slug": "board-search-bar", "status": "promoted", "topic": "Board search bar" }
```

#### <a id="discussion-modified-at"></a>`modifiedAt` and `createdById` in `discuss list --json`, `discuss show --json`, and `discuss search --json`

Each item of `discuss list --json` (also with `--archived`), the `info` of `discuss show <slug> --json`, and each hit of `discuss search --json` get two optional keys:

| Field | It appears when | Content |
| --- | --- | --- |
| `modifiedAt` | The store can tell when the record was modified | The time of the last modification of the discussion record, as an RFC 3339 UTC time in whole seconds: the same format as the change `modifiedAt` of `list --json` |
| `createdById` | The discussion record recorded the creator's identifier | As recorded. `discuss new` through the host kit records the caller's identifier; a discussion created by the local CLI has none. |

- This is a deliberate change of the output: a local project and a store port can both tell the time, so each item gets `modifiedAt`. `created` does not change, and the human output does not change.
- Like the change `modifiedAt`, it is only a hint. In a local project, the value comes from the file time, and a checkout or a copy also changes it. For a document imported from somewhere else, the time is the time of the import. Use it only to estimate how long a discussion was idle.
- Each person who can read the project can see `createdById`, so a host must not use a secret value as the identifier.
- A search hit is the list item plus its `matches`, so it has the same two keys as the list.
- In a remote project, the CLI takes them from the discussion data and the search hits that the Server already sends. It sends no other request. An older Server that does not send them gives no such keys, and the command does not fail.

```json
{ "archived": false, "created": "2026-11-20", "createdBy": "Ann", "createdById": "u_1", "modifiedAt": "2026-11-25T14:50:00Z", "path": "discussions/auth-flow.md", "rounds": 2, "slug": "auth-flow", "status": "open", "topic": "Sign-in flow" }
```

### <a id="task-line-shape"></a>The shape of a task line

The `tasks` field of `show --json` is the full text of tasks.md. A program that draws its own task page cuts each task line into a number, a title, a body, and a verification with the rules in this section. The task rows of Speclink Desktop and of the web console use the same rules.

Cut a task line in this order:

1. Remove the checkbox at the start of the line. It can have an indent before it, it is `- [ ] `, `- [x] `, or `- [X] `, and exactly one space follows the bracket. Then remove the manual task marker `[M] ` and the `[P] ` that older versions left (in any order, at most one of each). `[P]` has no meaning; it only comes off.
2. Remove the stable ID comment at the end of the line (`<!-- speclink-task:… -->`).
3. The number at the start is digits, with one dot between groups of digits (for example `1`, `1.2`, or `1.2.3`), and white space after it. A form that ends with a dot, such as `1.2.`, is not a number, and all of the text goes through the steps below.
4. There are three verification markers: `驗證：`, `検証：`, and `Verify: ` (a capital V, a half-width colon, and one space). In this order, take the first marker that is in the text, and cut at the first place where it occurs: the text before it is the front part, and the text after it is the verification. When none of the three is in the text, there is no verification. Older versions know only `驗證：`, so it comes first, and a task that cut before cuts the same way.
5. When the front part has a full-width colon `：`, cut it into the title and the body at the first full-width colon. Only when it has no full-width colon, cut it at the first half-width colon that one space follows (`: `). When it has neither, all of it is the title and there is no body.
6. `Verify: ` and `: ` are not markers when they are in inline code (between a pair of backticks). The full-width markers do not look at inline code.
7. Remove a `（design D1、D3）` or `(design D1, D3)` parenthesis at the end of the title. From the part of the parenthesis up to the first `；` or `;`, take the `D` numbers; the other parts go to the start of the body. Desktop draws the D numbers as tags that you can click.

The cut looks only at which marker is in the text, not at the `locale` of the project, so one task list can mix the three languages.

| Task line | Number | Title | Body | Verification |
| --- | --- | --- | --- | --- |
| `- [ ] 1.1 匯出 CSV：export --csv 寫出含標題列的檔案。驗證：cargo test -p demo export_csv` | `1.1` | 匯出 CSV | export --csv 寫出含標題列的檔案。 | cargo test -p demo export_csv |
| `- [ ] 1.2 CSV エクスポート：ヘッダー行つきのファイルを書き出す。検証：cargo test -p demo export_csv` | `1.2` | CSV エクスポート | ヘッダー行つきのファイルを書き出す。 | cargo test -p demo export_csv |
| `- [ ] 1.3 Export CSV: the command writes a file with a header row. Verify: cargo test -p demo export_csv` | `1.3` | Export CSV | the command writes a file with a header row. | cargo test -p demo export_csv |
| `- [x] [M] 3.1 Board check: open the board by hand. Verify: each card shows its date <!-- speclink-task:tsk_01EXAMPLE -->` | `3.1` | Board check | open the board by hand. | each card shows its date |
| `- [ ] 2.1 確認輸出為 status: ok：補上欄位` | `2.1` | 確認輸出為 status: ok | 補上欄位 | (none) |
| ``- [ ] 2.2 Handle `a: b` keys`` | `2.2` | Handle `a: b` keys | (none) | (none) |
| `- [ ] 2.3 Run the whole suite` | `2.3` | Run the whole suite | (none) | (none) |
| `- [ ] 2.4 說明「Verify: 」標記：補測試。驗證：npm test` | `2.4` | 說明「Verify: 」標記 | 補測試。 | npm test |
| `- [ ] 2.5 補日文標記：處理「検証：」。驗證：npm test` | `2.5` | 補日文標記 | 處理「検証：」。 | npm test |

The fourth row is a manual task: the checkbox, `[M]`, and the stable ID comment come off first. In the fifth row, the front part has a full-width colon, so the cut is not at the half-width colon of `status: ok`. In the sixth row, the half-width colon is in inline code, so there is no cut. The eighth and ninth rows have `驗證：`, so the cut is not at the `Verify: ` or the `検証：` in the plain text.

This shape is advice that the tasks instruction gives to the writer: the `instruction` of `speclink instructions tasks` asks the agent to write a short title, a separator, the behavior, and the verification last, with the markers of the project `locale`. `validate` and `analyze` do not check whether a task has this shape, so a task that exists already may not have it. A task that does not cut is all title.

## <a id="request-rules"></a>Shared request rules

### URL

The API of each project lives under this URL:

```text
https://<server>/api/speclink/v1/projects/<project-key>
```

All paths in the endpoint tables below follow this URL. The CLI keeps this URL in `remote.url` in `.speclink.yaml`. `speclink link <url>` writes it.

### Headers on every request

| Header | Value | When it is missing or wrong |
| --- | --- | --- |
| `Authorization` | `Bearer <credential>` | 401 `permission_denied` |
| `X-Speclink-Api-Version` | `1` | 409 `refused` (incompatible version) |
| `X-Speclink-Repo` | The repo key | Optional when the project has one repo. With several repos, a missing header gives 409 `refused`, and the message gives the two ways to name a repo (this header, or `remote.repo` in `.speclink.yaml`). An unregistered repo gives 404 `not_found`. The `/whoami` of a project is the exception: it does not read this header and always lists all repos of the project. |
| `Content-Type` | `application/json` (when a body is sent) | 415 with a plain-text body |

The Server decides which credentials it accepts. The demonstration server accepts two kinds. One is an access key (PAT) that starts with `spk_pat_`; you make it on the account page of the server. The other is the device login credential from `speclink auth login`; it starts with `spk_at_`. A valid credential of a user who is not a project member gives 403. A host that embeds the engine verifies the credential itself and gives the identity to the entry point. When it cannot verify an identity, it passes an empty value, and the entry point answers 401. When the host declares browser login, the credential is the access token from its login service.

### Roles

On the demonstration server, a project member has the `reader` role or the `editor` role. A reader can only read. Every write endpoint (an endpoint whose method is not GET) needs `editor`. A reader gets 403 `permission_denied` with the `message` `your role in project '<key>' is reader; this action needs the editor role`, and the Server writes nothing. There are three exceptions:

- `POST /context` and `POST /skills` send their query with POST, but they only read data, so a reader can call them.
- `GET /export` gives out all documents of the scope in one response, so it needs `editor`.

A host that embeds the engine does not have these two role names. Its scope function says, for each repo, whether the caller can write, and the entry point applies that answer. In the endpoint tables below, the minimum role `editor` means that the caller must be able to write.

### Handshake

Call `GET /binding` first. It tells you who you are, which project and repo you use, the Server version, and the capabilities of your role:

```json
{
  "actor": { "id": "usr_…", "name": "Demo" },
  "project": { "id": "prj_acme", "key": "acme", "name": "acme" },
  "repo": { "id": "repo_backend", "key": "backend", "name": "backend" },
  "apiVersion": "1",
  "engineVersion": "0.25.0",
  "capabilities": {
    "contextSnapshots": true,
    "policyWrite": true,
    "validate": true,
    "analyze": true,
    "deleteChange": true,
    "moveTask": true,
    "authentication": [],
    "events": {
      "transports": [{ "type": "sse", "url": "/events", "resume": true }],
      "polling": { "url": "/sync-state", "etag": true }
    },
    "skills": { "version": "v1.76.0" },
    "fields": true,
    "archiveFlags": true,
    "stampCarry": true
  }
}
```

- If `apiVersion` is not the version that you sent, stop. Do not call other endpoints.
- `policyWrite`, `deleteChange`, and `moveTask` are `true` only for editors. `validate` and `analyze` are `true` for all roles.
- `events.transports` lists the push streams of the Server. The example above is the response of the demonstration server. A host that has no stream of its own sends an empty array. The client then polls `GET /sync-state`, which `polling` names.
- `skills.version` is the version of the skills that the Server provides. `POST /skills` gives the skills. `fields` is `true` when the Server stores free fields. `archiveFlags` is `true` when the archive endpoint knows `skipSpecs`, `noValidate`, and `markTasksComplete`. `stampCarry` is `true` when the Server has the two endpoints that carry stamps over (`/changes/{name}/stamps`). An older Server does not send these four keys. A Server without `archiveFlags` ignores those three parameters and does a plain archive: it changes the canonical specs even with `skipSpecs=true`. A client must look at this key before it uses them.
- `capabilities` is only a hint for disabling buttons in a UI. The Server checks permissions on each request.

### ETag and write preconditions

An ETag is an HTTP response header that tells you whether data changed.

- Most success responses carry `ETag`. Its value is the project revision, for example `"16"`. Each write in the project makes it larger. `GET /binding` and `GET /events` do not send it.
- To check for changes, call `GET /sync-state` with `If-None-Match: <ETag>`. It answers 304 when nothing changed. `POST /context` also accepts `If-None-Match`.
- Only three endpoints need a version before a write, and each one takes it differently:

| Endpoint | Where the version goes | Where the version comes from |
| --- | --- | --- |
| `PUT /changes/{name}/artifacts/{artifact}` | `If-Match: <number>`, without quotes | `version` in the `GET` response of the same artifact. `0` means "create only". |
| `PUT /board-order` | `If-Match: <ETag>`, quotes optional | The `ETag` of any response, for example `GET /board-order` |
| `PUT /config` | `expectedRevision` in the body | `revision` in the `GET /config` response |

A stale version gives 409 `revision_conflict`, and the Server writes nothing. The first two endpoints give 400 `invalid_argument` when `If-Match` is missing. Other write endpoints do not check versions.

## <a id="repo-ownership"></a>Repo ownership of changes

Each change belongs to exactly one repo. Split a requirement that touches two repos into several changes.

- When remote mode creates a change (`POST /changes`), the change belongs to the repo in `X-Speclink-Repo`. In a project with one repo, the Server uses that repo. The `repo` field of the response shows the owner.
- The change list (`GET /changes`) shows only the changes of the request's repo. Changes of other repos do not appear.
- If a requirement changes two repos (for example backend and frontend), make two changes. Make each one in its own repo. The contract has no change that spans repos.
- Discussions, canonical specs, archives, the workflow config, and the board order are also stored per repo.
- The CLI takes the repo name from `remote.repo` in `.speclink.yaml`. Set it with `speclink link <url> --repo <name>`.

## <a id="errors"></a>Error envelope and error codes

Every non-2xx response has the same JSON shape, the error envelope:

```json
{ "status": 409, "reason": "refused", "message": "change 'add-login' has started work (started_at set or tasks checked) — discard refuses to delete it; pass --force to discard anyway" }
```

- Programs use `reason`. People read `message`, which is the same line that the local CLI prints.
- `reason` has only the eight values in the table below. Treat an unknown value as a general error and show `message`.
- When `DELETE /changes/{name}/in-progress` refuses, the envelope also has `checkedTasks` and `touchedFiles`.
- Exception: a malformed request body gives a plain-text response, not an envelope. For example, a missing `Content-Type: application/json` gives 415, and a missing required field gives 422.

| `reason` | HTTP | When it occurs |
| --- | --- | --- |
| `permission_denied` | 401 | The credential is missing, invalid, expired, or revoked, or the account is suspended. |
| `permission_denied` | 403 | The account is not a project member, or a reader calls a write endpoint. |
| `not_found` | 404 | The project or repo is not registered, or the change, discussion, artifact, spec, or capability does not exist. |
| `invalid_argument` | 400 | A value is wrong: a bad slug, a missing `If-Match`, a non-numeric `If-Match`, an unknown artifact, or an empty search query. Or the written content has a bad format: a `tasks.md` with no `- [ ]` checkbox, a proposal without `## Why`, `## Problem`, or `## Summary`, a design without `## Context`, a delta spec without an operation section, or a review or verify round without a `**Scope**:` line, with a `**Phase**:` that does not fit the ticket state, or with a bad applied-rules record (`**Rules**:` or `**Rule**:` lines in a bad format, or in a round that is not a discovery round). |
| `invalid_config` | 422 | The change metadata is corrupt, or the Server cannot parse the workflow config. |
| `refused` | 409 | A precondition fails: API version mismatch, no repo in a multi-repo project, `force` needed, task number out of range, change claimed by someone else, dependency cycle, import into a non-empty target, or an import bundle with an unknown format version. |
| `refused` | 413 | The request body is larger than the size limit (the host sets the import limit; the default is 32 MiB), or the board-order content is larger than 1 MiB. |
| `revision_conflict` | 409 | The version that you sent with a write is stale (see [Shared request rules](#request-rules)). |
| `unavailable` | 503 | The store is temporarily unavailable, or the repo changes all the time during an export. |
| `internal` | 500 | All other failures. |

## <a id="endpoints"></a>Endpoint reference

All paths follow the [project URL](#request-rules). `{name}` is a change name, and `{slug}` is a discussion slug. `{artifact}` is `proposal`, `design`, `tasks`, or `specs/<capability>`. "Minimum role" `reader` means that all members can call the endpoint.

The routes below are in the HTTP entry point of the host kit, except where a row says something different. A host that embeds the engine and the demonstration server both have them.

In a host that embeds the engine, each route that reads or writes the documents of the scope asks the host's before-command hook first. This includes the reads that run no engine command: `GET /config`, `GET /board-order`, `GET /specs/{capability}/document`, `GET /search`, `GET /archived` and its two sub-routes, `POST /context`, `GET /changes/{name}/drift`, and `GET /changes/{name}/stamps`. When the hook refuses, the answer is 409 `refused` with the host's reason. The demonstration server has no hook. For the command names that the hook gets, see [Serve the CLI and Speclink Desktop](sdk-node.md#http-entry) in the Node SDK.

### Connection and sync

| Method | Path | Minimum role | Purpose |
| --- | --- | --- | --- |
| GET | `/binding` | reader | Handshake: identity, project, repo, versions, and capabilities |
| GET | `/whoami` | reader | The current user and all repos of the project. It needs no `X-Speclink-Repo`, and its response has no ETag |
| GET | `/sync-state` | reader | Only the `ETag`. With a matching `If-None-Match`, it answers 304. |
| GET | `/events` | reader | SSE event stream. See [Event stream](#events) below. This route belongs to the demonstration server. It is not in the entry point of the host kit. |
| POST | `/context` | reader | One consistent snapshot of the documents. The body can set `change` to narrow it. |
| POST | `/skills` | reader | Get the skill files of this project (`speclink update` uses it in a remote project) |

### Changes

| Method | Path | Minimum role | Purpose |
| --- | --- | --- | --- |
| GET | `/changes` | reader | List the changes of this repo (`speclink list`) |
| POST | `/changes` | editor | Create a change (`speclink new change`) |
| GET | `/changes/{name}` | reader | Status and metadata of one change (`speclink status`, `show`) |
| DELETE | `/changes/{name}?force=<bool>` | editor | Discard a change (`speclink discard`) |
| GET | `/changes/{name}/drift` | reader | Drift data from the spec side (`speclink drift`) |
| GET | `/changes/{name}/validate` | reader | Validate one change (`speclink validate`) |
| GET | `/changes/{name}/analyze` | reader | Cross-artifact analysis report (`speclink analyze`) |
| GET | `/changes/{name}/instructions/{kind}` | reader | Artifact instructions. `{kind}` is `proposal`, `design`, `specs`, or `tasks`; `apply` gives the implementation progress (`speclink instructions`). |
| GET | `/changes/{name}/artifacts/{artifact}` | reader | Read an artifact and its `version` (`speclink artifact cat`) |
| PUT | `/changes/{name}/artifacts/{artifact}` | editor | Write an artifact. It needs `If-Match`. |
| GET | `/changes/{name}/evidence` | reader | Completion evidence: the files that `task done` records for each task (`speclink evidence show`). `{name}` can also be the name of an archived change. |
| POST | `/changes/{name}/in-progress` | editor | Mark the change as started (`speclink in-progress add`) |
| DELETE | `/changes/{name}/in-progress` | editor | Remove the start marker (`speclink in-progress remove`) |
| POST | `/changes/{name}/claim` | editor | Claim the change (`speclink claim`) |
| DELETE | `/changes/{name}/claim` | editor | Release the claim (`speclink claim --release`) |
| POST | `/changes/{name}/depends` | editor | Declare or remove prerequisite changes (`speclink change depends`) |
| POST | `/changes/{name}/schema` | editor | Switch the schema of the change (`speclink change schema`) |
| POST | `/changes/{name}/rank` | editor | Put the change before or after another change in the same column (`speclink change rank`) |
| POST | `/changes/{name}/landed` | editor | Report the commit that the code landed on (`speclink change landed`) |
| PUT | `/changes/{name}/fields` | editor | Set and remove free fields of the change (`speclink change field set`, `unset`) |
| POST | `/changes/{name}/archive?carryReview=<bool>&carryVerify=<bool>&skipSpecs=<bool>&noValidate=<bool>&markTasksComplete=<bool>` | editor | Archive (`speclink archive`). All five parameters are optional |

### Tasks

| Method | Path | Minimum role | Purpose |
| --- | --- | --- | --- |
| POST | `/changes/{name}/tasks/{taskId}/done` | editor | Check a task (`speclink task done`). `{taskId}` is a task number or a stable ID that starts with `tsk_`. |
| POST | `/changes/{name}/tasks/{taskId}/undone` | editor | Uncheck a task (`speclink task undone`) |
| POST | `/changes/{name}/tasks/move` | editor | Move a task and renumber the list (drag in the desktop app) |

### Quality gates

`{station}` is `review` or `verify`. Both stations use the same endpoints and payloads.

| Method | Path | Minimum role | Purpose |
| --- | --- | --- | --- |
| GET | `/changes/{name}/{station}` | reader | Read the ticket (`speclink review show`) |
| POST | `/changes/{name}/{station}/rounds` | editor | Add a round (`speclink review add-round`) |
| POST | `/changes/{name}/{station}/stamp` | editor | Stamp (`speclink review stamp`) |
| DELETE | `/changes/{name}/{station}` | editor | Discard the ticket (`speclink review discard`) |
| GET | `/changes/{name}/stamps` | reader | Read what the stamps of both stations cover (`speclink review carry`) |
| POST | `/changes/{name}/stamps/carry` | editor | Carry the stamps over (`speclink review carry`) |

### Discussions

| Method | Path | Minimum role | Purpose |
| --- | --- | --- | --- |
| GET | `/discussions?archived=<bool>` | reader | List discussions. `archived=true` lists the archived ones. |
| POST | `/discussions` | editor | Create a discussion (`speclink discuss new`) |
| GET | `/discussions/search?q=<keywords>` | reader | Search discussions. Separate keywords with spaces (`speclink discuss search`). |
| GET | `/discussions/{slug}` | reader | Read one discussion and its full text (`speclink discuss show`) |
| DELETE | `/discussions/{slug}?force=<bool>` | editor | Delete a discussion (`speclink discuss discard`) |
| PUT | `/discussions/{slug}/context` | editor | Write the Context section (`speclink discuss context`) |
| PUT | `/discussions/{slug}/fields` | editor | Set and remove free fields of the discussion (`speclink discuss field set`, `unset`) |
| POST | `/discussions/{slug}/rounds` | editor | Add a round (`speclink discuss add-round`) |
| POST | `/discussions/{slug}/conclude` | editor | Write the conclusion (`speclink discuss conclude`) |
| POST | `/discussions/{slug}/archive` | editor | Archive the discussion (`speclink discuss archive`) |
| POST | `/discussions/{slug}/restore` | editor | Bring an archived discussion back as a live record (`speclink discuss restore`) |
| POST | `/discussions/{slug}/set-cut` | editor | Write the change names of one cut of the conclusion (`speclink discuss set-cut`) |
| POST | `/discussions/{slug}/promote` | editor | Turn the discussion into a change (`speclink discuss promote`) |
| POST | `/discussions/{slug}/link` | editor | Link an existing change to the discussion (`speclink discuss link`) |
| POST | `/discussions/{slug}/seal` | editor | Mark the discussion as promoted after its content lands (`speclink discuss seal`) |

### Project data

| Method | Path | Minimum role | Purpose |
| --- | --- | --- | --- |
| GET | `/plan` | reader | Execution order of the changes (`speclink plan`) |
| GET | `/plan?strictOverlap=true` | reader | Execution order with strict overlap (`speclink plan --strict-overlap`). The response also has `strictOverlap: true`. |
| GET | `/trace/{capability}` | reader | Provenance chain of one capability (`speclink trace`) |
| GET | `/specs` | reader | List of canonical specs. Each item always has the summary keys of [`list --specs --json --detail`](#list-specs-detail), with the same values. In a host that embeds the engine, the before-command hook gets the command `list` with the params `specs` and `detail` both `true`. |
| GET | `/specs/{capability}/document` | reader | Full text of one canonical spec |
| GET | `/archived` | reader | List of archived changes |
| GET | `/archived/{name}` | reader | The metadata of one archived change (`speclink show` of an archived change). `{name}` is the archived name, or the change's own name for its newest archive. See [the response](#archived-change). |
| GET | `/archived/{datedName}/artifacts/{path}` | reader | One document of an archived change. `{path}` is, for example, `proposal.md`. |
| GET | `/archived/{datedName}/capabilities` | reader | Capability names that the archive changed |
| GET | `/search?q=<text>` | reader | Full-text search of the desktop app (live changes and discussions only) |
| GET | `/language` | reader | Shared vocabulary document (`speclink language show`) |
| PUT | `/language` | editor | Write the full shared vocabulary document (`speclink language replace`) |
| GET | `/config` | reader | Workflow config text and revision (`speclink workflow-config show` and `speclink workflow-config conversation`; for `conversation`, the CLI applies `SPECLINK_CONVERSATION` on its own computer) |
| PUT | `/config` | editor | Write the workflow config (`speclink workflow-config set`) |
| GET | `/board-order` | reader | Board order |
| PUT | `/board-order` | editor | Replace the full board order. It needs `If-Match`. |
| GET | `/export` | editor | Export all documents of this repo as one version 2 bundle (see [Export and import bundles](#bundles)) |
| POST | `/import` | editor | Write one bundle into this repo in one step (the desktop app uses it to move a local project). The target repo must be empty. |

The CLI has no export or import verb at this time. The desktop app and the host's own code use these two routes.

### Endpoints outside the project URL

These endpoints follow `https://<server>` directly. The first three are in the entry point of the host kit:

| Method | Path | Needs | Purpose |
| --- | --- | --- | --- |
| GET | `/api/speclink/v1/auth-methods` | Nothing | The login methods that the Server supports. A client calls it before login, with no credential and no version header. |
| GET | `/api/speclink/v1/whoami` | A credential only | The owner of the credential (use it before you select a project) |
| GET | `/api/speclink/v1/scopes` | A credential only | The projects and repos that this account can see |

The response of `GET /api/speclink/v1/auth-methods`:

```json
{ "methods": ["browser", "device", "token"], "browser": { "issuer": "https://id.example.com", "clientId": "speclink", "scopes": ["openid"] } }
```

- The values of `methods` are `browser` (browser login), `device` (device login), and `token` (access key). A client uses the first one in this fixed order that the Server lists. An unknown value is not an error.
- The `browser` object appears only with browser login. `issuer` is the URL of the login service, and `clientId` is the client ID. `scopes` is optional.
- A host that declares no login methods answers 404. The client then tries device login first, as before, and asks for an access key if that fails. The demonstration server answers `device` and `token`.

The routes below belong to the demonstration server. They are not in the entry point of the host kit:

| Method | Path | Needs | Purpose |
| --- | --- | --- | --- |
| GET | `/healthz` | Nothing | 200 while the process runs |
| GET | `/readyz` | Nothing | 200 when the store can serve, else 503 |
| GET | `/auth/whoami` | A credential only | The owner of the credential. This is the older path; a new client asks `/api/speclink/v1/whoami` first. |

`/auth/device`, `/auth/device/token`, `/auth/refresh`, and `/auth/revoke` are the device login flow of the demonstration server. The device login of `speclink auth login` uses them.

### <a id="events"></a>Event stream

Each commit of a write carries events. The Server decides how it pushes events to clients, and it declares that in `events.transports` of the handshake. The demonstration server has `GET /events`, an SSE stream (Server-Sent Events: the Server pushes events over one long-lived connection). A host that embeds the engine with Node has no ready stream at this time, so its clients poll `GET /sync-state`.

An event only tells you which resource changed. It does not carry the new content, and this is intentional: when you get an event, read the resource again. Then a client always shows what the Server has, and an event that you missed is not lost, because the next read gives the current state.

The `url` of an `sse` transport has one of two forms:

- A path that starts with `/`, such as `/events`. It is relative to the project URL, the same as the `polling` url: `/events` is `{server root}/api/speclink/v1/projects/{project}/events`. The server root is the part of the connection URL before `/api/speclink/v1`. When the Server is below a path prefix, the server root has that prefix.
- A full URL that starts with `http://` or `https://`. It must have the same origin as the Server: the same scheme, host, and port.

Speclink Desktop uses the first `sse` transport. It does not connect to a URL of another origin, and it does not send your credential there. It polls `GET /sync-state` instead, and it shows no error. It also polls when the handshake declares no `sse` transport, for example only `websocket`.

- `invalidate` event: a resource changed. The `data` is, for example, `{"eventId":"42","scope":"change","resourceId":"add-login","revision":42}`. Read the resource again when you get it.
- `reset` event: the Server removed your resume position. Read all data again.
- When you reconnect, send `Last-Event-ID` to get the events that you missed.
- When the stream is idle, the Server sends a comment line as a heartbeat. The demonstration server sends one every 15 seconds by default (`events.heartbeat_secs` in its configuration, which must be less than 45).
- When a client gets no data for 45 seconds, heartbeats included, it treats the connection as broken. It checks `GET /sync-state` for changes that it missed, and it subscribes again. A host that serves its own stream must send a heartbeat more often than every 45 seconds.

The kind of the event decides `scope` and `resourceId`. A host that pushes events itself uses the same table:

| Event kind | `scope` | `resourceId` |
| --- | --- | --- |
| `change-created`, `artifact-created`, `task-completed`, `task-uncompleted`, `task-moved`, `change-claimed`, `change-claim-released`, `change-marked-in-progress`, `change-in-progress-removed`, `change-depends-changed`, `change-schema-changed`, `change-ranked`, `change-fields-changed`, `change-landed`, `change-discarded`, `change-provenance-changed` | `change` | The change name |
| `review-round-added`, `review-stamped`, `review-discarded`, `verify-round-added`, `verify-stamped`, `verify-discarded`, `stamps-carried` | `change` | The change name |
| `change-archived` | `spec` | The change name |
| `discussion-created`, `discussion-context-set`, `discussion-round-added`, `discussion-concluded`, `discussion-promoted`, `discussion-linked`, `discussion-sealed`, `discussion-unlinked`, `discussion-archived`, `discussion-restored`, `discussion-cut-set`, `discussion-fields-changed`, `discussion-discarded` | `discussion` | The discussion slug |
| All others (for example `scope-imported` of an import, `board-order-updated` of a board order write, `language-replaced` of a write of the shared vocabulary document, and `workflow-config-changed` of a workflow-config write) | `unknown` | An empty string |

- The seven events of the review station and the verify station belong to the change: a new round, a stamp, a discarded ticket, and the carry-over of the stamps after a merge. `resourceId` is the change name. A client that reads the change again gets the new station state.
- The payload of `review-stamped` and `verify-stamped` has `change`. It also has `commit` when the stamp recorded a commit, that is, when the stamp request gave `headCommit`. The value is the commit in the change's metadata.
- `stamps-carried` comes from `POST /changes/{name}/stamps/carry` when it wrote new stamps. One request gives one event, also for two stations. Its payload has `change`, `commit`, and `stations` (`review`, `verify`, or both). It is not a new check of the code, so it is not a `review-stamped` or a `verify-stamped`.
- The payload of `change-landed` has `change` and `commit`. It has `branch` only when the report gave a branch.
- The payload of the two free-field events has only the name and the changed keys (`keys`). It has no values.
- `workflow-config-changed` comes from a workflow-config write that wrote the document. A dry run, a write of the same content, and a refused write have no event. Its payload is `{"keys": [...]}`: the keys whose value changed, in the order of the write. The list is empty when only layout or comments changed. The payload has no values. The event belongs to `unknown`, so a client reads all data again.
- The push to a client never carries a payload: no `commit` and no `keys`. Only the host's store and its `afterCommit` hook get them.
- When you get `unknown`, read all data again. An import changes the full scope, so it is in this group on purpose.

#### <a id="multi-event-commits"></a>One commit, several events

One event names one resource. When a commit writes more than one active change or discussion, it carries one event for each of them. The command's own event comes first, and the events for the other resources come after it. An event is only for a write that really happened: when the other resource does not change, it gets no event.

| Verb and case | Events, in this order |
| --- | --- |
| `new change --from-discussion` | `change-created`, then `discussion-promoted` (`slug`, `change`) |
| `archive`, and the source discussions are archived along with the change | `change-archived`, then one `discussion-archived` (`slug`) for each discussion |
| `discuss conclude`, and the same run archives the discussion | `discussion-concluded`, then `discussion-archived` (`slug`) |
| `discard`, and the source discussions are unlinked | `change-discarded`, then one `discussion-unlinked` (`slug`, `change`) for each discussion |
| `discuss conclude` again, and a change that reflected the discussion gets the re-ingest flag | `discussion-concluded`, then one `change-provenance-changed` (`change`) for each change that the run flagged |
| `discuss link`, the first time for that change | `discussion-linked`, then `change-provenance-changed` (`change`) |
| `discuss seal`, and the change's re-ingest flag is cleared | `discussion-sealed`, then `change-provenance-changed` (`change`) |
| `discuss promote` | `discussion-promoted`, then `change-created` (as before) |

- `discussion-unlinked` and `change-provenance-changed` are the two event kinds for these cases. Their payloads have only names: `{"slug", "change"}` and `{"change"}`.
- A second `discuss link` of the same pair, a `discuss seal` with no flag to clear, and a re-conclude where the change already has the flag send only the command's own event.
- The demonstration server pushes one `invalidate` for each event, in the order of the commit. Each one has its own event id, so a resume with `Last-Event-ID` counts events, not commits.

## <a id="payload-examples"></a>Request and response examples

The field shapes below come from real responses of the demonstration server. If the request body column says "None", send `{}` or no body. All other endpoints need a JSON body and `Content-Type: application/json`.

### Changes and tasks

| Endpoint | Request body | Success response |
| --- | --- | --- |
| `POST /changes` | `{"name":"add-login","agent":"claude"}` | `{"name":"add-login","schema":"spec-driven","repo":"backend"}` |
| `DELETE /changes/{name}?force=true` | None | `{"change":"add-search-bar","unlinkedDiscussions":[{"slug":"board-search-bar","status":"concluded"}]}` |
| `POST /changes/{name}/claim` | None | `{"claimedBy":"Demo <demo@example.com>"}` |
| `DELETE /changes/{name}/claim` | None | `{"released":true,"previousHolder":"Demo <demo@example.com>"}`; `{"released":false}` when the change had no claim |
| `POST /changes/{name}/depends` | `{"on":["add-login"],"remove":false}` | `{"change":"add-logout","dependsOn":["add-login"]}` |
| `POST /changes/{name}/schema` | `{"schema":"no-spec-change"}` | `{"change":"tidy","schema":"no-spec-change","previous":"spec-driven","changed":true,"verifyStampCleared":false}` |
| `POST /changes/{name}/rank` | `{"anchor":"add-login","position":"before"}` | `{"change":"add-logout","anchor":"add-login","position":"before"}` |
| `POST /changes/{name}/landed` | `{"commit":"0123456789ab","branch":"speclink/add-login"}` | `{"change":"add-login","commit":"0123456789ab","branch":"speclink/add-login"}` |
| `PUT /changes/{name}/fields` | `{"set":{"ticket":"PROJ-1"},"unset":["source"]}` | `{"fields":{"ticket":"PROJ-1"},"changed":["source","ticket"]}` |
| `POST /changes/{name}/in-progress` | None, or `{"branch":"speclink/add-login"}` | `{}` |
| `DELETE /changes/{name}/in-progress` | None | `{"removed":true}`; `{"removed":false}` when the change was not started |
| `POST /changes/{name}/archive` | None | `{"specs":[],"datedName":"2026-10-07-fix-typo","snapshotCreated":false,"archivedDiscussions":[],"evidenceRecorded":false}` |
| `POST /changes/{name}/tasks/{taskId}/done` | `{"touchedFiles":["src/login.rs"],"headCommit":"0123…"}` | `{"taskDesc":"1.1 Add the login form","alreadyDone":false}` |
| `POST /changes/{name}/tasks/{taskId}/undone` | None | `{"taskDesc":"1.1 Add the login form","alreadyUndone":false}` |
| `POST /changes/{name}/tasks/move` | `{"from":2,"to":1}` | `{"change":"add-login","description":"1.1 Add the session check"}` |

Notes:

- `POST /changes` has these optional fields: `schema`, `description`, `agent`, `fromDiscussion` (the source discussion slug), `last`, and `fields`. With `fromDiscussion`, `last` marks the final change that the conclusion plans. `fields` holds the free fields that the change starts with; they go into the same write as the creation.
- `force` on `DELETE /changes/{name}` is `false` by default. If the change has a start marker or a checked task, the Server needs `force=true`. Without it, the Server answers 409 `refused` and deletes nothing. Corrupt metadata gives 422 `invalid_config`, also with `force=true`. `unlinkedDiscussions` lists the source discussions that the Server unlinked, with their new status.
- `POST /changes/{name}/claim`: a repeat claim by the same person succeeds and writes nothing. If another person holds the claim, the Server answers 409 `refused`. The `message` names the current holder.
- `DELETE /changes/{name}/claim`: any editor can release the claim, also a person who is not the holder. A host that wants a stricter rule refuses the command `claim-release` in its hook; the Server then answers 409 `refused` with the reason of the host. `previousHolder` is the name of the holder before the release. It appears only when the claim named a holder. A change with no claim gives 200 with `released` set to `false`, and the Server writes nothing. An unknown change gives 404. A Server from before this endpoint also gives 404; the CLI then says that the Server does not support `claim --release` and that you must update the Server.
- `POST /changes/{name}/depends`: `on` is required, and `remove` is `false` by default. The Server answers 409 `refused` for a self-dependency, a missing or archived target, or a dependency cycle.
- `POST /changes/{name}/schema`: the Server resolves built-in schemas only. It answers 409 `refused` for an unknown schema, for a switch to a schema without specs while the change has delta specs, and for an open verify ticket. The same schema gives 200 with `changed` set to `false`, and the Server writes nothing. `verifyStampCleared` is `true` when the switch removed the verify stamp.
- `POST /changes/{name}/rank`: `anchor` is another change in the same column. `position` is `before` or `after`; any other value gives 400 `invalid_argument`. With the optional `force` set to `true`, the Server also moves a change that someone already ordered by hand.
- `POST /changes/{name}/landed`: `commit` is required, and `branch` is optional. The Server checks only the shape of the two values. It does not check that the commit exists. The response has `branch` only when the request has it.
- `PUT /changes/{name}/fields`: `set` holds the fields to set, and `unset` holds the keys to remove. One of the two must not be empty, or the Server answers 400. In the response, `fields` holds all fields after the write, and `changed` holds the keys that this write changed. When nothing changed, the Server writes nothing and the `ETag` stays the same. `PUT /discussions/{slug}/fields` uses the same request and response.
- `POST /changes/{name}/in-progress`: a repeat call, or an unknown change name, also gives 200 `{}`. The Server writes nothing. The body can have `branch`, the current branch of the checkout, and the Server records it.
- `DELETE /changes/{name}/in-progress`: checked tasks or recorded files give 409 `refused`. The envelope then also has `"checkedTasks":1,"touchedFiles":["src/login.rs"]`.
- `POST /changes/{name}/archive`: each `specs` item has `capability` and four requirement counts: `added`, `modified`, `removed`, and `renamed`. `carryReview=true` and `carryVerify=true` archive the change with an open ticket of that station. The ticket moves into the archive with the change. The other three parameters do the same as the CLI flags of the same name. `skipSpecs=true` does not merge the delta specs, so the canonical specs do not change. `noValidate=true` skips the structure check, but not the merge check. `markTasksComplete=true` checks all tasks first and then archives. All five parameters are optional, and a missing one is `false`. A value other than `true` or `false` gets 400 `invalid_argument`. When the archive is refused, the Server writes nothing and checks no task. The Server has no code, so it checks a stamp against the tasks only. A client with a checkout compares the files first: see [stamps in a remote archive](#remote-archive-stamps).
- An archive gets 409 `refused` when the structure check fails, when a delta spec has no operation, or when a change with the same name was already archived on that day. The `message` is the engine's text.
- Each person who can write can use `skipSpecs`, `noValidate`, and `markTasksComplete` to skip the archive checks. To limit this, a host looks at the `archive` params `skipSpecs`, `noValidate`, and `markTasksComplete` in its [before-command hook](sdk-node.md#four-steps) and refuses when a value is `true`. The demonstration server has no hook, so all editors can use them.
- `tasks/{taskId}/done`: `touchedFiles` lists the files of the task. `headCommit` is the commit that you saw them on. Both are optional, but send at least `{}`. A task that is already checked gives 200 with `alreadyDone` set to `true`.
- `tasks/move`: `from` and `to` are task numbers that start at 1. The optional `before` puts the task before the target when `true`, and after it when `false`. Without `before`, the move direction decides. A number out of range gives 409 `refused`.

### Write an artifact

First, read the artifact to get its `version`:

```text
GET /changes/add-login/artifacts/tasks
→ {"artifact":"tasks","content":"## 1. Login\n\n- [ ] 1.1 Add the login form <!-- speclink-task:tsk_01M4… -->\n…","version":2}
```

Then write it back with that `version`:

```text
PUT /changes/add-login/artifacts/tasks
If-Match: 2
{"content":"## 1. Login\n\n- [ ] 1.1 Add the login form\n…"}
→ {"artifact":"tasks","version":<new version>}
```

- To create an artifact that does not exist yet, use `If-Match: 0`.
- When you write `specs/<capability>`, the body can have the optional boolean `newCapability`, for example `{"content":"…","newCapability":false}`. `false` says that this is not a new capability. When the name is not in the canonical specs and the change does not have this delta spec yet, the Server answers 409 `refused`, lists similar existing names in `message`, and writes nothing. `true` says that the capability is new. Without the field, the Server does not check the name. The CLI always sends the field with `new artifact spec`, and its value says whether you gave `--new`. A value that is not a boolean (`null` included) gets 400 `invalid_argument`. The other artifacts ignore the field.
- When you write `tasks.md`, the Server adds a stable ID comment (`<!-- speclink-task:tsk_… -->`) to the end of each task line.

### Quality gates

| Endpoint | Request body | Success response |
| --- | --- | --- |
| `POST /changes/{name}/review/rounds` | `{"content":"<Markdown of one ticket round>"}` | `{"round":1}` |
| `POST /changes/{name}/review/stamp` | `{"accept":false,"agent":"claude-code","scope":[{"path":"src/login.rs","hash":"<64 characters>"}],"missing":[]}` | `{"change":"add-login"}` |
| `DELETE /changes/{name}/review` | None | `{"change":"add-login"}` |
| `GET /changes/{name}/stamps` | None | `{"change":"add-login","stations":[{"station":"review","scope":[{"path":"src/login.rs","hash":"<64 characters>"}],"ticket":{"rounds":1,"paths":["src/login.rs"]}}]}` |
| `POST /changes/{name}/stamps/carry` | `{"headCommit":"<commit>","stations":[{"station":"review","ticketRounds":1,"files":[{"path":"src/login.rs","status":"rechecked","hash":"<64 characters>","recorded":"<64 characters>"}]}]}` | `{"change":"add-login","state":"carried"}` |

- A round uses the same format as the stdin of `speclink review add-round`. It must have a `**Scope**:` line.
- `GET /changes/{name}/stamps` lists only the stations with a stamp, review first. It gives the stamp also when the station has an open ticket. `ticket` is the open ticket: the number of its rounds, and the files that its rounds cover. Without an open ticket, the key is absent. The Server answers 404 `not_found` for an unknown change. It answers 409 `refused` when no station has a stamp, a code task is open, the number of tasks is not the same as at the stamp, or the last round of the ticket has a must-fix finding.
- `POST /changes/{name}/stamps/carry` sends the result of the comparison in your checkout, for every station with a stamp and every file:
  - `headCommit` is the commit at which you compared the files.
  - `status` is `unchanged`, `rechecked`, `sameEdit`, or `changed`, as in [`review carry`](#review-carry). `hash` is the fingerprint of the file now, and it is absent when the file is gone. `recorded` is the fingerprint that you read in the stamp, and it is absent when the stamp does not cover the file. `ticketRounds` is the number of rounds that you read, and it is absent when there was no open ticket.
  - In the response, `state` is `carried`, `unchanged`, or `needsRecheck`. Only `carried` writes. One commit updates both stamps and removes the tickets.
  - The Server compares `recorded`, `ticketRounds`, the list of stations, and the list of files with what it has now. When they are different, somebody changed the stamps or the tickets after you read them. It answers 409 `refused` and writes nothing. Read again, and compare again. The files must be the ones that the stamp and the open ticket cover. A file that they do not cover is accepted only with the status `changed`.
  - It answers 400 `invalid_argument` for a wrong request: a commit or a fingerprint that is not one, a `station` or a `status` that it does not know, a station or a file that is there twice, a `status` that the two fingerprints contradict, or a `rechecked` file that the open ticket does not cover.
  - The Server has no code, so it does not check that the comparison is true. An editor who sends false results can also stamp without a check.
- `GET /changes/{name}/review` gives `change`, `rounds`, `lastRound`, and `content` (the ticket text). Each round has `index`, `phase`, `patchHash`, `rules`, `scope`, and `findings`. Each finding has `severity`, `path`, and `text`. `rules` is null, or an object with `baseline` (`extend` or `replace`) and the lists `critical`, `warning`, and `suggestion`; only a discovery round that recorded its applied rules has the object.
- The `scope` of a stamp holds content fingerprints from your working tree. It covers the files that the Scope lines of the ticket list. `hash` is the SHA-256 of the file content in lowercase hex. For UTF-8 text files, change CRLF to LF before you hash.
- Put files that no longer exist in your working tree into `missing`. `scope` plus `missing` must be exactly the files that the ticket lists. The Server does not hash files again; it only compares the file sets.
- All code tasks of the change must be done before a stamp. `accept: true` stamps even with must-fix findings (CRITICAL or WARNING) in the last round.
- The stamp body can have the optional `headCommit`: the current commit of your checkout. The Server checks only its shape and records it on the stamp. It then appears as `review.commit` (or `verify.commit`) in the change responses. Send it only when that commit has the content that you stamp: each file of `scope` has the same content on it, and no file of `missing` is on it. The `speclink` CLI sends it only in that case. The Server records `missing` on the stamp too, and its engine counts the must-fix findings that the last round still has (`outstanding`).

### Discussions

| Endpoint | Request body | Success response |
| --- | --- | --- |
| `POST /discussions` | `{"topic":"看板搜尋列","slug":"board-search-bar"}` | `{"slug":"board-search-bar","topic":"看板搜尋列","path":"discussions/board-search-bar.md"}` |
| `PUT /discussions/{slug}/context` | `{"content":"…"}` | `{}` |
| `POST /discussions/{slug}/rounds` | `{"mode":"interview","content":"…"}` | `{"round":1}` |
| `POST /discussions/{slug}/conclude` | `{"content":"…","hold":true}` | `{"restaleFlagged":[],"held":true}` |
| `POST /discussions/{slug}/promote` | `{"name":"add-search-bar"}` | `{"change":"add-search-bar"}` |
| `POST /discussions/{slug}/link` | `{"change":"add-auth"}` | `{"slug":"auth-scope","change":"add-auth"}` |
| `POST /discussions/{slug}/seal` | `{"change":"add-auth"}` | `{"slug":"auth-scope","change":"add-auth"}` |
| `POST /discussions/{slug}/archive` | None | `{"archivedTo":"discussions/archive/<file name>"}` |
| `POST /discussions/{slug}/restore` | None | `{"slug":"board-search-bar","restoredFrom":"2026-11-10-board-search-bar.md"}` |
| `POST /discussions/{slug}/set-cut` | `{"cut":"cut 3","changes":["b","c"]}` | `{"slug":"talk-a","cut":"cut 3","changes":["b","c"],"previousChanges":["name-a"],"unpromoted":["c"],"changed":true}` |
| `DELETE /discussions/{slug}?force=true` | None | `{"slug":"board-search-bar"}` |

- `POST /discussions`: `slug` is optional; without it, the Server makes one from `topic`. A slug uses lowercase letters and digits with single hyphens. A bad slug gives 400 `invalid_argument`. The optional `kind` accepts only `improve` today. The optional `fields` holds the free fields that the discussion starts with.
- `conclude`: `hold: true` keeps the record live after the conclusion, because it still owes a change. `restaleFlagged` lists the changes that a new conclusion sends back for a refresh. `autoArchived: true` appears only when the conclusion also archives the record.
- `promote`: `name` is optional. The optional `fields` holds the free fields that the new change starts with. `promote` and `seal` accept an optional `last: true`. It marks the final change that the conclusion plans, and it clears the hold flag of the record.
- `seal`: first link the change to the discussion with `link`. Without the link, the Server answers 409 `refused`.
- `POST /discussions/{slug}/restore`: brings back the newest archived record of the slug, with its content unchanged. `restoredFrom` is the file name that the record had in the archive. When the slug has a live record, the Server answers 409 `refused`. When the slug has no archived record, the Server answers 404 `not_found`.
- `POST /discussions/{slug}/set-cut`: `cut` is the cut number, and `changes` has one or more names. The response has the same six keys as `speclink discuss set-cut --json`. An empty `changes` or a name that is not kebab-case gives 400 `invalid_argument`. When the discussion does not exist or the conclusion has no cut with that number, the Server answers 404 `not_found`. When the discussion is archived, two cuts have that number, or the line of the cut cannot be changed in place, the Server answers 409 `refused`. When the names are the same as in the bold, the Server answers 200 with `changed: false`, writes nothing, and sends no event. After a write, `GET /discussions/{slug}` gives the new names in `content` and `cuts`.
- `DELETE /discussions/{slug}`: `force` is `false` by default. A discussion with rounds needs `force=true`; without it, the Server answers 409 `refused`. The Server does not delete an archived discussion; it also answers 409 `refused`.

### Project data

| Endpoint | Request body | Success response |
| --- | --- | --- |
| `PUT /language` | `{"content":"# Language\n"}` | `{"created":true}` |
| `PUT /config` | `{"content":"schema: spec-driven\n","expectedRevision":16}` | `{"revision":17}` |
| `PUT /board-order` (with `If-Match: "16"`) | `{"content":"{\"changes\":{\"add-logout\":\"a\"}}"}` | `{"revision":17}` |

- `PUT /language` takes the full shared vocabulary document and replaces the stored one. `created` tells if this call created a document that did not exist. When `content` is empty or has only whitespace, the Server answers 400 `invalid_argument`, and the document does not change. Write access is sufficient: the endpoint does not need the permission to change workflow policy.
- `PUT /config` takes the full config document. The Server parses it first and answers 422 `invalid_config` when it cannot. It also answers 422 `invalid_config` when `locale`, `spec_locale`, or `conversation` has a value outside its set (for example `conversation: casual`), before it compares the revision.
- `POST /context` can take `change` in the body to get only the documents of that change. Send `{}` to get all documents. The response has `snapshotId`, `digest`, and `documents`. Each document has `path`, `content`, `revision`, and `digest`. The CLI uses it to mirror the documents of the Server into the read-only local folder `.speclink/context/`.
- The board-order `content` is JSON text in the form `{"changes":{"<change>":"<rank key>"},"discussions":{…}}`. `PUT /board-order` stores the content as it is. `GET /plan` and `POST /changes/{name}/rank` read it, and they treat an unreadable section as "no order". When `rank` writes it back, it keeps only the rank keys of active changes, and it returns the discussions section unchanged.

The response of `GET /changes/{name}/validate`:

```json
{ "change": "add-login", "valid": true, "errors": [], "warnings": ["No delta specs found"] }
```

The endpoint validates one change per call. To validate several changes, call `GET /changes` and then call this endpoint for each change. `validate --all` in the CLI does the same.

The response of `GET /plan`:

```json
{
  "waves": [{ "index": 1, "changes": ["add-login"] }, { "index": 2, "changes": ["add-logout"] }],
  "changes": [
    { "name": "add-login", "wave": 1, "stage": "in-progress", "dependsOn": [], "overlaps": [], "blockedBy": [], "ready": true, "requirementOverlap": [], "archiveAfter": [] },
    { "name": "add-logout", "wave": 2, "stage": "proposed", "dependsOn": ["add-login"], "overlaps": [], "blockedBy": ["add-login"], "ready": false, "requirementOverlap": [], "archiveAfter": [] }
  ],
  "next": null,
  "skipped": []
}
```

A dependency cycle gives 409 `refused`. The `message` is, for example, `dependency cycle: add-login -> add-logout -> add-login`.

`GET /plan?strictOverlap=true` gives the same shape, plus `"strictOverlap": true`. Only the strict-overlap plan has this mark. An older Server does not know the query parameter. It answers the plain plan without the mark. A client that gets no mark must treat the answer as "this Server does not support it", not as the strict-overlap plan.

The response of `GET /trace/{capability}` is the same as `speclink trace --json`:

```json
{
  "capability": "csv-export",
  "requirements": [{ "name": "Export report as CSV", "source": "add-csv-export" }],
  "changes": [
    { "name": "add-csv-export", "archivedDir": "2026-10-07-add-csv-export", "fromDiscussion": "csv-export-scope", "evidence": [{ "taskId": "tsk_01M4…", "files": ["src/export.rs"] }] }
  ],
  "discussions": [{ "slug": "csv-export-scope", "archived": true, "promotedTo": [{ "change": "add-csv-export", "capabilities": ["csv-export"] }] }]
}
```

- `changes` lists the archived changes that touched the capability, oldest first. `fromDiscussion` is `null` when the change has no source discussion. `evidence` is `null` when the change has no record.
- An unknown capability gives 404 `not_found`. The `message` lists the capabilities with similar names.

The response of `GET /changes/{name}/evidence`:

```json
{ "change": "add-login", "entries": [{ "taskId": "tsk_01M4…", "taskDesc": "1.1 Add the login form", "touchedFiles": ["src/login.rs"], "recordedAt": "2026-10-07T03:12:45Z" }] }
```

- `{name}` is an active change first. If no active change has the name, it is an archived change (the archived name, or the change name for the newest archive). A record from an archived change also has `archivedAs`.
- A change with no record gives an empty `entries` array. A name that is not an active change and not an archived change gives 404 `not_found`.
- `actor`, `repo`, and `headCommit` of an entry appear only when they have a value.
- The response always has `change`. An older Server reads only active changes and does not send this key. Without it, `evidence show` in the CLI stops with a non-zero exit code. It does not print the empty set as "no record".

### Skills

`POST /skills` gives the skills that a checkout of this project installs. It only reads data, so a reader can call it.

```text
POST /skills
{"targets":[{"tool":"claude"},{"tool":"my-agent","custom":{"invocation":"tool-call"}}],"contents":true}
→ {"version":"v1.76.0","targets":[{"tool":"claude","skills":[{"name":"apply","digest":"<digest>","content":"…"}]},{"tool":"my-agent","skills":[…]}]}
```

- `targets` lists the tools that you want skills for: one at least, and 32 at most. A built-in tool has only `tool`. A custom tool also has `custom.invocation`. An unknown tool gives 400 `invalid_argument`.
- Only `contents: true` gives the full text of each skill (`content`). Without it, the response has only `name` and `digest`. Use them to check that the local skill files are up to date.
- `version` is the version of the skills. It is the same as `skills.version` in the handshake.
- The skill text is the version for a project whose checkout has no spec files: the skills read and write specs through verbs, and the text has no path of the spec folder. The two worktree skills appear only when the workflow config has `worktree` on. When the host sets a skill list, the response has only the skills in the list.

### <a id="bundles"></a>Export and import bundles

`GET /export` gives one bundle with all documents of this repo. `POST /import` writes one bundle into an empty repo in one step. A bundle has one of two versions, and `formatVersion` tells them apart:

| | Version 1 | Version 2 |
| --- | --- | --- |
| How each document is named | By document kind (the `document` object) | By string key (`key`) |
| Who makes it | Older desktop apps | `GET /export` and the current desktop app |
| Does `POST /import` accept it | Yes | Yes |
| Import response | One result for each document | The scope version and the document count |

Version 2:

```json
{
  "formatVersion": 2,
  "scopeVersion": 16,
  "documents": [
    { "key": "changes/add-login/proposal.md", "content": "## Why\n…", "digest": "sha256:<64 hexadecimal characters>" },
    { "key": "config.yaml", "content": "schema: spec-driven\n", "digest": "sha256:<…>" }
  ]
}
```

- `key` is the key of the document in the store, for example `changes/<change>/.meta.yaml`, `changes/<change>/<artifact path>`, `changes/<change>/.evidence.json`, `specs/<capability>/spec.md`, `discussions/<slug>.md`, `config.yaml`, `LANGUAGE.md`, `board/order`, `archive/changes/<archived name>/<document>`, and `archive/discussions/<creation date>-<slug>.md`.
- `digest` is `sha256:` and then the SHA-256 of `content` in lowercase hex.
- `scopeVersion` is the scope version at the time of the export. It is also the `ETag` of the response. An import ignores it, so you can import an export response as it is.
- An export sorts the documents by key. If the repo changes all the time during the export, the Server answers 503 `unavailable`. Try again later.
- A successful import answers `{"scopeVersion":17,"documents":2}`.

Version 1:

```json
{
  "formatVersion": 1,
  "scope": { "project": "acme", "repo": "backend" },
  "projectRevision": 0,
  "documents": [
    { "document": { "type": "changeArtifact", "change": "add-login", "artifact": "proposal.md" }, "content": "## Why\n…", "digest": "sha256:<…>" }
  ]
}
```

- `document.type` is `changeMeta`, `changeArtifact`, `changeEvidence`, `canonicalSpec`, `discussion`, `workflowConfig`, `archivedChange`, `language`, or `boardOrder`. Each kind has the name fields that it needs. The entry point changes the kind into a key and then imports the document.
- `scope` must be the project and repo of the request. If not, the Server answers 409 `refused`.
- A successful import answers `{"projectRevision":17,"documents":[{"document":{…},"outcome":"created"}]}`.

Rules for both versions:

- The target repo must be empty. If not, the Server answers 409 `refused` and writes nothing.
- `POST /import` accepts only an empty repo. The replace mode (make a scope that holds documents equal to the bundle) and the dry run are available only when the program of the host calls `host.importScope`. See the [Node SDK](sdk-node.md#export-import). A body with a `mode` or a `dryRun` field is not a bundle, and gives 422.
- One commit writes all documents: all of them, or none. The commit carries one `scope-imported` event. Its payload is `documents` (the number of documents written). When the program of the host imports in the replace mode, this event also has `removed` (the number of documents deleted).
- The Server checks each document: the key must follow a naming rule of the engine, `digest` must be the digest of the content, and a key must not appear twice. A failed check gives 400 `invalid_argument`. The `message` names the first document that is wrong.
- A body that is not JSON gives 400. JSON that is not a bundle gives 422. A `formatVersion` that is not 1 or 2 gives 409 `refused`; the `message` starts with `unsupported bundle format version`.
- A body larger than the import limit gives 413. The host sets the limit, and the default is 32 MiB. The body limit of the host's web framework must not be smaller than this limit.

## <a id="response-fields"></a>Optional fields in lists and details

When an optional field below has no value, its key does not appear. A client must not fill in a default for a missing field.

### Each item of `GET /changes`

Always present: `name`, `summary`, `status`, `completedTasks`, `totalTasks`.

Optional:

| Field | Content |
| --- | --- |
| `startedAt` | The start date, `YYYY-MM-DD`. It does not appear before the start. |
| `createdBy`, `created` | The creator and the creation date |
| `fromDiscussions` | Source discussion slugs |
| `claimedBy` | The claim holder. It does not appear without a claim. |
| `claimedById`, `claimedAt` | The identifier of the claim holder, and the time of the claim as the change data records it. Each one appears only when the claim recorded it: a claim without an identifier has no `claimedById`. The identifier is the one that the host gives for the person. Each person who can read the project can see it, so a host must not use a secret value as the identifier. |
| `deltaCapabilities` | The capabilities that the delta specs of this change touch |
| `restaleFrom` | Source discussions with a new conclusion that this change must take in again |
| `metaError` | The cause, when the metadata is corrupt |
| `modifiedAt` | The time of the last modification of a document of the change, as an RFC 3339 UTC time. It does not appear when the store cannot tell. |
| `review`, `verify` | The state of the review station and of the verify station. See [The station state object](#station-state) below. A list item has no `scope` and no `missing`. |
| `branch` | The branch that the start marker recorded, or the branch from the landing report |
| `landedCommit` | The commit of the landing report |
| `fields` | The free fields. It does not appear when the change has none. |
| `whyExcerpt` | The first line with content in the proposal's first Why section as written, not cut. The rule is the same as for the key of [`list --json --detail`](#list-detail). |
| `stage` | `proposed`, `in-progress`, or `ready`, by the same stage rule as the engine. It does not appear when the metadata is corrupt. |
| `createdById` | The creator's identifier, as the metadata records it. As with `claimedById`, a host must not use a secret value as the identifier. |
| `readyAt` | The date every task got checked, `YYYY-MM-DD`. It appears only while the change has at least one task and every task is checked. |
| `openQuestions` | The number of questions that the design leaves open. The rule is the same as for the key of [`list --json --detail`](#list-detail). It does not appear when the change has no design, the design has no `## Open Questions` section, or the metadata is corrupt. An older Server does not send it. |

```json
{ "name": "add-login", "summary": "", "status": "in-progress", "completedTasks": 0, "totalTasks": 2, "startedAt": "2026-10-07", "createdBy": "Demo <demo@example.com>", "createdById": "u_42", "created": "2026-10-07", "modifiedAt": "2026-10-07T03:12:45Z", "review": { "state": "inProgress" }, "verify": { "state": "none" }, "branch": "speclink/add-login", "whyExcerpt": "Sign-in needs a second rule.", "stage": "in-progress" }
```

Of these fields, `speclink list --json` prints only `restaleFrom`, `metaError`, `deltaCapabilities`, `created`, `modifiedAt`, and `fields`. It does not print `review`, `verify`, `branch`, or `landedCommit`. With `--detail`, it also prints `review`, `verify`, `branch`, `createdBy`, `fromDiscussions`, `whyExcerpt`, `stage`, `startedAt`, `createdById`, `readyAt`, and `openQuestions`, makes `landed` from `landedCommit`, and makes `claimed` from `claimedBy`, `claimedById`, and `claimedAt`. See [`speclink list --json --detail`](#list-detail). `GET /changes` always has `summary`, also when it is an empty string. `list --json` leaves out `summary` when it is empty.

### `GET /changes/{name}`

Always present: `changeName`, `schemaName`, `isComplete`, `applyRequires`, and `artifacts`. Each artifact has `id`, `outputPath`, and `status`, plus `missingDeps` when it is blocked. Each artifact also has `required`, with the same meaning as in [`speclink status --change <change> --json`](#status-json). An older Server does not send it: read a missing `required` as "no data", not as `false`.

Optional fields:

- `created`, `fromDiscussions`, `deltaCapabilities`, `createdBy`, `createdWith`, `startedAt`, `startedBy`, and `claimedBy`. `created` appears only when the metadata holds both the schema and the creation date.
- `claimedById` and `claimedAt`: the identifier of the claim holder and the time of the claim. They follow the same rules as in the change list above.
- `createdById` and `readyAt`: the creator's identifier and the ready date. They follow the same rules as in the change list above.
- `review` and `verify`: the station state objects. A stamped station also has `scope` here, and `missing` when the stamp recorded it.
- `branch`: the branch that the start marker recorded, or the branch from the landing report.
- `landedCommit`, `landedAt`, and `landedBy`: the commit of the landing report, the report time (RFC 3339), and the reporter.
- `fields`: the free fields.

CLI `show` in remote mode and the detail page of the desktop app use these fields.

```json
{ "changeName": "add-login", "schemaName": "spec-driven", "isComplete": false, "applyRequires": ["tasks"], "artifacts": [{ "id": "tasks", "outputPath": "tasks.md", "status": "done", "required": true }], "created": "2026-10-07", "createdBy": "Demo <demo@example.com>", "createdById": "u_42", "createdWith": "claude", "startedAt": "2026-10-07", "startedBy": "Demo <demo@example.com>", "branch": "speclink/add-login", "landedCommit": "0123456789ab", "landedAt": "2026-10-08T10:10:00+08:00", "landedBy": "Demo <demo@example.com>", "fields": { "ticket": "PROJ-1" } }
```

### <a id="station-state"></a>The station state object

`review` and `verify` have the same shape in a change list item and in one change:

| Field | Content |
| --- | --- |
| `state` | `none` (no ticket and no stamp), `inProgress` (an open ticket), or `stamped`. Treat an unknown value as "no data". |
| `stampedAt`, `stampedBy`, `stampedWith` | The date of the stamp (`YYYY-MM-DD`), the person, and the agent. They appear only for a stamped station. |
| `stampedAtTime` | The time of the stamp as the change data records it: RFC 3339 with the time zone, to the second. It does not appear when the data records a date only. |
| `carriedAt` | The time when a merge carried the stamp over, as the change data records it: RFC 3339 with the time zone. It does not appear when no merge did that. |
| `rounds` | For a stamped station, the number of ticket rounds before the stamp. For an open ticket, the number of rounds in the ticket; it does not appear when the ticket does not parse. |
| `tasksTotal` | The total number of tasks at the stamp |
| `outstanding` | The number of must-fix findings (CRITICAL or WARNING) that the last round still had at the stamp. Above 0 means a stamp with `accept: true`. A stamp from before this record has none. |
| `commit` | The commit that the stamping client reported. The Server does not check it. The `speclink` CLI reports HEAD only when the files of the stamp have the same content on HEAD as in its working tree. |
| `scope` | The `path` and `hash` of each file that the stamp covers. It appears only in the response for one change. |
| `missing` | The paths that were gone from the working tree at the stamp: the `missing` of the stamp request. It appears only in the response for one change, and only when it has at least one path. |

```json
{ "state": "stamped", "stampedAt": "2026-11-02", "stampedAtTime": "2026-11-02T14:03:44+08:00", "stampedBy": "Demo <demo@example.com>", "stampedWith": "claude-code", "outstanding": 0, "rounds": 2, "tasksTotal": 5, "commit": "0123456789ab", "scope": [{ "path": "src/login.rs", "hash": "<64 characters>" }] }
```

- The Server reports facts only. A client with a checkout decides whether files changed after the stamp: it compares the fingerprints in `scope` with the working tree, and `tasksTotal` with the current number of tasks.
- When the metadata of the change is corrupt, or when the Server does not report station states yet, the `review` and `verify` keys do not appear. A client treats both cases as "no data".
- An older Server does not send `outstanding`, `stampedAtTime`, `carriedAt`, and `missing`. A client reads an absent key as "no record".

### <a id="archived-items"></a>Each item of `GET /archived`

Always present: `datedName`, `date`, `name`, `specCount`, `fromDiscussions`.

Optional: `tasksTotal`, `tasksDone`, `createdBy`, `createdById`, `fields`, `deltaCapabilities` (the capabilities of the delta specs, in ascending order; as many as `specCount`), `whyExcerpt` (the first line with content in the first Why section of the archived proposal, not cut; the same value as the key of [`list --archived --json`](#list-archived)), and the two station outcomes `reviewOutcome` and `verifyOutcome`. An outcome is `none` (the station did not run), `stamped`, or `notPassed` (the archive took an open ticket). If the archived documents hold a ticket, the outcome is `notPassed`, also when the metadata still has a stamp.

### <a id="archived-change"></a>The response of `GET /archived/{name}`

`{name}` is found with the rule of `artifact cat --change`: the archived name gives that archive, and the change's own name gives its newest archive. An active change with the same name does not hide its archive: the route never answers with an active change. When no archived change has the name, the Server answers 404 `not_found`. `GET /changes/{name}` still answers 404 for an archived name. The route only reads. In a host that embeds the engine, the route asks the before-command hook as `show` first.

Always present: `name` (the change's own name), `archivedAs`, and `archivedAt` (the same value as in `show --json`).

Optional: `archivedBy`, `schemaName` and `created` (both or neither), `fromDiscussions`, `restaleFrom`, `deltaCapabilities`, `review`, `verify`, `branch`, `landedCommit`, `landedAt`, `landedBy`, `fields`, `createdBy`, `createdById`, `claimedBy`, `claimedById`, `claimedAt`, `startedAt`, `readyAt`, and `metaUnreadable`. These keys have the names and the meanings that they have in `GET /changes/{name}` and in the change list. The `state` of a station is `stamped` or `notPassed`, and a stamped station has its `scope`. `metaUnreadable` is `true` only when the archived metadata does not parse: the response then has no `review`, no `verify`, and no `readyAt`. The response has no document text: read the documents from `GET /archived/{datedName}/artifacts/{path}`. A client that does not know `notPassed` reads the station as unknown.

```json
{ "name": "add-login", "archivedAs": "2026-11-30-add-login", "archivedAt": "2026-11-30T10:20:00+08:00", "schemaName": "spec-driven", "created": "2026-11-01", "deltaCapabilities": ["auth"], "fields": { "archive-reason": "the code is in another repo" }, "review": { "state": "stamped", "stampedAt": "2026-11-29", "rounds": 2, "tasksTotal": 5, "scope": [{ "path": "src/login.rs", "hash": "<64 characters>" }] }, "verify": { "state": "notPassed" } }
```

### Each item of `GET /discussions`

Always present: `slug`, `topic`, `status`, `rounds`, `created`, `path`, `archived`. The demonstration server also always fills `concluded` (the conclusion has text) and `hold` (the record stays live).

Optional: `createdBy`, `createdById` (the creator's identifier), `modifiedAt` (the time of the last modification that the store reports, as an RFC 3339 UTC time), `kind` (`improve` for an improve discussion), `fields` (the free fields), and `promotedTo`. `promotedTo` lists the changes that the discussion turned into, in the order of promotion. The Server takes it directly from the discussion record. It does not appear when the discussion has no promotion. The `info` of `GET /discussions/{slug}` and the hits of `GET /discussions/search` have the same fields.

```json
{ "slug": "board-search-bar", "topic": "看板搜尋列", "status": "promoted", "rounds": 1, "created": "2026-10-07", "createdBy": "Demo <demo@example.com>", "createdById": "u_42", "modifiedAt": "2026-10-08T02:00:00Z", "promotedTo": ["add-search-bar"], "concluded": true, "hold": true, "path": "discussions/board-search-bar.md", "archived": false }
```

### The local `worktree` field of `speclink list --json`

In local mode, `list --json` can add a `worktree` object to a change. It shows that a git worktree holds the implementation of the change:

```json
{ "completedTasks": 3, "name": "add-dark-mode", "status": "in-progress", "totalTasks": 5, "worktree": { "path": "/path/to/speclink.worktrees/add-dark-mode", "branch": "speclink/add-dark-mode" } }
```

- `path` is the absolute path of the worktree folder. `branch` is the full branch name (`speclink/<change>`).
- The field appears only when all these conditions are true: local mode, a run from the main checkout, the `worktree` policy on, and a worktree that matches the change. In all other cases, the key does not appear.
- Remote-mode `list` never has this field, because the Server does not know your local checkout. Without worktrees, both modes therefore give the same fields.
- When the field appears, all values of the item come from the copy in the worktree, not from the main checkout: for example `completedTasks`, `totalTasks`, `status`, `metaError`, and `deltaCapabilities`. `show` reads the same copy in the worktree, so values such as `deltaSpecs`, `deltaCapabilities`, and `stage` agree between the two. The output of `show` has no `worktree` object. `artifact cat` still reads the main checkout.
