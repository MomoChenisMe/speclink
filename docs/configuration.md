# Configuration

[繁體中文](configuration.zh-TW.md) · **English**

Speclink keeps settings in three layers. Workflow policy lives in `speclink/config.yaml` and travels with the specs. The AI tools and the remote connection of this checkout live in `.speclink.yaml`. Sign-in credentials live at the user level and never enter the project. Environment variables can override policy for one run.

## <a id="layers"></a>Where settings live

| Location | Contents | Read by | In version control |
| --- | --- | --- | --- |
| `speclink/config.yaml` | Workflow policy: `schema`, `locale`, `spec_locale`, `tdd`, `audit`, `worktree`, `conversation`, `context`, `rules`, `review`, `subagent_model` | The CLI and the desktop app; skills get the effective values through `speclink instructions`, and the conversation wording through `speclink workflow-config conversation` | Yes |
| `.speclink.yaml` | The binding of this checkout: `tools`, `spec_dir`, `remote` | The CLI and the desktop app | Yes (it holds no credentials) |
| `.speclink/` | Local work data: snapshots for archive and the quality stations, records of generated tool files, the read-only content snapshot of a remote project | The CLI and the desktop app | No (`speclink init` adds it to `.gitignore`) |
| User config directory | `credentials.yaml` (the CLI stores an access token here when this computer has no keychain), `skill-notice.json` (the state file of the CLI skill-version reminder), `schemas/` (user-level custom schemas), `config.yaml` (the key-value store of `speclink config`) | The CLI and the desktop app | No |
| System keychain | Browser-login and device-login credentials, and access tokens (PATs) that the CLI and the desktop app store | Shared by the CLI and the desktop app | No |
| `SPECLINK_*` environment variables | Overrides for one run | The CLI and the Node SDK | No |

The user config directory is here:

- macOS: `~/Library/Application Support/speclink/`
- Linux: `$XDG_CONFIG_HOME/speclink/`, or `~/.config/speclink/` when `XDG_CONFIG_HOME` is not set
- Windows: `%USERPROFILE%\AppData\Roaming\speclink\`

The desktop app keeps its UI language and its server list in its own app folder. It keeps credentials in the system keychain. None of these go into the project.

In the desktop app, Settings opens in settings mode. The left column lists the categories: General, Updates, CLI, and Servers under Application, and About Speclink under About. The General and CLI pages keep their values on this computer. The Servers page manages the list of server connections.

![Settings mode in the desktop app, with the category column on the left and the General page](assets/screenshots/en/desktop-settings.png)

Use these three rules to place a new setting:

- A setting that changes what the workflow produces (language, TDD, audit, the worktree flow) is **policy**. Put it in `speclink/config.yaml`, so the whole team reads the same values.
- A setting that concerns only this checkout (AI tools, remote connection) goes in `.speclink.yaml`.
- A personal or CI difference uses an environment variable and changes no file.

`speclink config` and `speclink workflow-config` are different commands. `speclink config` manages generic keys in the user-level `config.yaml`, and no other Speclink command reads that file. Always use `speclink workflow-config` to change workflow policy.

## <a id="resolution"></a>Resolution order

Speclink checks the layers from top to bottom. The first layer with a value wins:

| Order | Source | Notes |
| --- | --- | --- |
| 1 | `SPECLINK_LOCALE`, `SPECLINK_SPEC_LOCALE`, `SPECLINK_TDD`, `SPECLINK_AUDIT`, `SPECLINK_WORKTREE`, `SPECLINK_CONVERSATION` | Boolean variables accept only `true` / `false` (any case). Speclink treats `1`, `yes`, and an empty value as unset and checks the next layer. `SPECLINK_CONVERSATION` accepts only `plain` / `technical` (any case); Speclink treats any other value as unset |
| 2 | `speclink/config.yaml` | The project values |
| 3 | Built-in defaults | `locale` and `spec_locale` are English. `tdd`, `audit`, and `worktree` are off. `conversation` is `plain`. `schema` is `spec-driven` |

Three more points:

- Policy keys in `.speclink.yaml` (`locale`, `tdd`, and so on) have no effect and show no warning. Move them to `speclink/config.yaml` with the same values.
- Environment variables affect only the CLI and the Node SDK on your machine. In remote mode, the server makes the instructions from the team policy, so a local variable cannot override team policy. `SPECLINK_CONVERSATION` is the exception: in remote mode, `speclink workflow-config conversation` reads the server copy and then applies the variable on the computer that runs the CLI, because the wording is a personal choice.
- Only the `worktree` key in `speclink/config.yaml` decides whether the two worktree skills exist. `SPECLINK_WORKTREE` does not change skill files.

The remote connection has two more orders:

- **Connection URL**: `SPECLINK_STORE_URL` comes first, then `remote.url` in `.speclink.yaml`. Only a `remote:` section in `.speclink.yaml` turns on remote mode. `SPECLINK_STORE_URL` never turns a local project into a remote one. If the `remote:` section exists but neither source gives a URL, the command fails. It does not fall back to local mode.
- **Credentials**: Speclink checks `SPECLINK_TOKEN`, then the browser login or device login in the keychain, then an access token in the keychain, then the user-level `credentials.yaml`. Credentials are keyed by the server root: the part of the connection URL before `/api/speclink/v1`. For a server at the root of a domain, the server root is the origin (`scheme://host:port`). For a server below a path prefix, the server root also has that prefix, for example `https://host.example.com/team`. All projects on one server share one login. Two servers on one hostname with different path prefixes each have their own login. `speclink auth status` shows which layer it uses.

