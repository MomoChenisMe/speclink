**A cut that has to wait.** `/speclink:propose` writes every cut without the marker in one run. Mark a cut only when its content cannot be written yet, with an indented sub-point in that cut's details: `- **Waits for**: <what it waits for>`.

- Mark it when its content depends on the result of a measurement that is not made yet, on what the user decides after trying an earlier cut, or on the release of an outside package or service. Mark it too when the user asked to see the proposals of the first cuts before the later ones are written: name the cuts the user has to see.
- Do not mark it when it can only start after an earlier cut is finished, when it changes a file that an earlier cut also changes, or when it changes a requirement that an earlier cut also changes. Write that as an ordinary detail of the cut.

When you present the conclusion, list the cuts that wait and what each waits for; no cut waits → do not mention waiting. Once the condition is met, the user runs `/speclink:propose --from-discussion <slug>` and names that cut. Do not re-conclude the discussion to remove the marker.
