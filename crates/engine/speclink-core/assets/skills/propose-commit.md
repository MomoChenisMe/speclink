{{#SPEC_IN_CHECKOUT}}
    **Then ask once whether to commit the documents**, after the landscape check and before the Next steps. One question covers every change of this run. The workspace has no git, no change of this run is finished, or nothing of this run is uncommitted → skip it.

    1. Sort the uncommitted files (`git status --porcelain --untracked-files=all`). To commit: the documents of the changes this run finished, and the record of the source discussion. Not included, and shown as such: the documents of a change that is not finished, every other discussion record and every other file.
    2. Output both lists and the full commit message as visible text before you ask.
       - **Subject**: {{COMMIT_SUBJECT}} Several changes → the summary says in one sentence what they do together, and the subject without a convention is `speclink(<discussion-slug>): <summary>`.
       - **Body**: the body that the convention asks for, if any, then one `Change: <change-name>` line for each change.
    3. Ask with the **AskUserQuestion tool** (not available → as plain text, and wait): **Commit the documents**, or **Leave them uncommitted**.
    4. The user picks the commit → `git add` each listed file on its own, then commit those files alone with `git commit -m "<message>" -- <the listed files>`, and show the commit. Do not push, and do not run `speclink change landed`: no code landed. The commit fails → report git's message word for word; the documents stay in the workspace.

    After either answer, present the Next steps. Do not ask whether to start the implementation. A change of this run is not finished → say that its documents are only in this checkout, while the discussion record already names it: finish it and commit it here before anyone goes on with the discussion in another checkout.
{{/SPEC_IN_CHECKOUT}}
{{^SPEC_IN_CHECKOUT}}
    The documents are on the Server, not in this checkout: there is nothing to commit, so do not offer it.
{{/SPEC_IN_CHECKOUT}}