## <a id="workflow-config"></a>Change workflow policy

Use `speclink workflow-config`. In local mode it changes `speclink/config.yaml`. In remote mode it changes the copy on the server.

| Subcommand | What it does |
| --- | --- |
| `show [--json]` | Shows the values in the file. It does not apply environment variables |
| `conversation [--json]` | Shows the effective conversation wording, `plain` or `technical`, with `SPECLINK_CONVERSATION` applied. Skills run it before they talk to you |
| `set <key> <value>` | Sets one of `locale`, `spec_locale`, `tdd`, `audit`, `worktree`, `conversation` |
| `context --stdin` | Replaces `context` with the stdin text. Whitespace-only input removes the key |
| `rules <artifact> --stdin` | Replaces the rules of one artifact with stdin, one rule per line. Blank lines are skipped. Empty input removes the section. `<artifact>` must be an artifact id of the current schema |
| `review <list> --stdin` | Replaces one list of project review rules with stdin, one rule per line. Blank lines are skipped. Empty input removes the list. `<list>` is `critical`, `warning`, or `suggestion` |
| `review baseline <mode>` | Sets whether the review station also checks its 12 built-in code smells. `<mode>` is `extend` (the default, which removes the key) or `replace` |
| `subagent-model <station> <tool> <model>` | Sets the model that the sub-agents of one quality station use in one AI tool. `<station>` is `review` or `verify`. `<tool>` is a kebab-case tool name, such as `claude` or `codex`. An empty `<model>` (`""`) removes the setting, and the sub-agents use the main conversation's model again |
| `subagent-model choices <tool> --stdin` | Replaces the custom model list of one AI tool with stdin, one name per line. Blank lines are skipped. Empty input removes the list |

Write rules:

