# Node SDK (@speclink/engine)

[繁體中文](sdk-node.zh-TW.md) · **English**

`@speclink/engine` is the SDK that embeds Speclink in a Node.js backend. You implement three store functions, and the specs go into your own database. The package gives you the engine, the host kit, and the conformance tests. After that, your system is the Server of a remote project: the original CLI and Speclink Desktop connect to it, and your own AI agent uses the same engine.

It is the same Rust engine that the CLI uses, connected to Node through [napi-rs](https://napi.rs). It is not a second implementation. The verb behavior, the `--json` output, and the skill content are the same as in the CLI.

Not sure that you want to embed? Read [Embed Speclink in your system](../README.md#embedding) in the README first. To try remote projects without writing code, use the [official demonstration server](../README.md#official-server).

## <a id="contents"></a>What the package contains

SDK is the name of this toolbox. It contains four things:

![The contents of the SDK: the package @speclink/engine contains the engine, the host kit, the store port contract, and the conformance tests](assets/figures/en/sdk-contents.svg)

| Part | What it does | Names you use |
| --- | --- | --- |
| Engine | Runs verbs in a folder that has code: the specs are in the folder, or on a Server. It also gives an Agent there its skills and its tool definition | `createEngine` (`dispatch`, `skills`, `agentTool`, and `exportScope` of the engine), `skills` |
| Host kit | The layer for the host: each call brings an identity and a scope, two hooks, two entry points | `createHost`, `agentTool`, `agentToolDescription`, `commandNames`, `eventNames`, `eventResource` |
| Store port contract | The three functions that you implement, and their rules | `StorePort` (type), `StoreConflictError`, `StoreUnavailableError` |
| Conformance tests | Check that your three functions obey the contract | `runStoreConformance` |

In this document, the host is your system. A scope is one independent set of specs, usually one repo of one project. A scope is a string that you choose. The engine does not interpret it.

`commandNames` is a frozen array of every command name that `beforeCommand` and the `commit` of your store can get: the commands of the engine, and the seven of the host kit: `scope-export`, `scope-import`, `put-board-order` (the board order write of `handleRequest`), and the four reads of `handleRequest` that no engine command answers, `get-board-order` (`GET /board-order`), `workspace-search` (`GET /search`), `context-snapshot` (`POST /context`), and `spec-drift` (`GET /changes/{name}/drift`). There are 63 names. Its order is not part of the contract, and it tells nothing about a command but its name. It does not tell whether a command writes: a command that writes nothing can still give whole documents. Use it in a test that checks that your permission table covers each name, so that a command a new version adds is not refused by mistake:

```js
// permissions.test.js, with Node's own test runner. permissionOf is your table: command name → action.
const { test } = require('node:test')
const assert = require('node:assert')
const { commandNames } = require('@speclink/engine')
const { permissionOf } = require('./permissions')

test('the permission table covers every command name', () => {
  const missing = commandNames.filter((name) => permissionOf(name) === undefined)
  assert.deepStrictEqual(missing, [])
})
```

When you upgrade from a version with 57 names, add the four read names to your table. A hook that allows only the names that it knows refuses them. Then the search and the board order of Speclink Desktop, and the context snapshot and `drift` of the CLI, get 409 with your reason.

`stamp-carry` is a newer name: the write of `POST /changes/{name}/stamps/carry`, which `speclink review carry` uses in a remote project. Its params are `change`, `headCommit`, and `stations`. A hook that allows only the names that it knows must add it. Without it, the stamps of a change do not carry over a merge, and the quality stations must run again.

## <a id="install"></a>Install

```bash
npm install @speclink/engine
```

The package is on npm from 0.2.0, and its version follows the Speclink releases. It needs Node.js 18 or later. Prebuilt packages are available for five platforms: Windows x64, macOS x64 and arm64, and Linux x64 and arm64 (glibc). The install downloads only the package for your platform, and you do not need Rust. There is no prebuilt package for musl Linux such as Alpine.

```js
const { createHost, createEngine, skills } = require('@speclink/engine')
```

### Alternative: build from the repo

Build from source when you change the engine or when your platform has no prebuilt package. This needs the Rust toolchain.

```bash
git clone https://github.com/MomoChenisMe/speclink.git
cd speclink/crates/adapters/speclink-node
npm ci
npm run build          # builds the .node file for the current platform
```

Then load it by path:

```js
const { createHost } = require('/path/to/speclink/crates/adapters/speclink-node')
```

`npm run build` builds for the current platform only, so run it on the platform where you deploy.

## <a id="local-project"></a>Run verbs on a local project

`createEngine` runs verbs in a folder that has code. When the specs are in that folder, give the project root that contains `speclink/`. Use this form for scripts, internal tools, and tests. When the specs are on a Server, see [Specs on a Server, code on this machine](#remote-specs). To put the specs in your own database, use `createHost` in the next section.

```js
const engine = createEngine({ store: { type: 'fs', root: '/path/to/project' } })
// Optional: specDir (the default is the same as the CLI: spec_dir in .speclink.yaml, then speclink/, then a legacy openspec/, then "speclink")
// Optional: actor ("Name <email>", the operator that stamps and new changes record; without it, the engine uses the git identity of the project)

const list = await engine.dispatch(['list', '--json'])
await engine.dispatch(
  ['new', 'artifact', 'proposal', '--change', 'add-auth', '--stdin'],
  { stdin: '## Why\n…' },
)
```

When `store` has another shape, `createEngine` throws immediately and calls none of its methods.

The rules of `dispatch` (they also apply to `host.dispatch`):

- **Input**: an array of strings. It is the CLI command line without the program name. For verbs that read stdin in the CLI, pass the content as `stdin` and keep `--stdin` in the array.
- **Output**: a Promise. The result is the same as the CLI `--json` output. Most fields are camelCase; a few older fields are snake_case, and the [verb and flag contract lists them](verb-contract.md#snake-case-fields). Verbs without a `--json` form (for example `new change`) return `{ output }`, where `output` is the text that the CLI prints to stdout, without color codes. When the CLI also prints a note to stderr, the object has `stderr` too. For the field shapes, see the [verb and flag contract](verb-contract.md).
- **Unknown flags are refused**: an unknown flag or an extra positional argument is refused with `invalid_argv`. It is not ignored.
- **The verbs that set up a machine or a project are not here**: `init`, `update`, `link`, `unlink`, `auth`, `config`, `completion`, `feedback`, `schemas`, `templates`, `schema`, and `demo` are refused with `invalid_argv`. Run them with the CLI.
- **`validate` with errors is not refused**: the CLI prints the report and stops with a non-zero exit code. `dispatch` gives the same report, so read `valid` of each item.
- **A help request gives a result**: `--help`, `-h`, and `help <verb>` (for example `['show', '--help']`) resolve to `{ output }`, with no other key. For a verb or a verb family, `output` is the text that the CLI prints to stdout for the same argv, without color codes and without the final newline. `['--help']` gives the verbs that `dispatch` knows, not the help of the CLI. The call runs no command: it calls no hook and no store function, and it ignores `stdin` and `fields`. A usage error is still refused with `invalid_argv`: an unknown flag, a missing argument, or a verb family without a verb (`['discuss']`).
- **`discuss conclude`**: when the conclusion is written but the closing archive step fails, this is not an error. The object has `closingError` with the reason. Do not run `discuss conclude` again. Run `discuss archive`.
- **The event loop is not blocked**: each call runs on a background thread, and you can start many calls at the same time.

**Behavior change:** before, a help request was refused with `invalid_argv`, and the `message` was the help text. If your code takes the help text from the error in a `catch`, read `output` of the result now.

All verbs that have an engine command work, and this includes the workflow configuration verbs (`workflow-config`). In `workflow-config set`, an empty value (`['workflow-config', 'set', 'locale', '']`) sets `locale`, `spec_locale`, or `conversation` back to unset; an empty value of `tdd`, `audit`, or `worktree` is refused with `invalid_argv`. `['workflow-config', 'conversation']` gives the effective conversation wording, for example `{ conversation: 'plain' }`. `createEngine` applies `SPECLINK_CONVERSATION` of the Node process. The host kit reads no environment variables, so `host.dispatch` gives the value of the scope. `['instructions', '--skill', 'tdd']` on an engine from `createEngine` gives `{ output }`: the raw text of the skill from the package, the same text that the CLI prints. It reads no specs and connects to nothing. `host.dispatch` refuses it with `invalid_argv`. `host.dispatch` has no checkout, so it also refuses `drift`, `review prepare`, `review scope`, `verify scope`, and `review carry`, and one `archive` call through it archives one change. `createEngine` runs all of these. See [What `createEngine` does in the project folder](#checkout-verbs). With the specs on a Server, it also archives one change at a time.

On failure, the Promise rejects with an `Error`. The `message` is the same message that the CLI prints, so you can give it to the user or the agent. The `code` is the class:

| `code` | Meaning |
| --- | --- |
| `invalid_argv` | An argument is wrong, the entry point cannot run the verb, or the written content has a wrong format |
| `not_found` | The change or the discussion does not exist |
| `invalid_config` | The configuration file exists but cannot be parsed (the engine does not use defaults) |
| `refused` | A precondition is not satisfied, the before-command hook refuses, or the Server does not support it |
| `revision_conflict` | A version does not match at commit: another caller changed the same document first (never with the specs in a local folder) |
| `permission_denied` | The Server does not accept the login, or the person does not have the permission (only `createEngine` connected to a Server) |
| `unavailable` | The store is temporarily not available, or the Server cannot be reached, and you can try again (never with the specs in a local folder) |
| `internal` | A store function or a hook fails in another way (`createHost` only) |
| `error` | Other engine errors. With `createEngine` connected to a Server, also an internal failure of the Server that gives its reason |
| `panic` | An internal engine error |

### <a id="checkout-verbs"></a>What `createEngine` does in the project folder

`createEngine` runs the verbs with the same program as the CLI. It reads git and the files in the project folder, and it writes the files that the CLI writes. Thus you can use the CLI and `createEngine` on the same folder, one after the other. Your `store` decides where the specs are: when `.speclink.yaml` has a `remote`, `createEngine` does not connect to that Server.

Some verbs need a git checkout, and `archive` can take many changes:

| Verb | Result |
| --- | --- |
| `drift` | The object of the CLI `--json` output |
| `review prepare` | `{ output: '' }`. When the CLI prints a warning, the object has `stderr` too |
| `review scope`, `verify scope` | The object of the CLI `--json` output. `state` is `resolved` or `needsInput` |
| `review carry` | The object of the CLI `--json` output. `state` is `unchanged`, `carried`, or `needsRecheck` |
| `archive` with many names, or with `--all` | `{ output }`: the text that the CLI prints, with each archived change, and each change that was left out and the reason |

- **`failure`**: for `needsInput` and `needsRecheck`, the CLI prints the object and stops with a non-zero exit code. `createEngine` does not refuse these calls, because your next step needs the files and the fingerprints in the object. The object then has `failure`: a string with the reason that the CLI prints to stderr. Other results have no `failure`.
- **An archive that leaves changes out**: a change that does not pass the checks before the archive is left out, and the archive goes on. These are the checks: the tasks are done, the deltas fit the current specs, and the change is valid. The Promise resolves, so read `output` for the changes that were left out.
- **An archive that stops**: when a change passes the checks but its archive fails, for example because it has an open ticket, the changes after it are not touched, and the Promise rejects. The `Error` has `output`: the text up to that point, with the changes that were archived and the changes that were not reached. When the CLI printed notes to stderr by then, for example that an archived change has no task evidence, the `Error` has them as `stderr`. The archived changes stay archived. No other verb puts `output` or `stderr` on its `Error`.
- **Stamps**: without `--stdin`, `review stamp` and `verify stamp` compute the fingerprints from the files in the folder, and they record the HEAD commit when it has the same content. With `--stdin`, they take the fingerprints from your JSON. A stamp and a discard remove the snapshots of that station from `.speclink/review-scopes/`. `host.dispatch` has no folder to compute from: without `--stdin`, it refuses the stamp with `refused` when the scope of the ticket has files.
- **A write during `review carry`**: in one engine, `review carry`, the stamps, and the writes of the workflow configuration wait for each other. No other write waits, for example `change field set` or `review add-round`, and also no write of another engine or another process. When such a write changes the metadata or a ticket of the change while `review carry` compares the files, `review carry` is refused with `refused`, and it writes nothing. Run it again.
- **A relative `--from`** (`review prepare`) starts from `root`, not from the current directory of the Node process.
- **Worktrees**: when the `worktree` policy is on and a change has a worktree, `list`, `show`, and `plan` read the copy in the worktree, and `change depends`, `change schema`, and `change field` write to it. The item in `list` has `worktree` with the path and the branch. The variable `SPECLINK_WORKTREE` of the Node process has priority over the policy.
- **A project with no change**: `status`, `analyze`, `instructions`, and `drift` without a change name give `{ output }` with one line that says so. This is not an error.

**Behavior change:** before, `createEngine` had its own, smaller program. Check your code for these differences:

- `drift`, `review prepare`, `review scope`, `verify scope`, `review carry`, and an `archive` of many changes were refused with `invalid_argv`. They run now, with the new keys `failure`, and `output` and `stderr` on the `Error`.
- `instructions --skill` was refused with `invalid_argv`. It gives `{ output }` now.
- `review prepare`, `review scope`, `verify scope`, `task done`, `task undone`, `discuss link`, and `discuss seal` refuse a change name that is a path, for example `../../../x`, with `invalid change name: <name>`. When the path points to nothing, some of these verbs say that the change was not found instead. The `review` and `verify` verbs also refuse an empty name, `.`, and `archive`, with `change not found: <name>`. This one changes the CLI too: before, the CLI ran them when the name pointed to an existing folder. See [Mode assignment of verbs](verb-contract.md#mode-assignment).
- `review add-round` and `verify add-round` now refuse a finding whose file is outside the scope of the ticket. The code is `invalid_argv`, the message names each such path, and nothing is written. Before, the round was written.
- `review stamp` and `verify stamp` without `--stdin` now stamp. Before, they were refused when the ticket had files in its scope.
- `workflow-config set worktree` now writes the skill files of the tools in `.speclink.yaml`, and it refuses `false` while a worktree is open. Before, it wrote only `config.yaml`.
- `list`, `show`, `plan`, and the three `change` verbs above now use the copy in the worktree. Before, they used only the project folder.
- `in-progress add` now records the branch, and `change landed` without `--commit` uses the HEAD commit. Before, no branch was recorded, and `--commit` was necessary.
- `analyze` and `instructions` without a change name, in a project with no change, now give `{ output }`. Before, they were refused with `not_found`.
- `claim`, on a change whose metadata cannot be parsed, now gives the message of the CLI, which says that it needs a remote project (code `error`). Before, it gave the parse error of the metadata.

### <a id="remote-specs"></a>Specs on a Server, code on this machine

When your Server has the specs and another machine has the code, use one entry point on each side:

- **`createHost` on the Server**: it has the store, the identities, the scopes, and the hooks. It has no code, so it refuses the verbs that need a checkout.
- **`createEngine` next to the code**: give `'remote'` as the `type` of `store`. It reads git and the files in the folder, and it reads and writes all specs on the Server. `drift`, `review prepare`, `review scope`, `verify scope`, and `review carry` work, and `task done` collects the changed files. The results are the same as with the CLI in a checkout that is connected to the same Server.

There are two ways to connect. In the first, you give a function `send`, and your program takes each request to the Server. Your function decides the login, the time limit, and the network:

```js
const { createEngine, createHost } = require('@speclink/engine')

const host = createHost({ store, scopes })          // your Server; here it is in the same process
const user = { id: 'u_42', displayName: 'Alice' }   // the person that your login verified

const engine = createEngine({
  store: {
    type: 'remote',
    root: '/work/acme-web',   // the checkout with the code
    project: 'acme',          // the key of the project, as scopes gives it
    repo: 'web',              // optional; necessary when the project has more than one repo
    send: (request) => host.handleRequest(request, user),
  },
})

await engine.dispatch(['drift', 'add-auth', '--json'])
```

The request has the same shape as the first argument of `host.handleRequest`. Thus you can pass it on directly when the Server is in the same process. When the Server is on another machine, `send` sends `method`, `path`, `query`, `headers`, and `body` as they are, and returns `{ status, headers, body }`. `body` is a `Uint8Array`. Set a time limit in the function: the engine has none. A request that never gets an answer holds its call, and it can hold later stamps, workflow configuration writes, and `instructions apply` calls of the same engine.

In the second, you give a URL and a token, and the engine connects:

```js
const engine = createEngine({
  store: {
    type: 'remote',
    root: '/work/acme-web',
    url: 'https://specs.acme.example.com/api/speclink/v1/projects/acme',
    repo: 'web',
    token: async ({ refresh }) => (refresh ? newToken() : cachedToken()), // newToken and cachedToken are your functions
  },
})
```

`url` is the same URL as `remote.url` in `.speclink.yaml`. Use `https://` in production: with `http://`, the token goes over the network in clear text. `token` is a text or a function:

- At the start of each `dispatch` or `engine.skills()`, the engine calls it once with `refresh: false`.
- When the Server answers a request with 401, the engine calls it again with `refresh: true`, and sends that request once more with the new token. Give a new token then, not the one from your cache.
- When `token` is a text, a 401 is an error at once.

- When several `dispatch` calls run at the same time, each one calls the function. If a new token makes the one before it invalid, combine the renewals that run at the same time into one in your function.
- The engine has no time limit for this function either. Set one, as for `send`. Each request that the engine sends itself has a limit of 30 seconds.

These rules apply to both:

- **You are responsible for the login**: the SDK has no login and keeps no token. It does not use the login of the CLI on this machine, `SPECLINK_TOKEN`, or `SPECLINK_STORE_URL`. No error message contains a token. You cannot give `actor`: the Server records the person that it verified.
- **Each call starts with a handshake**: `dispatch` first sends one request that checks the version, the project, and the repo, and then runs the verb. `engine.skills()` does the same before it asks for the skills. Nothing connects when you build the engine, so a wrong URL shows at the first call. A missing or misspelled field throws when you build the engine.
- **A name stands only for itself**: an agent can give any text as a name, for example `demo#x` or `../../other/changes/x`. When a name is not correct, or nothing has that name, most verbs fail, and no verb reads, changes, or deletes anything else. No call leaves `project`, also when a proxy before the Server decodes the path. But such a proxy can change a name into another name in the same project, and the call then reads, changes, or deletes the wrong item. Use a proxy that sends the path as it came.
- **Files in the folder**: the engine writes only the work folder `.speclink/`, and adds it to `.gitignore` when necessary. The `contextFiles` of `instructions apply` are there: a read-only copy of the specs on the Server. `.speclink.yaml` is not necessary. If there is one, the engine does not look at its connection. It uses two settings only: `spec_dir`, and the list of tools when a `workflow-config` write must update the skill files. If the folder still has a spec folder, the engine does not read it, and a review leaves the files under it out. The engine finds the name of that folder as the CLI does: first `spec_dir`, then `speclink/`, then the older `openspec/`.
- **What does not work**: an `archive` of many changes, and `--schema` of `status` and `instructions`, are refused with `refused`, and no request is sent. The same applies to `exportScope()`: to export, use `host.exportScope` on the Server.
- **Errors**: the `message` is the same as in the CLI. Only five messages name the fields of `createEngine` instead: a failed login, a Server that cannot be reached, a failure for which the Server gives no reason, a version that does not match, and a project with several repos when you gave no `repo`. Two more messages are different from the CLI: an internal failure for which the Server gives its reason (`the Server failed — <reason>`), and a text that cannot be a name (`'<name>' cannot be a name in the project`). There are three more values of `code`: `permission_denied`, `revision_conflict`, and `unavailable`. See the table above.
- **When to try again**: `unavailable` means that the same call can work later. When the Server answers with an internal failure and gives its reason, the `code` is `error` and the `message` has the reason. Read it first: the Server answers some wrong inputs in this way too, for example `new change` with a name that exists already, and then the call fails each time. After `workflow-config set worktree`, the update of the skill files can fail with `error` although the setting is written. The `message` says how to finish it.

## <a id="create-host"></a>Embed the engine in your backend

`createHost` builds one host kit. One process shares one host kit, and all users go through it.

```js
const host = createHost({
  store,                 // Required: the three store functions (see the next section)
  hooks,                 // Optional: the two hooks (see "The four steps of a verb")
  scopes,                // Optional: the projects and repos that a person can use (see "Serve the CLI and Speclink Desktop")
  authMethods,           // Optional: the login methods that you support
  skills: ['discuss', 'propose', 'ingest', 'archive'], // Optional: the skills for the engineers who connect
  limits: { importBytes: 32 * 1024 * 1024 },           // Optional: the size limit of an import
  reservedFieldPrefixes: ['host.'],                    // Optional: the free-field keys that only your program writes
})
```

| Input | When it is absent |
| --- | --- |
| `store` | `createHost` throws immediately when `list`, `read`, or `commit` is missing, and names the missing functions |
| `hooks` | Each verb is allowed, and nothing is notified after a commit |
| `scopes` | The scope list and each project path return 404. A host that uses only the Agent tool opens nothing by accident |
| `authMethods` | The login methods path returns 404, and clients keep their old login behavior |
| `pushTransports` | The handshake declares polling only |
| `skills` | All skills of the engine are supplied. An empty array or an unknown name throws immediately |
| `limits.importBytes` | 33554432 (32 MiB) |
| `reservedFieldPrefixes` | No key is reserved. A value that is not an array of strings, or a prefix that breaks the rules of a key, throws immediately |

`createHost` does not accept `actor`: the identity comes with each call, not one time at construction. An unknown option throws immediately.

An identity has two fields. `id` is an identifier that stays the same when the user is renamed. `displayName` is the name that document stamps show. The two fields must not be empty.

```js
const identity = { id: 'u_42', displayName: 'Alice' }
```

`skills` selects which skills are supplied. The text of each skill always comes from the engine. The host cannot change it and cannot add its own skills.

### <a id="creator-attribution"></a>Attribute changes and discussions to a person

A filter such as "created by me" must know which of your users each change and each discussion belongs to. The list outputs have two keys for this: `createdById` (the identifier) and `createdBy` (the name). `list --json --detail`, `list --archived --json`, and `discuss list --json` all have these two keys.

- **`createdById` is written only when the change or the discussion is created.** The value is the `id` of the identity of that call. The engine does not fill it in later, and no verb sets or changes it.
- **Three kinds of items have no `createdById`**: items created before your host passed an identifier, items that the local CLI created, and items imported from a repo (also the imported archived changes and archived discussions).
- **The order of attribution.** When the item has `createdById`, use it. When it does not, and `createdBy` has the form `Name <email>`, take the email and compare it with your own user list. When `createdBy` is a name only, do not compare the name. Show it as written, because names repeat and names change.
- **Compare when you read, and do not rewrite the documents for this.** Your user list changes, so a person who gets an account later is also found. Imported content also stays the same as its source.
- **Use this mapping only to show and to filter. Do not use it for a permission decision.** The email comes from the content of the document, and each person who can write the document can write the email. For permissions, use the identity of the call.
- **To assign a user by hand to an active item that has only a name**, use a free field that is not reserved: `change field set` and `discuss field set`. Two limits apply: a key with a [reserved prefix](#reserved-fields) cannot be written after creation (only the [allow of an archive](#archive-basis) writes one), and an archived change or discussion does not accept free fields. A field that is not reserved is only a label, and each person with write access can change it.

| List item | Your user list | Attribution |
| --- | --- | --- |
| `"createdById": "u_1"`, `"createdBy": "Ann"` | `u_1` is Ann | `u_1` |
| `"createdBy": "Ann <ann@example.com>"`, no `createdById` | `ann@example.com` is `u_1` | `u_1` |
| `"createdBy": "Ann <ann@example.com>"`, no `createdById` | No user has this email | No user. Show `Ann <ann@example.com>`. |
| `"createdBy": "Ann"`, no `createdById` | Two users have the name Ann | No user. Show `Ann`. |

```js
// roster: your own user list, from the email (lower case) to the user's identifier.
const roster = new Map([['ann@example.com', 'u_1']])

function creatorIdOf(item) {
  if (item.createdById) return item.createdById
  const email = /<([^<>\s]+@[^<>\s]+)>\s*$/.exec(item.createdBy ?? '')?.[1]
  return email ? roster.get(email.toLowerCase()) : undefined // a name only: no comparison
}

const { archived } = await host.dispatch({ identity: session.user, scope: session.scope, argv: ['list', '--archived', '--json'] })
const mine = archived.filter((item) => creatorIdOf(item) === session.user.id)
// An item for which creatorIdOf returns undefined has no user: show item.createdBy as written.
```

## <a id="store-port"></a>Implement the three store functions

The store port is three functions. Each function works on one scope. A function can return its value or a Promise.

```ts
interface StorePort {
  list(scope: string, prefix: string): PortListing
  read(scope: string, keys: string[]): (PortDocument | null)[]
  commit(scope: string, commit: PortCommit): number
}
```

| Function | Receives | Returns |
| --- | --- | --- |
| `list` | A scope and a key prefix | The current version of the scope, and the documents whose key starts with the prefix (key, version, last modified time), in byte order of the keys, each key one time |
| `read` | A scope and a list of keys | One result for each key, in the same order. A document that does not exist is `null`. All results must come from one completed commit |
| `commit` | A scope and one commit | The new version of the scope (a number) |

One commit (`PortCommit`) carries all writes of one verb:

```js
{
  actor: { id: 'u_42', displayName: 'Alice' },
  command: 'new-change',          // the stable name of the command
  at: 1763440000000,              // milliseconds
  ops: [
    { op: 'put', key: 'changes/add-auth/.meta.yaml', content: '…', expected: null }, // null: the document must not exist
    { op: 'put', key: 'changes/add-auth/tasks.md', content: '…', expected: 3 },     // a number: the document must have this version
    { op: 'delete', key: 'changes/old/proposal.md', expected: 2 },
  ],
  events: [{ name: 'change-created', payload: { … } }],
}
```

**Three guarantees** (your implementation must give them):

1. **One commit applies all of its operations or none.** Do it in one database transaction.
2. **A version that does not match rejects the full commit.** Check each `expected` before the first write. When one check fails, reject the full commit and throw `StoreConflictError`.
3. **The events are in the same commit as the writes.** When you need each event delivered, write `events` to your own event table in the same transaction.

When a commit succeeds, the scope version increases by one. Each document that the commit writes gets the new scope version as its version and `at` as its last modified time.

Documents have string keys, and the engine sets the naming rules. Your store only stores and reads by key. The table below is a contract: the keys that exist do not change, and you can use them to count the documents in your own store (see [A summary of a scope](#scope-summary)):

| Key | Content |
| --- | --- |
| `changes/<name>/…` | An active change: `.meta.yaml`, `proposal.md`, `design.md`, `tasks.md`, `specs/<capability>/spec.md`, `.evidence.json` |
| `specs/<capability>/spec.md` | A spec |
| `archive/changes/<date-name>/…` | An archived change |
| `discussions/<slug>.md`, `archive/discussions/<date-slug>.md` | Discussion records |
| `config.yaml`, `LANGUAGE.md`, `board/order` | The workflow configuration, the glossary, the board order |

Limits: a key has a maximum of 512 bytes, and a scope has a maximum of 256 bytes. Versions and times are integers from 0 to 2^53 − 1.

On failure, throw an object with a `code`. The SDK reads only the fields and does not use `instanceof`:

| Condition | Throw |
| --- | --- |
| A version does not match | `new StoreConflictError(key, actual)`: `actual` is the current version of that document, or `null` when it does not exist |
| Temporarily not available (lost connection, timeout) | `new StoreUnavailableError(message)`: the caller can try again |
| Other | Any error. The caller gets `internal` |

This is a minimum implementation that keeps the data in a `Map` in memory. With a database, put the full body of `commit` in one transaction:

```js
const { StoreConflictError } = require('@speclink/engine')

function memoryStore() {
  const scopes = new Map() // scope → { version, docs: Map<key, { content, version, modifiedAt }>, events: [] }
  const state = (scope) => {
    if (!scopes.has(scope)) scopes.set(scope, { version: 0, docs: new Map(), events: [] })
    return scopes.get(scope)
  }
  const byBytes = (a, b) => Buffer.compare(Buffer.from(a), Buffer.from(b))

  const store = {
    list(scope, prefix) {
      const s = state(scope)
      const entries = [...s.docs.entries()]
        .filter(([key]) => key.startsWith(prefix))
        .sort(([a], [b]) => byBytes(a, b))
        .map(([key, doc]) => ({ key, version: doc.version, modifiedAt: doc.modifiedAt }))
      return { version: s.version, entries }
    },
    read(scope, keys) {
      const s = state(scope)
      return keys.map((key) => (s.docs.has(key) ? { ...s.docs.get(key) } : null))
    },
    commit(scope, commit) {
      const s = state(scope)
      // Check each expected value first, then write.
      for (const op of commit.ops) {
        const actual = s.docs.has(op.key) ? s.docs.get(op.key).version : null
        if (op.expected !== actual) throw new StoreConflictError(op.key, actual)
      }
      const version = s.version + 1
      for (const op of commit.ops) {
        if (op.op === 'put') s.docs.set(op.key, { content: op.content, version, modifiedAt: commit.at })
        else s.docs.delete(op.key)
      }
      for (const event of commit.events) s.events.push({ ...event, version })
      s.version = version
      return version
    },
  }
  // recordedEvents is for the conformance tests: the events that this scope kept, oldest first.
  return { store, recordedEvents: (scope) => state(scope).events.map((e) => ({ ...e })) }
}
```

Notes for your implementation:

- **Each function must give a result.** The engine waits with no time limit. If you need a timeout, put it in the function.
- **Do not wait for another `dispatch` of the same host kit in these three functions.** The `dispatch` waits for the function, so the two wait for each other and never finish.
- **Results go to the engine as JSON.** Numbers keep their value. A value that JSON cannot hold (a cycle, a BigInt) makes the call fail.

For an SQL database, see the three Rust examples (SQLite, PostgreSQL, file system) for the tables and for the steps of one commit: [Store port examples](server-store-drivers.md). There is no JavaScript example at this time.

### <a id="scope-summary"></a>A summary of a scope

An admin page can show a summary of each scope: how many documents it holds, who wrote to it last, and how many changes are at each stage. Speclink has no separate summary call. You get this data from your own store and from one verb:

| Data | Source |
| --- | --- |
| The number of specs | The keys in your own store that start with `specs/` |
| The number of active changes | The keys that start with `changes/`: count the different names in the second segment |
| The number of archived changes | The keys that start with `archive/changes/`: count the different names in the third segment |
| The number of discussions | The keys that start with `discussions/` and with `archive/discussions/` |
| The last writer and the time of the last write | The `actor` and the `at` that your `commit` function receives |
| The number of changes at each stage | One `host.dispatch` of `list --json` for each scope |

- **Count by key prefix in your own store.** The key table above is the contract for the prefixes. One query of your database can count many scopes.
- **Record the last write in your `commit` function.** Write the `actor` and the `at` of the commit to your own table, in the same transaction as the writes.
- **Keep each version in your `commit` function to know who changed what.** To answer "who changed which document, when, and what changed", store the content of each version with the `actor`, the `command`, and the `at` of the commit, in the same `commit` function and the same transaction as the writes. The engine keeps no history of a document, and it does not report who changed a delta spec.
- **`list --json` goes through `beforeCommand`**, as each verb does. It returns each active change with its `status`. With `--detail`, it also returns the records of each change: see [For an Agent tool](#agent-tool).

## <a id="conformance"></a>Check your implementation with the conformance tests

`runStoreConformance` runs the sixteen checks of the contract on your three functions. The Rust implementations run the same checks. Two of the checks call your store from many threads at the same time, to test your transactions.

```js
const { runStoreConformance } = require('@speclink/engine')

let n = 0
const { store, recordedEvents } = memoryStore()
const report = await runStoreConformance({
  store,
  newScope: () => `conformance-${++n}`, // a new, unused scope on each call
  recordedEvents,                       // optional: without it, the check events-with-commit is skipped
})

console.log(report.passed) // true
for (const check of report.checks.filter((c) => c.outcome !== 'passed')) {
  console.log(check.name, check.outcome, check.detail)
}
```

Expected result: `report.passed` is `true`, and the `outcome` of all sixteen checks is `passed` (one is `skipped` when you do not give `recordedEvents`). Each check has a stable name, for example `conflict-stale-version`, `conflict-rejects-whole-commit`, and `concurrent-single-winner`. On failure, `detail` gives the cause.

Put this in your tests and run it on your real database. The scopes from `newScope` get data, so use a database for tests only.

## <a id="four-steps"></a>The four steps of a verb

The host kit runs a verb in the same four steps for each entry point:

![The four steps of a verb: 1, the before-command hook, which can refuse and give a reason; 2, list and read; 3, one commit with all writes and events; 4, the after-commit hook, which only watches. Steps 2 and 3 call the store functions of the host](assets/figures/en/verb-four-steps.svg)

1. **The before-command hook** (`beforeCommand`): the host can refuse and give a reason.
2. **List and read**: the engine reads the documents that it needs through `list` and `read`. It reads only what it needs.
3. **One commit**: the engine gives all writes and events to `commit`, in one call. A verb that only reads does not have this step.
4. **The after-commit hook** (`afterCommit`): the host only watches.

The two hooks are optional:

```js
const hooks = {
  // Asked exactly one time for each call, before any write.
  async beforeCommand({ identity, scope, command, params, changedKeys }, { read }) {
    // No return value (or { allow: true }) allows the call.
    if (command !== 'archive') return
    // Without a name, the engine selects the change, and this rule cannot read its state.
    if (typeof params.change !== 'string') return { allow: false, reason: 'Give the name of the change to archive' }
    // `read` runs a verb that only reads, for the identity and the scope of this call.
    const shown = await read(['show', params.change, '--json']).catch((err) => {
      // The change does not exist: allow the call, and the engine gives its own `not_found`.
      if (err.code === 'not_found') return null
      throw err
    })
    if (shown === null) return
    if (shown.review?.state !== 'stamped') return { allow: false, reason: 'The change did not pass the review' }
    if (shown.verify?.state !== 'stamped') return { allow: false, reason: 'The change did not pass the verification' }
    if (!shown.landed) return { allow: false, reason: 'The code did not land, so the change cannot be archived' }
  },
  // Called after a successful commit. The dispatch does not wait for it, and its result and errors are ignored.
  afterCommit({ identity, scope, command, scopeVersion, events }) {
    notifyChannel(scope, events)
  },
}
```

**One `show` gives the data for an archive decision.** `read(['show', change, '--json', '--detail'])` gives the task counts (`completedTasks` and `totalTasks`), the stamps of the two stations (each with its `scope`), and the free fields (`fields`) in one result. The example above does not check the task counts. When your rule needs them, read them from the same `show`: you do not need `list --json --detail`. After the archive, `show` with the archived name reads back the free fields, the stamps, and the landing record of the archived change, for example `['show', '2026-11-30-add-login', '--json']`. The archived name is `datedName` in `list --archived --json`, and the change's own name gives its newest archive. See [`show` of an archived change](verb-contract.md#show-archived).

- **`beforeCommand` receives** the identity, the scope, the stable name of the command (for example `archive`, `new-change`, `workflow-config-edit`), and the params. You can only read the params. A change to them has no effect: a hook can refuse or watch, but it cannot change the command or its result. The one exception is the free fields of an archive allow (below). A workflow configuration write also has `changedKeys` (the keys that the write changes, for example `['tdd']`).
- **A refusal** ends the call with `refused`, and the message is your reason. A request through the HTTP entry point gets the same sentence. Except for workflow configuration writes, the refusal comes before the store gets a call.
- **A hook that fails** (a throw, or an answer of another shape, `null` included) does not allow the call: the call ends with `internal`.
- **An allow of `archive` can record why it passed.** Return `{ allow: true, fields: { … } }`: the engine writes these free fields into the change, in the commit that archives it. A key that the change already has gets your value, and the other keys stay. Every other command ignores the `fields` of an allow. For the rules and an example, see [Record why an archive passed](#archive-basis).
- **The events** in `commit` and `afterCommit` name what the commit changed, with a small payload. A stamp has `commit` when it recorded one (`review-stamped`, `verify-stamped`). `stamps-carried` says that a merge carried stamps over, with the `commit` and the `stations`; it is not a new check. A workflow configuration write that writes the document has `workflow-config-changed` with the changed `keys` and no values. For all event names, see [Event stream](verb-contract.md#events). To push them to your clients, see [Push the events to your clients](#push-events).
- **`afterCommit` does not guarantee delivery.** If the process stops after the commit and before the notification, that event does not come again. When you need at-least-once delivery, write `events` to your own event table in the same transaction as `commit`, and send them from that table with your own program.
- **`read` gets the data for the decision.** It is the second argument of `beforeCommand`. It takes argv as `dispatch` does, and it gives the same result and the same errors, for the identity and the scope of this call. It accepts only the verbs that write nothing: `list`, `show`, `status`, `plan`, `trace`, `evidence show`, `review show`, `verify show`, `discuss list`, `discuss show`, `discuss search`, `artifact cat`, `language show`, `workflow-config show`, `workflow-config conversation`, `validate`, `analyze`, `instructions`. All other verbs are refused with `invalid_argv`, and the store gets no call. A `read` does not ask `beforeCommand` again. It works only while the hook runs: after the hook answers, `read` is refused with `invalid_argv`. If you do not catch an error from `read`, the hook fails.
- **A `read` and the command do not read the same data.** Each `read` is a different call to your store. If another commit comes between the `read` and the command, the two see different content. The engine's own checks (for an archive: the completed tasks and an open ticket) always use what the command reads. If your rules need the two to agree, do that in your own `read` and `commit` store functions.
- **Do not wait for a `dispatch` of the same host kit in a hook; use `read`.** That `dispatch` asks `beforeCommand` again, and it hangs when your store holds a lock of its own.

Speclink has no built-in rules such as "no archive before the code lands" or "the commit must be on a specified branch", and it does not limit who can release a claim. The engine only records the branch and the landed commit (see `change landed`). To block a call, use `beforeCommand`, as in the example above.

### <a id="push-events"></a>Push the events to your clients

An event names only the resource that changed. Your client reads that resource again. `eventResource(name, payload)` gives the resource of one event: `{ scope, resourceId }`. It uses the same table as the demonstration server's push (see [Event stream](verb-contract.md#events)), so you do not need a table of your own:

```js
const { createHost, eventResource } = require('@speclink/engine')

const host = createHost({
  store,
  hooks: {
    afterCommit({ scope, events }) {
      for (const event of events) {
        const { scope: kind, resourceId } = eventResource(event.name, event.payload)
        // kind is 'change', 'discussion', 'spec' or 'unknown'.
        if (kind === 'unknown') pushToClients(scope, { reloadAll: true })
        else pushToClients(scope, { kind, resourceId })
      }
    },
  },
})
```

- **One commit can carry several events.** When a commit writes a change and a discussion, it has one event for each of them. For example, `new change --from-discussion` gives `change-created` and then `discussion-promoted`. Call `eventResource` for each event. For the full list, see [One commit, several events](verb-contract.md#multi-event-commits).
- **A name that the table does not have is `unknown`**, with an empty `resourceId`: read all data of the scope again. `scope-imported`, `board-order-updated`, `language-replaced`, and `workflow-config-changed` are in this group. When the payload does not have the key, `resourceId` is an empty string and `scope` stays the category of the event.
- **`eventResource` reads no store.** It throws a `TypeError` when `name` is not a string. It takes any JSON value as `payload`, and you can leave `payload` out: a payload that is not an object, or that has no string under the key, gives an empty `resourceId`.

`eventNames` is a frozen array of every event name that `afterCommit` and the `commit` of your store can get: the events of the engine, and the two of the host kit, `scope-imported` (`importScope` and the import of `handleRequest`) and `board-order-updated` (the board order write of `handleRequest`). There are 41 names. Its order is not part of the contract. Use it in a test that checks that your push table knows each name, so that an event a new version adds does not go by unnoticed:

```js
// events.test.js. kindOf is your push table: event name → what your clients reload.
const { test } = require('node:test')
const assert = require('node:assert')
const { eventNames } = require('@speclink/engine')
const { kindOf } = require('./push')

test('the push table knows every event name', () => {
  const missing = eventNames.filter((name) => kindOf(name) === undefined)
  assert.deepStrictEqual(missing, [])
})
```

When you upgrade from a version without `eventNames`, some commits carry more events than before: the cases in [One commit, several events](verb-contract.md#multi-event-commits). There are also new event names: `discussion-unlinked`, `change-provenance-changed`, and `stamps-carried`. A host that treats an unknown name as "the whole scope changed" stays correct, and only reads more until it adds the names. Change the tests that compare the exact names or the number of the events of a commit.

### <a id="release-hook"></a>Let only the holder and an admin release a claim

Any person who can write to the scope can release a claim. The hook gets a release under the command name `claim-release`, with the change name in `params.name`. A hook that refuses only `claim` does not refuse a release. This hook lets only the holder and an admin release:

```js
async function beforeCommand({ identity, command, params }, { read }) {
  if (command !== 'claim-release') return
  // isAdmin is your own function. Speclink gives the identity no role.
  if (await isAdmin(identity)) return
  const change = await read(['show', params.name, '--json']).catch((err) => {
    // An unknown change: allow the call, and the release gives its own `not_found`.
    if (err.code === 'not_found') return null
    throw err
  })
  if (change === null) return
  const holder = change.claimed
  if (!holder) return
  // A claim with no identifier is judged by the name, as the engine does.
  const isHolder = holder.byId ? holder.byId === identity.id : holder.by === identity.displayName
  if (!isHolder) return { allow: false, reason: 'Only the holder or an admin can release this claim' }
}
```

- **Only a `not_found` goes through.** For an unknown change, the hook allows the call, and the release gives its own `not_found`. Any other failure of `read` is thrown: the hook fails, and the call ends with `internal`. A permission hook must not allow a release that it could not judge, for example when your store is down for a moment.
- **It is a function declaration**, so you can paste it as it is. Connect it with `createHost({ store, hooks: { beforeCommand } })`.
- **A claim from before identifiers has no `byId`.** The example then compares the name, so the holder can always release.
- **Where the `reason` appears**: the CLI prints it as it is on stderr. Speclink Desktop has no action that releases a claim. When your hook refuses a claim, the failure message of Speclink Desktop shows the reason.

### <a id="stamp-scope"></a>Compare the files at the stamp before an archive

A commit that a squash, a rebase, or a cherry-pick makes has a new identifier, so the `commit` of a stamp does not tell whether the main branch has the reviewed files. Compare the files themselves: `read(['show', name, '--json', '--detail'])` gives `scope` in each stamped station, `review.scope` and `verify.scope`. Each item is `{ path, hash }`: the path from the repo root, with forward slashes, and the fingerprint at the stamp. A station that is not stamped has no `scope`.

The fingerprint: if the bytes of the file read as UTF-8, change each CRLF to LF, and take the SHA-256 of the text as lowercase hexadecimal. Keep a leading BOM. If the bytes do not read as UTF-8, take the SHA-256 of the raw bytes. This function gives the value that the engine records:

```js
import { createHash } from 'node:crypto'

function fingerprint(bytes) {
  // A string or a path is no file content: refuse it, do not hash it.
  if (!(bytes instanceof Uint8Array)) throw new TypeError('fingerprint takes the bytes of a file')
  // fatal: bytes that are not UTF-8 throw. ignoreBOM: a leading BOM stays in the text.
  const decoder = new TextDecoder('utf-8', { fatal: true, ignoreBOM: true })
  let text
  try {
    text = decoder.decode(bytes)
  } catch {
    // Not UTF-8: the raw bytes, line endings and all.
    return createHash('sha256').update(bytes).digest('hex')
  }
  return createHash('sha256').update(text.replaceAll('\r\n', '\n'), 'utf8').digest('hex')
}

async function beforeCommand({ command, params }, { read }) {
  if (command !== 'archive') return
  // Without a name, the engine selects the change, and this rule cannot read its files.
  if (typeof params.change !== 'string') return { allow: false, reason: 'Give the name of the change to archive' }
  const shown = await read(['show', params.change, '--json', '--detail']).catch((err) => {
    // An unknown change: allow the call, and the engine gives its own `not_found`.
    if (err.code === 'not_found') return null
    throw err
  })
  if (shown === null) return
  for (const station of [shown.review, shown.verify]) {
    for (const { path, hash } of station?.scope ?? []) {
      // readOnMainBranch is your own function: the bytes of the file, or null when it is not there.
      const bytes = await readOnMainBranch(path)
      if (bytes === null || fingerprint(bytes) !== hash) return { allow: false, reason: `${path} changed after the stamp` }
    }
    // The files that were gone at the stamp must be gone on the main branch too.
    for (const path of station?.missing ?? []) {
      if ((await readOnMainBranch(path)) !== null) return { allow: false, reason: `${path} came back after the stamp` }
    }
  }
}
```

- **A file that was gone at the stamp is in `missing`, not in `scope`.** `review.missing` and `verify.missing` list those paths. They appear only with `--detail`, and only when there is at least one path. The hook above checks that each one is also gone on the main branch.
- **`scope` is what the stamp recorded.** The output does not tell whether a file changed after the stamp. The comparison is yours.
- **`commit` appears only when it has the stamped content.** When a stamp has `commit`, the files of its Scope union on that commit have the content that was stamped. When a stamp has no `commit`, the stamped content had no commit at the stamp. For example, the station ran before the files were committed, so their content was not the content on HEAD. Then compare the fingerprints of `scope`, as above, to find out whether the main branch has the files.
- **A stamp from before this rule can have a `commit` without that content.** Its `commit` is the HEAD of the checkout at the stamp, whatever the working tree held. A stamp that has `outstanding` was made under the rule above. When you must be sure, compare the fingerprints of `scope`.
- **Decide with `outstanding` whether a stamp with reservations passes.** `review.outstanding` and `verify.outstanding` are the must-fix findings (CRITICAL or WARNING) that the last round still had at the stamp. Above 0 means that the stamp was made with `--accept`. To refuse such a stamp, return `{ allow: false, reason }` when the value is above 0. To tell which of the two stamps is newer, compare `stampedAtTime` (RFC 3339, to the second): `stampedAt` has the date only. A stamp that a merge carried over also has `carriedAt` (RFC 3339). That is the time of the carry-over, and `stampedAtTime` keeps the time of the stamp.
- **When your host stamps, give `headCommit` only when that commit has the stamped content.** That is: each file of `scope` has the same content on that commit, and no file of `missing` is on it. Otherwise leave `headCommit` out. The stamp then has no `commit`, and that is the truth.
- **The commit of `change landed` is the value that the reporter gave.** The engine does not check what that commit holds. When you must be sure, compare the files, as above.

### <a id="archive-basis"></a>Record why an archive passed

A hook can allow an archive for more than one reason: the stamped files are on the main branch, the reported commit is on the main branch, or a person wrote why the change can go. Return the reason in the `fields` of the allow, and the engine writes it into the change with the archive:

```js
async function beforeCommand({ command, params }, { read }) {
  if (command !== 'archive') return
  // Without a name, the engine selects the change, and this rule cannot read its state.
  if (typeof params.change !== 'string') return { allow: false, reason: 'Give the name of the change to archive' }
  const shown = await read(['show', params.change, '--json', '--detail']).catch((err) => {
    // An unknown change: allow the call, and the engine gives its own `not_found`.
    if (err.code === 'not_found') return null
    throw err
  })
  if (shown === null) return
  // Each rule that passes allows the archive and names itself in the fields.
  // stampedFilesOnMainBranch and isOnMainBranch are your own functions: the first can
  // compare the fingerprints as in the section above.
  if (await stampedFilesOnMainBranch(shown)) return { allow: true, fields: { 'host.archive-basis': 'fingerprint' } }
  if (shown.landed && (await isOnMainBranch(shown.landed.commit))) {
    return { allow: true, fields: { 'host.archive-basis': 'commit' } }
  }
  // A person wrote why the change can go: `change field set <change> archive-reason=<text>`.
  if (shown.fields?.['archive-reason']) return { allow: true, fields: { 'host.archive-basis': 'reason' } }
  return { allow: false, reason: 'The stamped files and the landed commit are not on the main branch, and no archive-reason is written' }
}
```

- **It is a function declaration**, so you can paste it as it is. Connect it with `createHost({ store, hooks: { beforeCommand } })`.
- **Read the reason back after the archive.** After an archive that the second rule allowed, the item of the change in `list --archived --json` has `fields: { 'host.archive-basis': 'commit' }`, and `show` with the archived name gives the same `fields`.
- **Only `archive` writes these fields.** Every other command ignores the `fields` of an allow, so one hook can return the same fields for each command. They are not in `params`.
- **They are written in the commit that archives the change.** A key that the change already has gets your value, for example `archive-reason`. The other keys of the change stay as they are.
- **A key with a reserved prefix can be written.** The fields come from your program, so the check of [reserved keys](#reserved-fields) does not apply to them. With `reservedFieldPrefixes: ['host.']`, no request can write `host.archive-basis`: only your hook can, at the archive.
- **The fields follow the rules of free fields** (see [For an Agent tool](#agent-tool)). A value that is not a string, a key that breaks the rules, a value with a line break or of more than 1024 bytes, or more than 32 keys in your fields, ends the call with `internal`: the defect is in your hook. Then the change is not archived, nothing is written, and `afterCommit` is not called. The message starts with `beforeCommand: fields`. The shape is checked for each command, not only for `archive`: a `fields` that is not a plain object of strings, `null` included, ends that call with `internal`. Leave the key out when you have nothing to give. Through `handleRequest`, a value that is not a string rejects the Promise with `internal`, as a hook that throws does, and fields that break the rules give a 500 response with the reason `internal`.
- **A change that cannot take the fields is refused.** When your fields follow the rules but the change cannot take them, the call ends with `refused`, and the change is not archived. There are two causes: the change has more than 32 keys after the merge, or someone wrote its `fields` block by hand in a form that the engine cannot write back (for example a nested entry). This is the state of the change, not a defect in your hook. The message names the change and tells what to correct. The user removes keys with `change field unset`, or changes the block to one `key: value` line for each key, and then archives again. Through `handleRequest`, the response is 409 with the reason `refused`. A refusal from your hook has the same code, so read the message to tell the two apart.
- **These fields are not the `fields` of `host.dispatch` and `host.handleRequest`.** Those are written only when a change or a discussion is created, and an archive ignores them. They are also fixed before the hook runs, so they cannot carry what the hook found. To write a field with an archive, use the `fields` of the allow.
- **Do not put a secret in these fields.** Each reader of the change can see them, also after the archive.

### <a id="replace-hook"></a>Let only an admin replace a scope

Each call of `host.importScope` asks `beforeCommand` first, and a dry run does too. The command name is `scope-import`. The params are `documents` (the number of documents), `bytes` (the number of bytes), `mode` (`'create'` or `'replace'`), and `dryRun` (a boolean), without document content. The create mode and the replace mode use the same command name. Thus a hook that allows `scope-import` by its name only also allows a replace. To tell them apart, read `params.mode`:

```js
async function beforeCommand({ identity, command, params }) {
  if (command !== 'scope-import' || params.mode !== 'replace') return
  // isAdmin is your own function: Speclink gives an identity no role.
  if (!(await isAdmin(identity))) return { allow: false, reason: 'Only an admin can import again' }
}
```

- **This refuses the dry run too.** The report of a dry run lists keys of the scope, and thus the names of changes and discussions. To let more people do a dry run, read `params.dryRun`.
- **An import through the HTTP entry point** gets these four params too. Its `mode` is always `'create'` and its `dryRun` is always `false`: an original client cannot replace.

## <a id="agent-tool"></a>For an Agent tool

An Agent works next to the code, or on the side of the Server without code. The two can run different verbs, so each has its own skills and its own tool definition:

| | An Agent next to the code | An Agent on the side of the Server, without code |
| --- | --- | --- |
| You have | An engine from `createEngine` | A host kit from `createHost` |
| Tool definition | `engine.agentTool()`: with the verbs that need a checkout, for example `drift` and `review scope` | `agentTool` and `agentToolDescription`: without the verbs that need a checkout |
| Skills | `engine.skills()`: all skills for this checkout in one call | `skills.render` with `checkout: false`: one skill for each call, and you describe the Agent |
| Give the verb to | `engine.dispatch(argv, { stdin })` | `host.dispatch({ identity, scope, argv, stdin })` |
| Default of `invocation` | `tool-call` | `cli`: pass `invocation: 'tool-call'` |

For the first column, see [An Agent next to the code](#engine-agent). The text from here to that part is about the second column.

`host.dispatch` is the entry point for the Agent of the host. You call it in your process, without HTTP.

```js
const result = await host.dispatch({
  identity: { id: 'u_42', displayName: 'Alice' }, // from your session, not from the model
  scope: 'acme/web',
  argv: ['new', 'change', 'add-auth'],
  fields: { source: 'chat', ticket: 'OPS-128' },    // optional: free fields
})
```

- **Your program gives the identity and the scope.** They are not in `argv`, so the model cannot change them. An empty identity or scope is refused with `invalid_argv` before any store call.
- **The verbs, the `stdin` rules, the result, and the errors** are the same as for `dispatch` in [Run verbs on a local project](#local-project).
- **`agentTool`** is a tool definition that is ready to use, so you do not write the description for the model. Its `name` is `speclink`. Its `description` lists all available verbs (from the same definition that the parser uses; the verbs that need a checkout are not in it). Its `inputSchema` has only `argv` and an optional `stdin`. Each line of the verb list names the optional flags of the verb and the place of a value, so the model does not guess a flag: `- show [--json] [--item-type <type>] [--deltas-only] [--requirements] [--detail] [ITEM]: Show change or spec content`. The lines do not name `--no-color`, `--help`, and `instructions --skill`. The description also tells the model that `--help` gives the help text of a verb in `output`. The description is text for the model, not a format to parse: to leave verbs out, use `agentToolDescription`, and to get the names of the commands, use `commandNames`.
- **`agentToolDescription(options)`** gives the same description with only the verbs that you open. `options.exclude` lists the verbs to leave out. Write each verb as its words with one space between them: `['archive', 'review', 'discuss archive']`. An item leaves out each verb whose words start with the words of the item: `review` leaves out `review show`, `review add-round`, `review stamp`, and `review discard`, but `archive` does not leave out `discuss archive`. The usage text and the other lines do not change. Without options, or with an empty `exclude`, the result is `agentTool.description`. These cases throw: the options are not a plain object; `exclude` is not an array of strings (an `exclude` key that holds `undefined` throws too); an item leaves out no verb of the list (the message names the item; a verb that needs a checkout, such as `drift`, is not in the list, so it throws too); an option other than `exclude`. The description tells the model which verbs it can use. Your `beforeCommand` hook still decides which verbs run.
- **A result names no local path.** The documents are in your store, not in a folder. Thus the `{ output }` text of `new change` through `host.dispatch` has no `Path:` line. `createEngine` on a local project prints the line as before.
- **A `path` in a structured result is a key in your store, not a file.** `discuss new` and `discuss promote` return a structured value, with no text; `new artifact --json` does the same. The `path` key stays in these results. To read a document, call `artifact cat`, `show`, or `discuss show`. The `description` of `agentTool` tells the model the same, so the model does not try to open the path.

```js
const { agentTool, agentToolDescription } = require('@speclink/engine')

const speclinkTool = {
  name: agentTool.name,
  description: agentTool.description,
  inputSchema: agentTool.inputSchema,
  async handler({ argv, stdin }, session) {
    try {
      return await host.dispatch({ identity: session.user, scope: session.scope, argv, stdin })
    } catch (err) {
      return { error: err.message, code: err.code } // give the error to the model, so that it can correct the call
    }
  },
}

// Your beforeCommand refuses these verbs, so the model does not see them in the list.
const shortDescription = agentToolDescription({ exclude: ['archive', 'review', 'verify'] })
```

**An overview screen needs one call.** `list --json --detail` returns each change with the records that it has: the two quality stations, the claim, the branch, and the landing. You do not call `show` for each change, and you do not call the HTTP entry point from your own process:

```js
const { changes } = await host.dispatch({ identity: session.user, scope: session.scope, argv: ['list', '--json', '--detail'] })
const reviewed = changes.filter((change) => change.review?.state === 'stamped')
const mine = changes.filter((change) => change.claimed?.byId === session.user.id)
```

A key appears only when the change has that record. For the keys and their rules, see [`speclink list --json --detail`](verb-contract.md#list-detail). To filter by the creator when some items have no `createdById`, see [Attribute changes and discussions to a person](#creator-attribution).

**Other screens read through verbs too.** You do not call the HTTP entry point for any of these reads:

| The screen shows | Call `host.dispatch` with | See |
| --- | --- | --- |
| The archived changes | `['list', '--archived', '--json']` | [`list --archived`](verb-contract.md#list-archived) |
| A document of an archived change | `['artifact', 'cat', '<artifact>', '--change', '<datedName>']` | [`list --archived`](verb-contract.md#list-archived) |
| The creator, the source discussions, and the rounds of an open station | `['list', '--json', '--detail']`, or `['show', '<change>', '--json', '--detail']` for one change | [`list --json --detail`](verb-contract.md#list-detail) |
| The text of a review or verify ticket | `['review', 'show', '<change>', '--json', '--detail']` or `['verify', 'show', '<change>', '--json', '--detail']` | [The ticket text](verb-contract.md#ticket-detail) |
| The changes a discussion was promoted to | `['discuss', 'list', '--json']` or `['discuss', 'show', '<slug>', '--json']` | [`promotedTo`](verb-contract.md#discussion-promoted-to) |

**Free fields** are key-value pairs that the host defines. The engine stores them and does not interpret them. An example is the ticket that a change came from. `fields` is written only when the verb creates a change or a discussion (`new change`, `discuss new`, `discuss promote`), in the commit that creates it. All other verbs ignore it, so you can pass the same fields with each call. An archive ignores it too: to write a field with an archive, return it in the allow of `beforeCommand` (see [Record why an archive passed](#archive-basis)). It has priority over a `--field` with the same key. `beforeCommand` sees the fields that will be written in `params.fields` and can check them. The rules: a key uses `a-z`, `0-9`, `_`, `.`, `-`, starts with a letter, and has 64 characters maximum; a value is one line of 1024 bytes maximum; the maximum is 32 keys. Fields that break the rules are refused with `invalid_argv`, and nothing is written. Do not put a secret in a field: each reader of the change can see it.

<a id="reserved-fields"></a>**Reserved keys.** Use them when a field must come only from your program. An example is the project that a call came from, which your program checks before it attaches it. Give the prefix to `createHost`:

```js
const host = createHost({ store, hooks, reservedFieldPrefixes: ['host.'] })
```

Then only `fields` of `host.dispatch` and of `host.handleRequest` can write a key that starts with `host.`. A request that sets or removes such a key is refused before `beforeCommand` and before any store call:

- `--field` of `new change` and `discuss new`
- `change field set|unset` and `discuss field set|unset`
- the bodies of the HTTP requests that do the same, and the body of a promote request (`discuss promote` has no `--field`)

The error has the code `refused` and the message `field '<key>' is reserved by the host`. Through `handleRequest`, the response is 409 with the reason `refused`. A refusal from `beforeCommand` has the same code, so read the message to tell the two apart. When a request carries a reserved key and your `fields` carry the same key, the call is refused: your value does not silently replace the request's value. Keys that are not reserved keep the rule above: your value has priority.

The comparison is a plain "starts with": the prefix `host` keeps `host.project`, and also `hostname` and `host`. End a prefix with `.`, `-`, or `_`, so that it keeps only the keys that you mean. A prefix follows the rules of a key. Anything else (not an array of strings, an empty string, a capital letter, a space) makes `createHost` throw immediately. Leave the option out, or give `[]`, to reserve no key. Reads give the reserved keys as usual.

Two limits apply. A reserved key cannot change after the change or discussion is created, not even by your program through `fields`, because `fields` is written only at creation. The one exception is the archive: the `fields` of a `beforeCommand` allow are written with it, reserved keys included. An import (`host.importScope`, `POST /import`) writes whole documents and does not check reserved keys.

**The host kit does not read git or your files.** For verbs that need local facts, your program collects the facts and passes them as input:

- Stamps (`review stamp`, `verify stamp`): put the file fingerprints and the commit in the `stdin` JSON, for example `{ "scope": [{ "path": "src/auth.ts", "hash": "<sha256>" }], "missing": [], "headCommit": "<commit>" }`. Give `headCommit` only when that commit has the content that you stamp: each file of `scope` has the same content on it, and no file of `missing` is on it. For how to compute a fingerprint, see [Compare the files at the stamp before an archive](#stamp-scope).
- `task done`: the task is checked as usual, but no changed files are recorded.
- Landing: report it with `change landed <name> --commit <commit>`.

### <a id="engine-agent"></a>An Agent next to the code

This Agent works in a folder that has the code. The specs are in that folder or on a Server. The engine knows both, so you do not describe the Agent. This example gets the skills and the tool, and runs one verb. Put in your folder, URL, and token:

```js
const { createEngine } = require('@speclink/engine')

async function main() {
  const engine = createEngine({
    store: {
      type: 'remote',
      root: '/work/acme-web', // the checkout with the code
      url: 'https://specs.acme.example.com/api/speclink/v1/projects/acme',
      token: 'demo-token', // from your login; a function can give a new one
    },
  })

  // The skills: give the model each name and description, and the content of the one that it chooses.
  const { skills, version, source } = await engine.skills()
  console.log(`${skills.length} skills, version ${version}, from ${source}`)

  // The tool: the model fills argv and stdin.
  const speclinkTool = {
    ...engine.agentTool(),
    async handler({ argv, stdin }) {
      try {
        return await engine.dispatch(argv, { stdin })
      } catch (err) {
        return { error: err.message, code: err.code } // give the error to the model, so that it can correct itself
      }
    },
  }
  console.log(await speclinkTool.handler({ argv: ['list', '--json'] }))
}

main().catch((err) => {
  console.error(err)
  process.exit(1)
})
```

To try it, start the program of the [complete example](#example), and use the URL `http://127.0.0.1:8080/api/speclink/v1/projects/acme` and any folder that is a git repo.

- **`engine.agentTool(options)`** returns `{ name, description, inputSchema }` at once. `name` and `inputSchema` are the same as in `agentTool`. `description` lists all verbs and flags that this engine runs. What the engine always refuses is not in it: `claim` when the specs are in the folder, and the flags that a remote project does not have, such as `archive --all`, when they are on a Server. `options.exclude` has the same rules as in `agentToolDescription`, for the list of this engine.
- **`exclude` does not forbid a verb.** It only leaves the verb out of the description. An engine has no hook, so `engine.dispatch` still runs the verb when the model gives it. To forbid verbs, let your handler pass only an `argv` whose first word you allow, and refuse all others. With the specs on a Server, `beforeCommand` of that Server also decides.
- **The description does not change with the Server.** `agentTool` connects to nothing, so it cannot know how old the Server is. When the Server is too old for a verb or a flag, for example `review carry`, `dispatch` refuses it with `refused`, and the message says that the Server does not support it.
- **The `path` of a document in a result** is a file that the model can read when the specs are in the folder. With the specs on a Server, it is a key in the store. The description tells the model which of the two is true.
- **`engine.skills(options)`**: see [Skills for an Agent next to the code](#engine-skills).

## <a id="http-entry"></a>Serve the CLI and Speclink Desktop

`host.handleRequest` is the HTTP entry point for the original CLI and Speclink Desktop. You mount one route and give it all requests below `/api/speclink/v1/`:

```js
// For Express 4 and 5: mount it before any body parser, so that the body stays as raw bytes.
// Use app.use on the prefix. Express 5 does not accept a wildcard without a name, such as '/api/speclink/v1/*'.
app.use('/api/speclink/v1', express.raw({ type: '*/*', limit: '4mb' }), async (req, res, next) => {
  const identity = await verifyToken(req.headers.authorization) // your code; null when it cannot verify
  const [path, query] = req.originalUrl.split('?')
  const answer = await host.handleRequest(
    { method: req.method, path, query, headers: req.headers, body: Buffer.isBuffer(req.body) ? req.body : undefined },
    identity,
  )
  if (answer === null) return next() // not a path of the entry point: your own routes handle it
  res.status(answer.status).set(answer.headers).send(Buffer.from(answer.body))
})
```

- **You verify the token. The entry point does not read `Authorization`.** When you find an identity, give it to the entry point. When you do not, pass `null`. Do not return 401 yourself. The entry point decides which paths need no login: the login methods path answers a `null` identity, and the other paths return 401.
- **Pass `path` and `query` as you received them** (do not decode them first). `body` is bytes.
- **A `null` result** means that the path does not belong to the entry point. A method other than GET, HEAD, POST, PUT, and DELETE gets 405.
- **The path that the entry point gets must be `/api/speclink/v1/…`.** You can put your host behind a reverse proxy that removes a path prefix: the public address is `https://host.example.com/team`, and the proxy removes `/team` before it sends the request to you. If the proxy does not remove the prefix, remove it yourself before you call the entry point.
- **The URLs that you give to the CLI and Speclink Desktop must have that prefix.** The CLI uses `speclink link https://host.example.com/team/api/speclink/v1/projects/acme`. In Speclink Desktop, the server address is `https://host.example.com/team`. The clients use the part before `/api/speclink/v1` as the address of the server, and they keep one login for each address: two hosts on one hostname with different prefixes each have their own login.
- **The hooks are the same as for `host.dispatch`.** Each route that reads or writes the documents of the scope asks `beforeCommand` one time, before your store gets a call. A refusal is 409 with the reason `refused` and your text. The table below names the reads that run no engine command.
- The third parameter can carry free fields: `host.handleRequest(request, identity, { fields })`. The rules are the same as for `fields` of `host.dispatch`.

The reads of the entry point that run no engine command ask `beforeCommand` with these names and params:

| Route | Command name | Params |
| --- | --- | --- |
| `GET /config` | `workflow-config-show` | none |
| `GET /specs/{capability}/document` | `show` | `item` (the capability), `itemType` (`'spec'`) |
| `GET /archived/{name}` | `show` | `item` (the name in the path), `itemType` (`'change'`) |
| `GET /changes/{name}/stamps` | `show` | `item` (the change), `itemType` (`'change'`) |
| `GET /archived/{datedName}/artifacts/{path}` | `artifact-cat` | `artifact` (the document path, for example `proposal.md`), `change` (the dated name) |
| `GET /archived` | `list` | `archived` (`true`) |
| `GET /archived/{datedName}/capabilities` | `list` | `archived` (`true`) |
| `GET /search` | `workspace-search` | `query` |
| `POST /context` | `context-snapshot` | `change`, when the request names a change |
| `GET /board-order` | `get-board-order` | none |
| `GET /changes/{name}/drift` | `spec-drift` | `change` |

- **The first seven use the names of engine commands.** Your rule for `workflow-config-show`, `show`, `artifact-cat`, or `list` covers the read too, with the same param keys. Here `artifact` is a document path (`proposal.md`), not the artifact id of the verb (`proposal`).
- **The other four have names of their own**, which are in `commandNames`. `read` of the hook does not take them: they are no verb.
- **These routes do not ask:** the handshake, `GET /sync-state`, the two identity queries, the scope list, the login methods, and `POST /skills`. They give no document of the scope.
- **Two routes read your store one time before they ask:** the workflow configuration write (it reads the configuration to find the keys that change) and the plain `GET /plan` (it reads the board order to make its command). A refusal is still 409 with no content.
- **An artifact write asks before it compares `If-Match`.** The hook gets `new-artifact` one time, also when `If-Match` does not match. A refusal is 409 `refused` and does not give the version of the document.

**`scopes`** answers which projects and repos a person can use. It is asked one time for each request and is not cached. If it is slow, cache it yourself.

```js
async function scopes(identity) {
  return [
    {
      key: 'acme', name: 'Acme',
      repos: [
        // scope: the scope that requests for this repo read and write. When canWrite is false, a request that writes gets 403.
        { key: 'web', name: 'Web', scope: 'acme/web', canWrite: true, canWritePolicy: false },
      ],
    },
  ]
}
```

When `canWritePolicy` is `false`, a workflow configuration write that changes a policy key (`schema`, `locale`, `spec_locale`, `tdd`, `audit`, `worktree`, `conversation`) gets 403. When `scopes` throws, the request gets 503.

When a project has more than one repo, a request names one in the `X-Speclink-Repo` header. With no name, the entry point returns 409 with the candidates and does not select one. The `/whoami` of a project is the exception: it lists all repos of the project, needs no name, and its response has no ETag. The CLI uses it in `link`, `init --store remote`, and `auth status` to check the repo.

**The login methods declaration** tells the client how to log in. The entry point answers it at `GET /api/speclink/v1/auth-methods`, and no login is necessary:

```js
const authMethods = {
  methods: ['browser', 'token'],
  browser: { issuer: 'https://login.example.com', clientId: 'speclink', scopes: ['openid'] },
}
```

The `scopes` of `browser` is optional. The response of the entry point always has `browser.scopes`: when you do not declare it, the value is an empty array.

The client uses the first method that the host declares, in the order `browser`, `device`, `token`. The entry point does not supply login endpoints, accounts, or memberships: those are yours. For browser login (`browser`), your login service must do three things:

1. Publish the metadata document of your login service. The document lists the authorization URL and the token URL. The client reads one of two locations first. The path of `issuer` decides which one:
   - `issuer` has no path (for example `https://id.example.com`): the client reads the RFC 8414 location `https://id.example.com/.well-known/oauth-authorization-server` first. It reads `https://id.example.com/.well-known/openid-configuration` only after a 404.
   - `issuer` has a path (for example `https://id.example.com/realms/acme`): the client reads `https://id.example.com/realms/acme/.well-known/openid-configuration` first. It reads the RFC 8414 location `https://id.example.com/.well-known/oauth-authorization-server/realms/acme` only after a 404.

   Only a 404 makes the client read the other location. If the first location gives a different error, the login fails, and the message shows that location.
2. Accept a callback to `http://127.0.0.1:<any port>/callback`. The client uses a random port from the operating system each time.
3. Register `clientId` as a public client with no secret, and support PKCE (S256).

After the client gets a token, it sends the token in the `Authorization: Bearer` header, and your route verifies it. You do not have to declare `browser`: the client then uses an access token (`token`), and your system issues it.

**TLS certificates.** The CLI and Speclink Desktop use the trust store of the operating system on the computer of the user to check the TLS certificate of your host and of your login service. A certificate from a public CA needs no action. If a CA of your organisation issues the certificate, each user must install that CA into the trust store of the operating system. The clients have no setting for an additional CA and no setting that skips the check. When the check fails, the CLI prints `Error: server unreachable — the server's TLS certificate was rejected (…)`, and Speclink Desktop shows the connection as interrupted.

**Push events** are off by default: the handshake declares polling only, and the client asks at intervals if the scope changed. When you supply a stream yourself (SSE or WebSocket), declare its URL in `pushTransports`. The handshake gives your declaration as you wrote it. The entry point does not supply a stream.

- **Write the `url` in one of two forms.** A path that starts with `/` is relative to the project URL, as `/sync-state` is. A full URL must have the origin of your host: the same scheme, host, and port. Speclink Desktop uses the first `sse` transport. It does not connect to a URL of another origin, and it does not send the credential there: it polls instead. It does not use `websocket`.
- **Send a heartbeat.** When the stream is idle, send an SSE comment line more often than every 45 seconds. A client that gets no data for 45 seconds treats the connection as broken and subscribes again. The demonstration server sends one every 15 seconds.
- **Send only the resource.** An event tells the client which resource changed, and the client reads it again. Use the table in [Event stream](verb-contract.md#events) to turn an event into `scope` and `resourceId`. Do not send the event payload to clients.
- **Close the stream when the user loses access.** The entry point does not supply a stream, so it cannot close yours. When a user is suspended or removed from the project, end the streams that the user has open. After the stream ends, the client subscribes again and polls. When the two requests are refused (403), Speclink Desktop shows "Access denied" and disables writes. If you do not close the stream, Speclink Desktop finds the problem only when the stream breaks. A host that uses only polling needs no action here: Speclink Desktop shows the message in 30 seconds or less. The demonstration server does the check one time in each heartbeat interval.

## <a id="export-import"></a>Export and import

```js
// Export: all documents of this scope, with the scope version at the time of the read.
const bundle = await host.exportScope({ identity, scope: 'acme/web' })
// → { formatVersion: 2, scopeVersion: 17, documents: [{ key, content, digest }, …] }

// Import: write into an empty scope, in one commit.
const report = await host.importScope({ identity, scope: 'acme/web-copy', bundle })
// → { scopeVersion: 1, documents: 42, added: [/* 42 keys */], changed: [], removed: [] }

// Replace: make a scope that holds documents equal to another bundle. `newer` is a newer bundle,
// for example the specs of the repo exported again. Do a dry run first: it writes nothing.
const plan = await host.importScope({ identity, scope: 'acme/web', bundle: newer, mode: 'replace', dryRun: true })
// → { scopeVersion: 17, documents: 3,
//     added: ['specs/billing/spec.md'],
//     changed: ['config.yaml', 'specs/auth/spec.md'],
//     removed: ['changes/add-x/proposal.md', 'discussions/d1.md'] }
const replaced = await host.importScope({ identity, scope: 'acme/web', bundle: newer, mode: 'replace' })
// → the same three lists, scopeVersion: 18
```

- **An export** uses only your `list` and `read`. If the scope changes during the export, it starts again, three times maximum, and then rejects with `unavailable`. It never mixes old and new content.
- **An import has two modes.** `mode: 'create'` (the default) writes only into an empty scope. If the scope is not empty, the import is refused with `refused`. `mode: 'replace'` makes the content of the scope equal to the bundle. It adds the keys that only the bundle holds. It updates the keys whose content is different. **It deletes all keys that the scope holds and the bundle does not.** This includes the workflow configuration, the changes and the discussions that people made in the host after the import, and documents that you put into the same scope. Each mode writes in one `commit`. On failure, the scope stays as it was.
- **A bundle that is not valid** (a digest that does not match the content, a key outside the naming rules of the engine, a key that appears two times, content over the limit) is refused with `invalid_argv`, and the message names the key. The checks are the same in the two modes, and they come before a call to your store.
- **`dryRun: true` only reports.** A dry run does all the checks and the comparison. It reports the same three lists as the real run that follows it immediately. It does not call `commit`, and it does not tell `afterCommit`. You can do a dry run in the two modes. Before a replace, do a dry run and show `removed` to the person who decides.
- **The report** is `{ scopeVersion, documents, added, changed, removed }`. `added`, `changed`, and `removed` are arrays of keys, each in byte order of the keys. They hold keys only, not content. `documents` is the number of documents written: the length of `added` plus the length of `changed`. In the create mode, `added` holds all keys of the bundle, and the other two lists are empty. After a commit, `scopeVersion` is the version after the commit. Without a commit (a dry run, a replace with no key to write or delete, a create with an empty bundle), it is the version of the scope when it was listed.
- **A document with the same content is not written again.** A replace writes only the documents whose content is different. The version and the modified time of the other documents do not change, so connected clients do not read them again. When there is no key to write or delete, a replace does not commit, and there is no event.
- **An empty bundle cannot replace.** In the replace mode, a bundle with no documents is refused with `invalid_argv`, and your store gets no call: one call cannot empty a scope. In the create mode, an empty bundle succeeds as before and writes zero documents.
- **Writes by others during a replace.** If another writer changes or deletes a key that this replace writes or deletes, after the scope was listed and before the commit, the replace is refused with `refused` and nothing is written. A replace does not try again: run it again. A replace does not see two types of writes. The first is a change to a key whose content is the same on the two sides, so that this replace does not write it. The second is a new key that the scope did not hold when it was listed and that the bundle does not hold. In these two cases the replace succeeds, and that document keeps the content of the other writer. A dry run after the replace shows the difference. To make sure that the scope is equal to the bundle, refuse other writes in `beforeCommand` during the replace.
- **A wrong `mode` or `dryRun` is refused.** The check comes before a call to your store and to `beforeCommand`. A `mode` that is not `'create'` or `'replace'`, or a `dryRun` that is not a boolean (the string `'false'`, the number `0`, and a `dryRun` key whose value is `undefined` included), is refused with `invalid_argv`. A call in the replace mode can have only the keys `identity`, `scope`, `bundle`, `mode`, and `dryRun`. Another key (for example `dryrun` for `dryRun`) is refused too. Thus a call that you intended as a dry run cannot delete documents.
- **The replace mode and the dry run are available only for a call in the same process.** `POST /import` of the HTTP entry point (`handleRequest`) accepts only an empty scope.
- **The two calls ask `beforeCommand` first.** The command names are `scope-export` (no params) and `scope-import`. The params of `scope-import` are `documents` (the number of documents), `bytes` (the number of bytes), `mode` (`'create'` or `'replace'`), and `dryRun` (a boolean), without the content. The report of a dry run lists keys of the scope, so a dry run asks first too. You decide who can export, import, and replace. For an example, see [Let only an admin replace a scope](#replace-hook).
- **The bundle has two versions.** An export always gives version 2 (each document is named by its key). An import accepts the two versions: version 1 is the format that an older Speclink Desktop sends.
- **Size limit**: `limits.importBytes` is the maximum number of bytes that an import accepts. The default is 32 MiB. An export has no limit. For an import through HTTP, the entry point compares the size of the request body before it parses the body, and returns 413 above the limit.
- **The body limit of your framework must not be smaller than this value.** The entry point gets a body that the framework already read. Thus, for the import path, set the body limit of the framework to `limits.importBytes` or more (the 4 MB in the Express example above is not sufficient for an import).
- **Compression belongs to the route layer.** The host kit does not compress or decompress. If you want compression, turn it on in your framework.

Show your own text for a failure by `error.reason`, not by the `message`: the message can change. Five failures of `host.importScope` have a `reason`:

| `code` | `reason` | The failure |
| --- | --- | --- |
| `refused` | `scope_not_empty` | Create mode: the scope already holds documents |
| `invalid_argv` | `empty_bundle` | Replace mode: the bundle holds no documents |
| `refused` | `scope_changed` | Replace mode: after the scope was listed and before the commit, another writer changed or deleted a key that this replace writes or deletes. Nothing was written. Run it again |
| `invalid_argv` | `bundle_too_large` | The content is over `limits.importBytes` |
| `invalid_argv` | `invalid_bundle_document` | A document breaks a rule: a key outside the naming rules, a digest that does not match the content, a key that appears two times, or a board order over its size |

All other failures have no `reason` property (`'reason' in error` is `false`): a refusal of `beforeCommand`, a store failure, a bundle version that the engine does not accept, a value that is not a bundle, a document of a version 1 bundle whose names make no key (the same problem in a version 2 bundle is `invalid_bundle_document`), and a `mode` or a `dryRun` that is not valid or a call in the replace mode with another key. For now, no failure of `host.exportScope` has a `reason`. A later version can give a code to a failure that has none, but it does not change the meaning of a code above. The responses of `GET /export` and `POST /import` do not change.

### <a id="export-local"></a>Export a local project

`engine.exportScope()` makes the local project that `createEngine` points at into a bundle of version 2. Give the bundle as it is to `host.importScope`, and the project moves into an empty scope of your store. The documents are the same ones that "Migrate to Server" in Speclink Desktop sends: the active changes (metadata, artifacts, and evidence), the canonical specs, the live and the archived discussions, all the documents of the archived changes, the workflow config, the vocabulary, and the board order.

```js
// Move local projects, each into its own empty scope.
const moves = [
  ['/srv/checkouts/web', 'acme/web'],
  ['/srv/checkouts/api', 'acme/api'],
]
for (const [root, scope] of moves) {
  const bundle = await createEngine({ store: { type: 'fs', root } }).exportScope()
  // → { formatVersion: 2, documents: [{ key, content, digest }, …] } (no scopeVersion)
  const report = await host.importScope({ identity, scope, bundle })
  // → { scopeVersion: 1, documents: 42, added: [/* 42 keys */], changed: [], removed: [] }
}
```

- **It only reads.** It changes no file of the project. The documents are in byte order of their keys. A local project has no scope version, so the bundle has no `scopeVersion`. An import does not read it.
- **You never get a partial bundle on these failures.** If a change (active or archived) has metadata that does not parse, or a document that the naming rules of the engine do not cover, the call rejects with `error`, and the message names the file (for metadata, the `reason` is `invalid_change_metadata`). A file that is there but cannot be read (no permission, or not UTF-8) is not a failure: the bundle has no document for it.
- **It reads only files inside the project.** If a folder on the way to the spec folder, the spec folder, or a file or a folder under it is a symbolic link, the call rejects with `error` before it reads a document. The older evidence folder `.speclink/touched/` follows the same rule. The `reason` is `symlink_in_spec_folder`. The message starts with `symbolic link in the spec folder:` and names the item by its path from the project root. It never shows what the link points at. Replace the link with the file itself, or remove it. A folder there that cannot be listed also stops the call: the `reason` is `spec_folder_unreadable`, and the message starts with `cannot list`. If the name of the spec folder (`spec_dir` in `.speclink.yaml`, or the `specDir` of `createEngine`) is an absolute path, or has a `..` or `.` segment, the call rejects with `error`. The `reason` is `spec_folder_outside_project`. The message starts with `spec folder outside the project:` and names it. To export a spec folder at a different place, point `root` at the folder above it.
- **A `root` with no spec folder is refused.** After the name and link checks, the call rejects with `error` when `root` holds no spec folder under that name: nothing is there, or the folder has no `changes/`, `specs/`, `discussions/`, and no `config.yaml`. A folder that holds only `LANGUAGE.md` is refused too. The `reason` is `no_spec_folder`. The message starts with `no spec folder:` and names the folder, never the path of `root`. The files stay as they were. This catches a download that is in the wrong place, which otherwise gives no document and looks like a success. A spec folder with no document still gives a bundle with no documents. To export an empty project, make its spec folder first.
- **Do not write to the project during the export.** The export reads the files one at a time and takes no snapshot. A write at the same time, through the same engine, the CLI, or another program, can put old and new content into one bundle.
- **The scope of this import must be empty** (to write into a scope that holds documents, see "To import again" in [Import on the server](#server-side-import)), and the size limit `limits.importBytes` (default 32 MiB) applies. A large project makes a large bundle. If necessary, increase the limit of the host that imports it.
- **The bundle has the full text** of the workflow config and of all the discussions. You decide who can run an export.
- **Custom schemas**: the schema of each change is found in the project first, then in the user-level config directory of the user that runs the export. On a host machine, put a custom schema in that directory, or keep it in the project. A change that names a schema that cannot be used stops the call: the `reason` is `change_schema_unusable`.

Six failures of `engine.exportScope()` have a `reason`. Their `code` is `error`. Show your own text by the `reason`, not by the start of the message:

| `reason` | The failure |
| --- | --- |
| `no_spec_folder` | `root` holds no spec folder |
| `spec_folder_outside_project` | The name of the spec folder points out of the project |
| `symlink_in_spec_folder` | A symbolic link on the way to the spec folder, at it, or under it, or in the older evidence folder `.speclink/touched/` |
| `spec_folder_unreadable` | A folder under the spec folder, or the older evidence folder, cannot be listed |
| `invalid_change_metadata` | The metadata of an active or archived change does not parse |
| `change_schema_unusable` | The schema that an active or archived change names cannot be used: it is not found, its definition does not load, or it has a file pattern that the engine cannot list |

When the `reason` is `invalid_change_metadata` or `change_schema_unusable`, the Error has two more string properties. They tell you which change caused the failure:

- **`change`**: the folder name of the change. For an archived change, this is the name with its date, for example `2026-03-03-old-one`.
- **`path`**: the metadata file of that change, as its path from the project root with forward slashes, for example `speclink/changes/archive/2026-03-03-old-one/.meta.yaml`. It names the file that is there: when the change has only the older file `.openspec.yaml`, the path names that file. When the change has no metadata file, the path names the place of `.meta.yaml`, and no file is there.

All other failures have no `change` and no `path` property. The message of `change_schema_unusable` starts with `change '<name>': `. The two values are names from the disk, as they are: show them, and the message, as plain text.

All other failures have no `reason` property, for example a document that the naming rules of the engine do not cover.

The CLI has no import or export verb. There are three ways to move a project: "Migrate to Server" in Speclink Desktop, `engine.exportScope()` with `host.importScope` in your own program, and, between two scopes, `GET /export` and `POST /import` of the HTTP entry point.

### <a id="server-side-import"></a>Import on the server

Your backend can bring the specs of an existing repo into a scope. It downloads the files, exports them with `createEngine`, and imports the bundle with `host.importScope` in the same process:

```js
// The backend downloaded only the spec folder of the repo, to /tmp/acme-web/specs-folder/.
const engine = createEngine({ store: { type: 'fs', root: '/tmp/acme-web', specDir: 'specs-folder' } })
const bundle = await engine.exportScope()
const report = await host.importScope({ identity, scope: 'acme/web', bundle })
// → { scopeVersion: 1, documents: 42, added: [/* 42 keys */], changed: [], removed: [] }
```

- **`root` and `specDir`**: when you download only the spec folder, point `root` at the folder above it, and give the folder name in `store.specDir`. Without `specDir`, the engine finds the folder as the CLI does: first `spec_dir` in `root/.speclink.yaml`, then `speclink/`, then the older `openspec/`. A `root` with no spec folder under that name is refused with the `reason` `no_spec_folder`.
- **Size limit**: `limits.importBytes` (default 32 MiB) also applies to a `host.importScope` that your program calls in the same process. The export has no limit. For a large project, increase the limit of the host.
- **Time and progress**: `engine.exportScope()` and `host.importScope()` have no progress callback. For a spec folder of approximately 1,600 documents and approximately 19 MB, each of the two steps completes in a few seconds. An import in the create mode calls your `list` function one time and your `commit` function one time, so the time of the write is in your own `commit` function. An import in the replace mode also calls your `read` function in batches, to read and compare the keys that the two sides hold: 200 keys maximum for each batch. The download of the spec folder is the work of your backend, and your backend shows its progress.
- **The import is a one-time move, not a sync.** A change in the repo after the import does not come into the scope, and a change in the scope does not go back to the repo.
- **To import again**, use the replace mode (`mode: 'replace'`), and do a dry run first. You do not empty your store. **A replace deletes all the work that people did in the host after the import**: the changes, the discussions, and the stamps go, and the content of the scope becomes the same as the bundle. The workflow configuration (`config.yaml`) also becomes the version of the repo, so you must write back the policy that an admin set in the host. Use this sequence:

```js
// Import acme/web again: the spec folder of the repo is downloaded again, to /tmp/acme-web/specs-folder/.
const who = { identity, scope: 'acme/web' }
const engine = createEngine({ store: { type: 'fs', root: '/tmp/acme-web', specDir: 'specs-folder' } })
const bundle = await engine.exportScope()

// 1. Read the workflow policy that the host manages: after the replace, the configuration is the version of the repo.
const before = await host.dispatch({ ...who, argv: ['workflow-config', 'show', '--json'] })

// 2. Dry run: it writes nothing. Let an admin confirm the keys to delete (adminConfirms is your own function).
const plan = await host.importScope({ ...who, bundle, mode: 'replace', dryRun: true })
if (!(await adminConfirms(plan.removed))) return

// 3. Replace.
const report = await host.importScope({ ...who, bundle, mode: 'replace' })

// 4. Write back the policy keys that the host manages (here: tdd and audit).
for (const key of ['tdd', 'audit']) {
  await host.dispatch({ ...who, argv: ['workflow-config', 'set', key, String(before[key])] })
}
```

- **Show `removed` to a person.** It lists each key that the replace deletes: `changes/<name>/…` is a change, and `discussions/<name>.md` is a discussion. An admin cannot see the repo, and decides from this list. The scope can change between the dry run and the replace, so the report of the real run is the list of what was deleted.
- **You decide the policy keys.** The example writes back `tdd` and `audit`. Write back the keys that your host manages. When `locale`, `spec_locale`, or `conversation` reads as `null`, give an empty string to set it back to not set. The replace and the write-back are two commits: for a moment between them, the workflow configuration is the version of the repo.
- **To set the policy first and then import for the first time**, use the same example. The workflow configuration is a document of the scope. After an admin sets the policy, the scope is not empty, and the create mode refuses with `scope_not_empty`.

## <a id="skills"></a>Generate skill files

A skill file is a set of instructions that an AI agent reads. There are three cases:

- **Engineers who connect**: when their CLI runs `speclink update`, it gets the skills from your Server (`skills` of `createHost` selects which ones). You do nothing more.
- **An Agent next to the code**, with an engine from `createEngine`: use `engine.skills()`. See [Skills for an Agent next to the code](#engine-skills).
- **The Agent of the host**, on the side of the Server: use `skills.render` to generate the skill text, and give it to your Agent.

The table in [For an Agent tool](#agent-tool) compares the last two.

```js
skills.list() // [{ name: 'analyze', description: '…' }, …]

const skillMd = skills.render('propose', {
  target: 'neutral',
  invocation: 'tool-call',
  specInCheckout: false,
})
```

| Option | Values | Description |
| --- | --- | --- |
| `target` | `claude`, `codex`, `copilot`, `pi`, `cursor`, `neutral` | `neutral` is for custom tools: no `/speclink-` slash commands and no plan mode |
| `invocation` | `cli` (default), `tool-call` | `tool-call` writes each verb as "call the speclink tool with an argv array", for use with `agentTool`. `cli` writes shell commands |
| `specInCheckout` | `true` (default), `false` | Whether the spec folder is in the checkout where the skill is used. An embedded host and a remote project pass `false`: the skill then names no spec folder path and has no git step on spec files |
| `specDir` | string | The spec directory name in the skill text. The default is `speclink` |
| `toolName` | string | For `neutral` only: the tool name in the skill text. The default is `speclink` |
| `skills` | array of skill names | The skills that your Agent has, for example `['discuss', 'propose']` (`skills.list()` has the names). The skill text then has a `## Harness limits` section after the start. The section lists these skills and tells the model not to load another skill and not to tell the user to run one. When a step points to another skill, the model tells the user that an engineer does that step in a checkout of the code. The default is every skill, with no section |
| `checkout` | `true` (default), `false` | Whether your Agent has a checkout of the code and its git history. `false` adds an item to `## Harness limits`: the model skips the steps that read code files, search the code, or run a git command, checks facts only with speclink verbs, and says which steps it skipped. `false` also makes an omitted `specInCheckout` `false` |
| `gitHistory` | `true`, `false` | Whether your Agent can use git and its history. The default is the value of `checkout`. `false` with a checkout adds an item to `## Harness limits`: the model still reads and searches the code, but it skips the steps that run a git command, uses another way when a step names one, and says which steps it skipped. `false` does not change the default of `specInCheckout` |

The options `skills`, `checkout`, and `gitHistory` add the `## Harness limits` section. With the same `specInCheckout`, the rest of the text is the text that you get without them. One case changes more: `checkout: false` with `specInCheckout` omitted gives the rest of the text of `specInCheckout: false`. The item of `checkout: false` covers git too, so `gitHistory: false` with it adds no second item. Without `skills`, and with `checkout` and `gitHistory` omitted or `true`, the text is the same as before, with no section. These values throw, and nothing is rendered:

- `skills` is not an array of strings (a `skills` key that holds `undefined` throws too), is an empty array, has a name that `skills.list()` does not have (the message names it), or does not include the skill that you render.
- `checkout` is not a boolean (`'false'`, `null`, and a key that holds `undefined` throw too), or `checkout: false` comes with `specInCheckout: true` (the message says that the two options contradict).
- `gitHistory` is not a boolean (`'false'`, `null`, and a key that holds `undefined` throw too), or `checkout: false` comes with `gitHistory: true` (the message says that the two options contradict).

**Behavior change:** an option key that `skills.render` does not know throws. The message names the key and the valid keys. Before, `skills.render` ignored such a key, so a misspelled key (`skils`) had no effect and gave no error.

There is no option for a tool that asks the user a question. Each step that asks with `AskUserQuestion` also tells the model to ask the same question in plain text when the tool is not there.

The skill text from `skills.render` has two shared paragraphs before the steps: the conversation language and the conversation wording. The wording paragraph tells the model to run `workflow-config conversation` before its first message, and to use `plain` when that fails. Through your host, that verb gives the value of the scope. The raw text from `speclink instructions --skill <name>` has neither paragraph: a host that gives its Agent the raw text applies its own rule for the wording.

```js
// An Agent with five skills and no checkout of the code
const discussMd = skills.render('discuss', {
  target: 'neutral',
  invocation: 'tool-call',
  checkout: false, // specInCheckout is then false too
  skills: ['discuss', 'trace', 'propose', 'ingest', 'analyze'],
})
```

An Agent without a code checkout can use these skills: `discuss`, `propose`, `ingest`, `archive`, `improve`, `analyze`, `trace`, and `lookup`. `lookup` reads no code and runs no git, so with `checkout: false` the model skips none of its steps. The skills `apply`, `review`, `verify`, `quality`, `commit`, and the worktree skills need a code checkout. Leave them to the tools on the side of the engineers. Give the skills that your Agent has as `skills`, and pass `checkout: false`.

Some Agents get a copy of the code that they can read and search, but no tool that runs git (for example, a read-only copy of one commit). For such an Agent, leave `checkout` out and pass `gitHistory: false`:

```js
// An Agent that can read and search the code, but cannot run git
const traceMd = skills.render('trace', {
  target: 'neutral',
  invocation: 'tool-call',
  specInCheckout: false,
  gitHistory: false, // the model skips the git steps and still reads the code
  skills: ['discuss', 'trace', 'propose', 'ingest', 'analyze', 'config'],
})
```

Of these six skills, only `trace` has steps that run git. With `gitHistory: false`, the model answers from the discussions and the proposals when a change has no evidence, finds code with a keyword search and without `git log -S` and `git blame`, and says which git steps it skipped.

### <a id="engine-skills"></a>Skills for an Agent next to the code

`engine.skills(options)` gives all skills for the checkout of the engine. They are the skills, with the same text, that `speclink update` installs there for the same tool:

```js
const { version, source, skills } = await engine.skills()
// skills: [{ name: 'apply', description: '…', content: '---\nname: …' }, …], in the order of the names
```

The options only name the tool. The engine knows where the specs are, and it gives the worktree skills only when the `worktree` policy is on. It gives `analyze` only for the target `claude`; for another target, use `skills.render`:

| Option | Values | Description |
| --- | --- | --- |
| `target` | `neutral` (default), `claude`, `codex`, `copilot`, `pi`, `cursor` | `neutral` is for custom tools: no `/speclink-` slash commands and no plan mode |
| `invocation` | `tool-call` (default), `cli` | For `neutral` only. `tool-call` writes each verb as a call of the tool, for use with `engine.agentTool()`. `cli` writes shell commands. In `skills.render`, the default is `cli` |
| `toolName` | string | For `neutral` only: the tool name in the skill text. The default is `speclink`. Use 2 to 50 lower-case letters, digits, and single hyphens. The name of a built-in tool and `agents` (another name for `codex`) are refused |

An option that is not in the table, a value that is not a string (a key that holds `undefined` too), and `invocation` or `toolName` with another `target` are refused with `invalid_argv`. The engine then connects to nothing.

- **`source` and `version`**: `source` is `'server'` when the skills come from the Server that has the specs, and `'builtin'` when they come from this package. `version` is the version of the skills, not of the package. When the specs are on a Server, the Server decides which skills there are (`skills` of `createHost`). A Server from before this function has none to give, and then `source` is `'builtin'`.
- **A failure gives no skills.** When the Server cannot be reached or refuses, or when its answer has a skill without text or with a name that is not a skill name, the call is refused. It does not use the skills of the package in their place, because the version would change without a sign. The codes are those of `dispatch`.
- **The SDK does not install the skills and does not keep them.** It writes no file, and each call gets the skills again. Decide in your program how long you keep them.
- **The text comes from the Server that you give, and your Agent follows it.** Connect only to a Server that you trust.
- **When the Server is newer than the package**, a skill can name a verb that the package does not have, and `dispatch` refuses that verb with `invalid_argv`. Update `@speclink/engine` to the version of the Server.
- **`instructions --skill`**: the `apply` skill tells the model to run it for the test and security rules. `engine.dispatch` runs it.

## <a id="example"></a>Complete example

This example does all steps: the three store functions, the conformance tests, the host kit, the Agent tool, and one route. It does not repeat the three store functions. Save the `memoryStore` code from [Implement the three store functions](#store-port) as `memory-store.js`, and add the line `module.exports = { memoryStore }` at the end. Then save the code below as a second file in the same folder. It uses the built-in `http` module of Node. For Express, see [Serve the CLI and Speclink Desktop](#http-entry).

```js
const http = require('node:http')
const { createHost, runStoreConformance, agentTool, skills } = require('@speclink/engine')
const { memoryStore } = require('./memory-store')

// 1. The three store functions: memoryStore from memory-store.js (in memory; in production, make commit one database transaction).

// The parts of your system: fixed data replaces them here.
const ALICE = { id: 'u_42', displayName: 'Alice' }
const verifyToken = async (authorization) => (authorization === 'Bearer demo-token' ? ALICE : null)

async function main() {
  // 2. The conformance tests: make sure that the three functions obey the contract.
  let n = 0
  const probe = memoryStore()
  const report = await runStoreConformance({
    store: probe.store,
    newScope: () => `conformance-${++n}`,
    recordedEvents: probe.recordedEvents,
  })
  if (!report.passed) throw new Error('store port failed the conformance tests')

  // 3. The host kit: one for the full process.
  const { store } = memoryStore()
  const host = createHost({
    store,
    hooks: {
      async beforeCommand({ command, params }, { read }) {
        if (command !== 'archive') return
        if (typeof params.change !== 'string') return { allow: false, reason: 'Give the name of the change to archive' }
        const shown = await read(['show', params.change, '--json']).catch((err) => {
          if (err.code === 'not_found') return null // the engine gives its own error
          throw err
        })
        if (shown && !shown.landed) return { allow: false, reason: 'The code did not land, so the change cannot be archived' }
      },
      afterCommit({ scope, command, scopeVersion }) {
        console.log(`[${scope}] ${command} → version ${scopeVersion}`)
      },
    },
    scopes: async () => [
      {
        key: 'acme', name: 'Acme',
        repos: [{ key: 'web', name: 'Web', scope: 'acme/web', canWrite: true, canWritePolicy: true }],
      },
    ],
    authMethods: { methods: ['token'] },
  })

  // 4. The Agent tool: the model gives argv, and your session gives the identity and the scope.
  const speclinkTool = {
    name: agentTool.name,
    description: agentTool.description,
    inputSchema: agentTool.inputSchema,
    async handler({ argv, stdin }, session) {
      try {
        return await host.dispatch({ identity: session.user, scope: session.scope, argv, stdin })
      } catch (err) {
        return { error: err.message, code: err.code }
      }
    },
  }
  const session = { user: ALICE, scope: 'acme/web' }
  await speclinkTool.handler({ argv: ['new', 'change', 'add-auth'] }, session)
  const listed = await speclinkTool.handler({ argv: ['list', '--json', '--detail'] }, session)
  console.log(listed.changes.map((change) => change.name)) // [ 'add-auth' ]

  // The skill text for your Agent: verbs are tool calls, and the specs are not in a checkout.
  const proposeSkill = skills.render('propose', { target: 'neutral', invocation: 'tool-call', specInCheckout: false })
  console.log(`the propose skill has ${proposeSkill.length} characters`)

  // 5. One route: give all requests below /api/speclink/v1/ to the entry point.
  const server = http.createServer(async (req, res) => {
    const chunks = []
    for await (const chunk of req) chunks.push(chunk)
    const [path, query] = req.url.split('?')
    const answer = await host.handleRequest(
      { method: req.method, path, query, headers: req.headers, body: Buffer.concat(chunks) },
      await verifyToken(req.headers.authorization),
    )
    if (answer === null) {
      res.writeHead(404).end()
      return
    }
    res.writeHead(answer.status, answer.headers).end(Buffer.from(answer.body))
  })
  server.listen(8080, () => console.log('listening on http://127.0.0.1:8080'))
}

main().catch((err) => {
  console.error(err)
  process.exit(1)
})
```

Expected output:

```text
[acme/web] new-change → version 1
[ 'add-auth' ]
the propose skill has … characters
listening on http://127.0.0.1:8080
```

After the start, run `curl http://127.0.0.1:8080/api/speclink/v1/auth-methods` in a second terminal to see the login methods declaration (`{"methods":["token"]}`). To connect the CLI to this example, run `speclink link http://127.0.0.1:8080/api/speclink/v1/projects/acme --repo web` in a test folder. Then run `speclink auth login --pat` and paste `demo-token` as the access token. For the full connection steps, see [Remote getting started](remote-getting-started.md).

## <a id="limits"></a>Current limits

- There is no prebuilt package for musl Linux.
- When the specs are on a Server, you cannot read or change an item whose name, after it is decoded, is `.`, starts with `..`, or has a `/`, a `\`, or a control character (for example `a%2Fb`), or whose name is encoded more than five times. This is also so when the Server has that item.
- The result of `dispatch` has no specific TypeScript type. The [verb and flag contract](verb-contract.md) gives the shapes.

This section does not repeat the other limits of an embedded host: the verbs that need a checkout, no git access in the host kit, push events, a JavaScript store port example, custom artifact workflows, and more. The [known gaps](product-status.md#known-gaps) in the product status list them, with what to do today.
