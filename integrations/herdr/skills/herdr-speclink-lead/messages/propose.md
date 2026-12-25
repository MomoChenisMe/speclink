# {{discussion}}: write the proposals that are left

The command above runs `/speclink-propose` for the discussion {{discussion}}. The main folder is yours alone until you report. Do all of this in one go, then report and stop.

1. Write every cut that is not a change yet and has no `**Waits for**` line, in this one run. Leave the cuts with that line: the user decides about them.
2. `speclink validate` passes for each change.
3. Commit the new change folders and the record of the discussion, and nothing else. The message follows the rules of the project. Do not push.

Do not implement anything.

**Questions of the skill, answered**

| Question | Answer |
| --- | --- |
| Which discussion, and how many cuts | {{discussion}}, and all that do not wait |
| Two ways are possible and the conclusion does not say which | The one closest to the conclusion. Name it in the report |
| The conclusion contradicts the specs or itself | Ask |

**Report**

- each new change, one line on what it does and which change it waits for
- the commit
- the cuts that are left, and what each waits for
- what you decided that the conclusion does not say
