Answer a question from the spec set — what the canonical specs say about a topic, and whether a change in flight is about to change it — and reply in the conversation with a source on every statement.

**Input**: A question after `/speclink:lookup` (e.g., `/speclink:lookup what do the specs say about OAuth login?`). The question names or implies a topic.

**Prerequisites**: This skill requires the `speclink` CLI. If any `speclink` command fails with "command not found" or similar, report the error and STOP.

**Read only.** This skill reads through speclink verbs and answers. It creates and changes no file and no record, and it does not read code: it answers what the specs say, not what the code does.

**Steps**

1. **List the changes in flight**

   Run `speclink list --json`. For every change keep its `name`, its `deltaCapabilities` (the capabilities its delta specs add or rewrite — the field may be absent or empty) and its `worktree` object when it has one.

2. **Match the question against names**

   Pull 2-5 keywords from the question; when the question is not in English, add the English terms (capability names are English kebab-case). Run `speclink list --specs --json` and match the keywords against the canonical capability names, and against the change names and `deltaCapabilities` from step 1. A capability is a candidate when its name matches, or when it is in the `deltaCapabilities` of a change whose name matches.

   - At least one name matches → continue with step 3.
   - No name matches → run `speclink list --specs --json --detail` and match the keywords against the purpose summary of each spec; a spec whose summary matches is a candidate. Run it only in this case: it returns the summary of every spec.

3. **Read the canonical specs**

   Take the candidates that `speclink list --specs --json` listed. A candidate that it did not list is a capability that a change creates: it has no canonical spec yet, and step 4 reads its delta. Order the listed ones: the names that match the most keywords first, ties in the order the command listed them. Read the first 3 with `speclink show <capability> --item-type spec` (naming the type keeps a same-named change from answering instead). Every other canonical candidate goes into the answer by name, as not read.

   No canonical candidate → skip this step.

4. **Read the in-flight deltas**

   For every change whose `deltaCapabilities` holds a candidate capability, run `speclink artifact cat specs/<capability> --change <name>`. Read at most 3 deltas, those on the capabilities you read in step 3 first; every other such change goes into the answer by name, as not read. When the list entry of the change carries a `worktree` object, run the command from its `worktree.path`: that copy is the one being worked on.

   A delta is a proposal, not a rule in effect: it becomes canonical when the change is archived.

5. **Search the discussions — only when the specs leave part of the question open**

   - Steps 3 and 4 answer the whole question → skip this step.
   - Otherwise → run `speclink discuss search <keyword>... --json`, then read at most 3 records with `speclink discuss show <slug>`, topic hits first; every other hit goes into the answer by its slug. Take decisions from the Conclusion of a record. A record without a Conclusion decides nothing: say that the topic is still under discussion.

6. **Compose the answer**

   Reply in the conversation. Put every statement in one of three source classes and name its source:

   | Source | What to say about it | What to name |
   | --- | --- | --- |
   | canonical spec | in effect | the capability and the requirement title |
   | change in flight | not in effect yet — it becomes canonical when the change is archived | the change and the capability |
   | discussion | decided, not written into a spec yet | the slug |

   - The canonical spec and a delta differ on the same point → give both: the rule now, and what it becomes when that change is archived.
   - No canonical spec covers the topic, and a change in flight does → start the answer with one sentence that says no canonical spec covers it yet, then give what the change proposes as not in effect.
   - A statement you cannot source → leave it out. Do not fill a gap from code, from general knowledge or with a guess.
   - A `speclink` command failed → name the command and its error message, and say which part you did not check. Do not report that part as "not covered".
   - Nothing answers the question → say that you found nothing, and list what you searched: how many canonical specs you compared the keywords against, the changes in flight you looked at (or that there are none), and the keywords of the discussion search.
   - Never say that the specs do not cover a topic, or that a document is not a canonical spec, before step 2 listed the canonical specs.

**Output**

```
## <topic>

**In effect (canonical specs)**
- <statement> — `<capability>`: <requirement title>

**Not in effect yet (changes in flight)**
- <statement> — change `<name>`, `<capability>`

**Decided, not in a spec yet (discussions)**
- <statement> — discussion `<slug>`

**Searched**: <N> canonical specs compared · changes: <names, or none> · discussions: <keywords, or not searched>
**Not read**: <names past a limit, or none>
```

Leave out a section that has no statement. When nothing answers the question, write the heading, one sentence that says so, and the `**Searched**` line.

**Related skills** (suggestions only — this skill never starts another skill)

- How a capability came to be, or why it is designed this way → `/speclink:trace`.
- A guided walk through how to operate the system → `/speclink:manual`.

**Guardrails**

Check these before you answer:

- [ ] Every statement names its source and sits in the right class; no delta and no discussion is presented as a rule in effect.
- [ ] `speclink list --specs --json` ran before any sentence about what the specs do not cover.
- [ ] At most 3 specs, 3 deltas and 3 discussion records were read; everything past a limit is named as not read.
- [ ] The answer lists what was searched.
- [ ] No file and no record was created or changed, and no code was read.