- `locale` accepts only `tw`, `ja`, `en`. `spec_locale` also accepts `auto` (follow `locale`). Case must match. A display name such as 「繁體中文」 is rejected, and the error lists the valid codes.
- `tdd`, `audit`, and `worktree` accept only `true` / `false`. A `false` value (or an empty `locale`) removes the line, so the default applies again.
- `conversation` accepts only `plain` / `technical`. Case must match. An empty value removes the line, so `plain` applies again. A `plain` value keeps the line.
- A write checks only the value that it changes. If a person edited the file and wrote a value that Speclink does not know (for example `conversation: casual`), Speclink reads that key as not set, and a write of a different key keeps the value as it is. `set` does not accept such a value for the key itself: run `set` with a valid value or an empty value to correct it. This rule applies to `locale`, `spec_locale` and `conversation`.
- All write subcommands accept `--dry-run`. It prints the diff and writes nothing. The diff compares the old and new text line by line. Only the lines that are removed, added, or moved get `-` or `+`. The other lines in the changed range show as context, also when they are between two changes. Up to three unchanged lines before and after that range are also shown.
- A `review` write replaces the whole `review` block. `extend` writes no `baseline` key, an empty list removes its key, and a block with nothing left is removed. Comments inside the `review` block are not kept.
- After a `review` or `subagent-model` write, the command checks the skill files in your local project. If they are older than the engine, the write still succeeds, but stderr shows a warning that tells you to run `speclink update`. An older skill may not apply the review rules or the sub-agent model.
- The `review` block is strict. An unknown key (a typo such as `critcal`), a `baseline` other than `extend` or `replace`, or a list entry that is not a string makes the file unparseable. Every command that reads the file then fails and names the key, until you correct it.
- A `subagent-model` write replaces the whole `subagent_model` block. A station or a list with nothing left is removed, and a block with nothing left is removed. Tool names are written in alphabetical order. Comments inside the block are not kept. A write that changes nothing (for example, removing a setting that is not there) leaves the file as it is and prints `unchanged`.
- The `subagent_model` block is strict in the same way. An unknown key (a typo such as `reveiw`), a tool name that is not kebab-case or that appears twice in one map, or a value that is not a string makes the file unparseable. Model names are not checked: when a tool does not know a name, the quality station stops at the step that sends its sub-agents and shows the tool's error.
- A write changes only the target lines. All other content and comments stay as they are. If the file cannot be parsed, reads and writes both fail, so your content stays safe.
- A `worktree` change also adds or removes the two worktree skills of this checkout. You cannot change `worktree` from `true` to `false` while a worktree is still open. The command lists those worktrees. Close them with `speclink-worktree-merge` first. Remote mode works in the same way, but it sees only the worktrees of this checkout: see [a change of the worktree policy](verb-contract.md#remote-worktree-policy).
- In remote mode, a write fails if another person writes at the same time. Run the command again; it never overwrites the other write. The command also fails when you are offline or your credential is not valid. Nothing is queued.

```bash
speclink workflow-config set tdd true --dry-run   # look at the diff first
speclink workflow-config set tdd true             # then write
cat CONTEXT.md | speclink workflow-config context --stdin
```

Run the first line in a project right after `speclink init`. **Expected output**:

```text
--- a/speclink/config.yaml
+++ b/speclink/config.yaml
@@ -1,5 +1,7 @@
 schema: spec-driven
 
+tdd: true
+
 # Workflow policy (optional)
 # Personal/CI overrides: SPECLINK_LOCALE, SPECLINK_SPEC_LOCALE, SPECLINK_TDD, SPECLINK_AUDIT, SPECLINK_WORKTREE, SPECLINK_CONVERSATION
 #
```

`workflow-config set` does not accept `schema`. To change the schema, use one of these:

- Edit the `schema:` line in `speclink/config.yaml`.
- Run `speclink schema init <name> --default`. It makes a new custom schema and sets it as the project default.
- Use the Workflow page in **Project Settings** of the desktop app.

**Project Settings** in the desktop app changes the same file with the same rules. Its **Quality gates › Sub-agent models** page changes the same `subagent_model` block. The built-in `speclink-config` skill collects `context` and `rules` from your code. It shows you the diff and writes only after you approve. It shows all policy fields, `worktree` included, in one table with their current values, and asks only whether you want to change any of them. Review rules are optional: you can leave them not set, add them to the built-in checks (`extend`), or use them in place of the built-in checks (`replace`). You can give the skill a list of reminders, pasted or as a file path. For each reminder, it decides whether it goes into a review rule, a rule for one artifact (`rules`), or neither, and tells you why. It takes review rules only from you, never from your code.

The review station applies the `review` block only with a CLI and skill files of this version or later. Run `speclink update` after you upgrade. An older CLI skips the block.

The review and verify stations read `subagent_model` when they run, through `speclink workflow-config show --json`. A change to it takes effect without `speclink update`, but skill files from an older version do not read it: run `speclink update` after you upgrade. When a tool cannot give its sub-agents a model, the station uses the main conversation's model and says so. Codex can do it only when `expose_spawn_agent_model_overrides = true` is set in `~/.codex/config.toml`.

### <a id="conversation"></a>How skills talk to you

The `conversation` key sets how the skills talk to you:

- `plain` (the default): the skills say what a thing does and what changes for you. They leave out names from inside the program, such as function names, file paths, and tag syntax. They still name a command that you type, a name that you see on screen, a word that you used first, and a file that you open yourself.
- `technical`: the skills use the program's names.

The key changes only what the skills say to you. Documents, records, and tickets keep the exact names: with `plain`, the file paths and function names that a skill leaves out of the conversation still go into the record wherever a step asks for evidence or a location. `plain` drops no question and no reported fact.

A project that does not set the key gets `plain`. So after you update to this version and run `speclink update`, the skills talk to you in plain words. To get the technical wording back, run one command:

```bash
speclink workflow-config set conversation technical
```

You can also change it in the desktop app: use the **Conversation wording** row of the **Output policy** card, on the **Workflow** page of **Project Settings**. There, **Plain** is the same as not setting the key: a save removes the `conversation` line, also a line that says `plain`. The effective value does not change.

To change it for yourself only, set `SPECLINK_CONVERSATION=technical` and change no file. In remote mode, the key comes from the server copy and the variable comes from the computer that runs the CLI. The skills read the value each time they run, so a change takes effect without `speclink update`. If they cannot read it (for example, when you are offline), they use `plain`. In a conversation, you can also ask for a different wording; that applies to that conversation only.

## <a id="tools"></a>AI tools and custom tools

The `tools` list in `.speclink.yaml` decides which AI tools get skill files:

| Value | Skill file location |
| --- | --- |
| `claude` | `.claude/skills/` |
| `codex` (`agents` is an alias) | `.agents/skills/` |
| `copilot` | `.github/skills/` |
| `pi` | `.pi/skills/` |
| `cursor` | `.cursor/skills/` |
| A custom tool descriptor | The `skills_dir` of the descriptor |

GitHub Copilot also reads `.claude/skills/` and `.agents/skills/`, but it reads `.github/skills/` first. Thus, when you select `copilot`, Copilot uses the skills that Speclink writes for it. pi also reads `.agents/skills/`, but it reads `.pi/skills/` first and keeps the first skill that it finds for each name. Thus, if you select both `codex` and `pi`, pi shows one warning for each skill with the same name when it starts, and it uses the pi version. pi reads project skills only in a trusted project. Cursor also reads `.agents/skills/`, `.claude/skills/`, and `.codex/skills/`.

After you change `tools`, run `speclink update`. A new tool gets its skill files. For a tool that you remove, Speclink deletes its `speclink-*` skill directories and any directory that becomes empty. When you select built-in tools on the **AI tools** page of **Project Settings** in the desktop app, the app does the same sync.

After you upgrade to a version that supports pi and Cursor, if `tools` does not list `pi` or `cursor`, the first sync deletes the directories whose names start with `speclink-` under `.pi/skills/` and `.cursor/skills/`, as it does for any tool that you remove. This includes directories that you put there by hand. To keep them, add `pi` or `cursor` to `tools`.

The skills directory of a selected tool cannot share one directory with another tool through a symlink (for example, `.cursor/skills` linked to `.claude/skills`). The two tools would overwrite or delete each other's skills, so the sync stops with a one-line error before it writes any file. Remove the link, or deselect one of the tools. A symlink to a shared folder outside the project is not affected.

Use a descriptor to connect any other AI tool:

```yaml
tools:
  - claude
  - name: my-harness
    skills_dir: .my-harness/skills
    invocation: tool-call
```

| Field | Required | Rules |
| --- | --- | --- |
| `name` | Yes | kebab-case, 2–50 characters of `a-z`, `0-9`, `-`. It cannot be `claude`, `codex`, `agents`, `copilot`, `pi`, or `cursor` |
| `skills_dir` | Yes | A relative path inside the project root. It cannot leave the project, cannot be the project root itself, and cannot be `.claude/skills`, `.agents/skills`, `.github/skills`, `.pi/skills`, or `.cursor/skills` (in any letter case) |
| `invocation` | No | `cli` (default): skills say "run `speclink <verb>`". `tool-call`: skills say "call the speclink tool with an argv array" |
| `instructions_file` | No, deprecated | Speclink writes nothing to it. `speclink update` uses it only to remove an old `SPECLINK` block. If you keep it, stderr shows a one-line deprecation notice |

If a field is not valid, the command prints one error line that names the field and exits non-zero. Skills for a descriptor have no `/speclink-` slash commands and do not mention plan mode. The built-in claude, codex, copilot, pi, and cursor output does not change.

Old versions accepted a descriptor named `copilot`, or a descriptor with `skills_dir` set to `.github/skills`. After you upgrade, `speclink update` rejects such a descriptor and exits non-zero. Remove the descriptor and add `copilot` to `tools`. The same applies to a descriptor named `pi` or `cursor`, or a descriptor with `skills_dir` set to `.pi/skills` or `.cursor/skills`: remove the descriptor and add `pi` or `cursor` to `tools`.

## <a id="remote"></a>Remote projects

One Server holds the specs of a remote project. Each setting keeps its layer. Only the location of the specs moves to the Server:

- `speclink link <url> --repo <name>` writes a `remote:` section (`url` and `repo`) into `.speclink.yaml`. `speclink unlink` removes it. With this section, the checkout is a remote project.
- Workflow policy lives on the Server. `speclink workflow-config` reads and writes the Server copy, and the local `speclink/config.yaml` has no effect.
- The Server supplies the skill files. `speclink update` gets the skills for the tools in `tools` from the Server, and their version follows the Server. If the Server declares no skills, the CLI uses its own templates and says so on stderr.
- `.speclink/context/` is a read-only snapshot of the remote content. Do not edit it: the next `speclink instructions apply` finds the edit, downloads the content again, and replaces your edit. The same command refreshes it.
- No credential goes into a project file, so you can safely commit `.speclink.yaml`.
- The CLI and Speclink Desktop use the trust store of the operating system to check the TLS certificate of the Server and of its login service. If a CA of your organisation issued the certificate, install that CA into the trust store of the operating system. Speclink has no setting for an additional CA and no setting that skips the check. If the operating system supplies no CA at all (for example, a small Linux container without the CA certificates package), the client uses its built-in list of public CAs.

[Remote Getting Started](remote-getting-started.md) shows how to start the demonstration server, the three login methods, how to get the skills, and how to recover from a lost connection. It also lists the environment variables for the demonstration server, such as `SPECLINK_PORT`.

### The CLI skill-version reminder

The skills of a remote project come from the Server. When the skill templates in the CLI are older than those of the Server, the CLI reminds you to update Speclink:

- **When it appears**: You run a verb in a remote project, and the skill template version of the CLI is older than the version that the Server declares. stderr then shows one more line with the two versions and the ways to update:

  ```text
  speclink: this CLI's skill templates (v1.57.0) are older than this server's (v1.58.0) — update Speclink: npm i -g @speclink/cli, brew upgrade speclink, the install script, or the desktop app's updater
  ```

- **How often**: At most once a day for each Server. The day is the local date of this computer.
- **It does not block**: The command completes as usual. stdout, the `--json` output, and the exit code do not change. The CLI does not update itself.
- The CLI shows no reminder when the Server declares no skill version. `speclink update` does not show this line either, because its output already has the source and the version of the skills.

The state file of the reminder is `skill-notice.json` in the user config directory (on macOS, `~/Library/Application Support/speclink/skill-notice.json`; for the other platforms, see [Where settings live](#layers)). It records the date of the last reminder for each Server address. It holds no credential. If you delete it, the reminder appears one more time that day. If the CLI cannot read or write this file, it shows no reminder and no error.

## <a id="free-fields"></a>Free fields

Free fields are keys and values that you attach to a change or a discussion record, for example a ticket number. Speclink only stores them and reads them back. It makes no decision from them. Do not put a secret in a free field.

- Set fields at creation: `speclink new change <name> --field <key>=<value>` and `speclink discuss new <topic> --field <key>=<value>`. You can repeat `--field`.
- Change fields later: `speclink change field set <name> <key>=<value>...` and `speclink change field unset <name> <key>...`. For a discussion record, use `speclink discuss field set` and `speclink discuss field unset`.
- The value is all the text after the first `=`.

| Item | Rule |
| --- | --- |
| Key | Starts with a lowercase letter. After that, only `a-z`, `0-9`, `_`, `.`, and `-`. At most 64 characters |
| Value | One line of text, at most 1024 bytes, with no control characters (a line break is a control character) |
| Count | At most 32 keys for one change or one discussion record |

If a field breaks a rule, the command exits non-zero and writes nothing. The error message names the key and never the value.

A local project keeps free fields in a `fields:` block, in the `.meta.yaml` of the change and at the top of the discussion record. A remote project keeps them on the Server. Speclink checks the rules only on a write: it still reads the content that you put into a `fields:` block by hand. With an old Server that does not support free fields, the creation succeeds, but stderr warns that the Server did not keep the fields.

You cannot change the free fields of an archived change or discussion record, and no verb searches by field yet. See the [known gaps](product-status.md#known-gaps).

## <a id="reference"></a>Key reference

### `speclink/config.yaml`

| Key | Values | Default | Use |
| --- | --- | --- | --- |
| `schema` | A schema name | `spec-driven` | The workflow schema for new changes (which documents, in which order) |
| `locale` | `tw`, `ja`, `en` | English | The language of AI-generated documents and reports; review and verify also present their results in it. Otherwise the agent talks to you in your own language |
| `spec_locale` | `tw`, `ja`, `en`, `auto` | English | The language of spec files. `auto` follows `locale`. The `locale` field of `speclink instructions specs` gives the resolved spec language (English when this key is not set, the `locale` value for `auto`), and skills write specs in that language. Requirement and scenario names are written in this language too. A name that points at the canonical spec (a requirement name under MODIFIED or REMOVED, the old name of a RENAMED entry, a scenario name carried over) keeps the canonical spec's wording, and the instruction from `speclink instructions specs` states this rule |
| `tdd` | `true` / `false` | `false` | Write a failing test first, then the code (red to green) |
| `audit` | `true` / `false` | `false` | Run a sharp-edges security check on new APIs and parameter handling |
| `worktree` | `true` / `false` | `false` | Turn on the parallel worktree flow and make the two worktree skills |
| `conversation` | `plain`, `technical` | `plain` | How the skills talk to you: `plain` leaves out names from inside the program, `technical` uses them. It changes only what the skills say to you, not documents or records. See [How skills talk to you](#conversation) |
| `context` | Multi-line text | None | Project background that the AI gets when it writes artifacts |
| `rules` | Artifact id → list of rules | None | Writing rules for each artifact |
| `review.baseline` | `extend`, `replace` | `extend` | Whether the review station checks its 12 built-in code smells plus the project rules (`extend`), or the project rules only (`replace`) |
| `review.critical`, `review.warning`, `review.suggestion` | Lists of rules | None | Project review rules for the Standards axis of the review station. The list a rule is in sets the severity of a violation |
| `subagent_model.review.<tool>`, `subagent_model.verify.<tool>` | A model name | None (the main conversation's model) | The model of the review station's two sub-agents, or of the verify station's sub-agent, when the station runs in that AI tool. `/speclink-quality` uses the same two values. Claude Code takes `sonnet`, `opus`, `haiku`, and `fable` |
| `subagent_model.choices.<tool>` | A list of model names | None | The project's custom model list for one AI tool. `speclink workflow-config show --json` returns it together with the built-in list |

Speclink ignores other keys.

### `.speclink.yaml`

| Key | Values | Default | Use |
| --- | --- | --- | --- |
| `spec_dir` | A relative path | `speclink` | The spec directory, relative to the project root. Without it, a project that an older version created with only `openspec/` keeps reading `openspec/` until `speclink update` moves it to `speclink/`. The move and the OpenSpec import never write this key. A project that sets this key is never moved automatically. Speclink does not check this value today; see the note below the table |
| `tools` | A list | None | AI tools that get skill files: `claude`, `codex`, `copilot`, `pi`, `cursor`, or custom tool descriptors |
| `remote.url` | A URL | None | The connection URL of the remote project (project-scoped URL) |
| `remote.repo` | A name | None | The registered name of this repo in the remote project. A project with one repo can leave it out |

Today, Speclink does not check `spec_dir` for absolute paths or `../`. If the value is an absolute path, or if it uses `../` to point outside the project root, the behavior is undefined: Speclink does not guarantee that such a spec directory works. The one exception is `engine.exportScope()` of the Node SDK: it refuses such a value. See [Export a local project](sdk-node.md#export-local). Use only a relative path inside the project root. A spec directory outside the checkout is not supported yet. See the [known gaps](product-status.md#known-gaps).

### Environment variables

| Variable | Values | Effect |
| --- | --- | --- |
| `SPECLINK_LOCALE` | A language code | Overrides `locale` |
| `SPECLINK_SPEC_LOCALE` | A language code or `auto` | Overrides `spec_locale` |
| `SPECLINK_TDD` | `true` / `false` | Overrides `tdd` |
| `SPECLINK_AUDIT` | `true` / `false` | Overrides `audit` |
| `SPECLINK_WORKTREE` | `true` / `false` | Overrides `worktree`. It does not change which skill files exist |
| `SPECLINK_CONVERSATION` | `plain` / `technical` (any case) | Overrides `conversation`. In remote mode, the CLI reads it on your computer |
| `SPECLINK_STORE_URL` | A URL | Replaces `remote.url`. It never turns a local project into a remote one |
| `SPECLINK_TOKEN` | An access token | The remote credential. It comes before the keychain and `credentials.yaml`, so it suits CI |
| `SPECLINK_TERMINAL_REPORT` | `true` / `false` | `false` stops the CLI from labeling its Herdr terminal with the change or discussion it works on. Unset or any other value keeps the report on |
