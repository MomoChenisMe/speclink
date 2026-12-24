//! Merge-time check of the quality stamps (change-diff-scope spec, "合併時核對
//! 章涵蓋的檔案"): given what the stamps cover and the two commits of a rebase,
//! say for each file whether the stamp still stands.
//!
//! This module reads git and the work tree and writes nothing. The stamps are
//! updated by `speclink_core::station::carry`, which reads neither.

use std::collections::{BTreeMap, BTreeSet};

use anyhow::{bail, Result};
use speclink_core::station::{content_fingerprint_bytes, CarryFile, CarryStation, CarryStatus, CarryVerdicts};
use speclink_core::util::read_bytes_opt;
use speclink_core::workspace::Workspace;

use crate::change_diff::{git_bytes, is_ancestor_of_head, resolve_rev, split_scope};

/// The verdicts of one check for each station; `head` is the commit all of them
/// were read at.
pub struct Assessment<'a> {
    pub head: String,
    pub stations: Vec<CarryVerdicts<'a>>,
}

/// Judge every file the stations cover after a rebase, and every file the change
/// edits only since the rebase. `base_rev` is the main
/// branch's commit the work now sits on, `stamped_rev` the commit whose content
/// was stamped.
///
/// The checks come first, and any of them failing is an error with no verdict:
/// both revs name a commit and the base is under HEAD; the stamped commit has
/// the content the stamps recorded; every file is committed.
pub fn assess<'a>(
    ws: &Workspace,
    base_rev: &str,
    stamped_rev: &str,
    stations: &'a [CarryStation],
) -> Result<Assessment<'a>> {
    let points = Points::resolve(ws, base_rev, stamped_rev)?;
    ensure_stamped_content(ws, &points, stamped_rev, stations)?;
    let head = committed_head(ws, stations)?;
    let newly_edited = points.newly_edited(ws)?;
    // Both stations usually cover the same files: ask git once for each.
    let mut same_edit: BTreeMap<&str, bool> = BTreeMap::new();
    let mut judged = Vec::new();
    for station in stations {
        let mut files = Vec::new();
        let mut paths = covered(station);
        for path in &newly_edited {
            paths.entry(path).or_insert(None);
        }
        for (path, recorded) in paths {
            let content = read_bytes_opt(&ws.root.join(path));
            let hash = content.as_deref().map(content_fingerprint_bytes);
            let rechecked = station.ticket.as_ref().is_some_and(|t| t.paths.iter().any(|p| p == path));
            let status = if hash.is_some() && hash.as_deref() == recorded {
                CarryStatus::Unchanged
            } else if rechecked {
                CarryStatus::Rechecked
            } else if recorded.is_none() {
                // Newly edited, and this station has not looked at it.
                CarryStatus::Changed
            } else {
                let same = match (same_edit.get(path), &content) {
                    (Some(same), _) => *same,
                    // No content to take a fingerprint of, or no lines to compare.
                    (None, None) => false,
                    (None, Some(bytes)) if bytes.contains(&0) => false,
                    (None, Some(_)) => points.same_edit(ws, path)?,
                };
                same_edit.insert(path, same);
                if same { CarryStatus::SameEdit } else { CarryStatus::Changed }
            };
            files.push(CarryFile { path: path.to_string(), status, hash });
        }
        judged.push(CarryVerdicts { station, files });
    }
    Ok(Assessment { head, stations: judged })
}

/// The files of one station in path order, each with the fingerprint its stamp
/// recorded; a file only the ticket covers has none.
fn covered(station: &CarryStation) -> BTreeMap<&str, Option<&str>> {
    let ticket = station.ticket.iter().flat_map(|t| t.paths.iter().map(|p| (p.as_str(), None)));
    ticket.chain(station.scope.iter().map(|e| (e.path.as_str(), Some(e.hash.as_str())))).collect()
}

/// The three commits of the comparison, resolved to SHAs.
struct Points {
    base: String,
    stamped: String,
    /// Where the stamped work forked from the base's history.
    fork: String,
}

impl Points {
    fn resolve(ws: &Workspace, base_rev: &str, stamped_rev: &str) -> Result<Points> {
        if !ws.root.join(".git").exists() {
            bail!(
                "'{}' is not the root of a git checkout — the check compares commits",
                ws.root.display()
            );
        }
        let base = resolve_rev(ws, "--base", base_rev)?;
        let stamped = resolve_rev(ws, "--stamped", stamped_rev)?;
        if !is_ancestor_of_head(ws, &base)? {
            bail!(
                "--base '{base_rev}' ({base}) is not an ancestor of HEAD — rebase the branch onto \
                 it first"
            );
        }
        let fork = git_bytes(&ws.root, &["merge-base", &stamped, &base]).map_err(|e| {
            anyhow::anyhow!("--stamped '{stamped_rev}' and --base '{base_rev}' share no history: {e}")
        })?;
        let fork = String::from_utf8_lossy(&fork).trim().to_string();
        Ok(Points { base, stamped, fork })
    }

    /// Whether the change adds and removes the same lines in `path` now as it
    /// did when it was stamped. Only an edit of the main branch explains why the
    /// content is not the same: without one the change moved its own lines.
    fn same_edit(&self, ws: &Workspace, path: &str) -> Result<bool> {
        if edited_lines(ws, &self.fork, &self.base, path)?.is_none_or(|lines| lines.is_empty()) {
            return Ok(false);
        }
        let stamped = edited_lines(ws, &self.fork, &self.stamped, path)?;
        Ok(stamped.is_some() && stamped == edited_lines(ws, &self.base, "HEAD", path)?)
    }

    /// The files the change edits now and did not edit when it was stamped: the
    /// main branch moved a file away from under it, or the merge needed an edit
    /// somewhere else.
    fn newly_edited(&self, ws: &Workspace) -> Result<BTreeSet<String>> {
        let stamped = edited_paths(ws, &self.fork, &self.stamped)?;
        Ok(edited_paths(ws, &self.base, "HEAD")?.difference(&stamped).cloned().collect())
    }
}

/// The files that differ between two commits, those that no quality station
/// ever sees left out.
fn edited_paths(ws: &Workspace, from: &str, to: &str) -> Result<BTreeSet<String>> {
    let names = git_bytes(&ws.root, &["diff", "--name-only", "--no-renames", "--no-ext-diff", "-z", from, to])?;
    Ok(names
        .split(|b| *b == 0)
        .map(|name| String::from_utf8_lossy(name).into_owned())
        .filter(|path| !path.is_empty() && speclink_core::tasks::is_recordable(ws, path))
        .collect())
}

/// The lines `path` gains and loses from one commit to another, in order, each
/// with its `+` or `-` and without a trailing CR. Line numbers and context are
/// left out: they move with what the main branch did around the change. `None`
/// when git finds no lines to compare.
///
/// Every option is spelled out so the user's git settings change nothing.
fn edited_lines(ws: &Workspace, from: &str, to: &str, path: &str) -> Result<Option<Vec<Vec<u8>>>> {
    let diff = git_bytes(
        &ws.root,
        &[
            "--literal-pathspecs",
            "diff",
            "--unified=0",
            "--no-renames",
            "--no-ext-diff",
            "--no-textconv",
            "--no-color",
            "--diff-algorithm=myers",
            "--indent-heuristic",
            from,
            to,
            "--",
            path,
        ],
    )?;
    let mut lines = Vec::new();
    // A header line carries no `+`, `-` or space in front, so it cannot be
    // mistaken for content once inside a hunk; before one, `---` and `+++` can.
    let mut in_hunk = false;
    for line in diff.split(|b| *b == b'\n') {
        if line.starts_with(b"diff --git ") {
            in_hunk = false;
        } else if line.starts_with(b"@@ ") {
            in_hunk = true;
        } else if !in_hunk && line.starts_with(b"Binary files ") {
            return Ok(None);
        } else if in_hunk && line.starts_with(b"+") || in_hunk && line.starts_with(b"-") {
            lines.push(line.strip_suffix(b"\r").unwrap_or(line).to_vec());
        }
    }
    Ok(Some(lines))
}

/// The stamped commit has to hold what the stamps recorded; otherwise the
/// comparison would vouch for content nobody checked.
fn ensure_stamped_content(
    ws: &Workspace,
    points: &Points,
    stamped_rev: &str,
    stations: &[CarryStation],
) -> Result<()> {
    let recorded: BTreeSet<(&str, &str)> = stations
        .iter()
        .flat_map(|s| s.scope.iter().map(|e| (e.path.as_str(), e.hash.as_str())))
        .collect();
    for (path, hash) in recorded {
        let blob = git_bytes(&ws.root, &["show", &format!("{}:{path}", points.stamped)])
            .map_err(|e| anyhow::anyhow!("cannot read '{path}' at --stamped '{stamped_rev}': {e}"))?;
        if content_fingerprint_bytes(&blob) != hash {
            bail!(
                "'{path}' at --stamped '{stamped_rev}' is not the content that was stamped — name \
                 the commit the stamp was made on, or run the quality stations again"
            );
        }
    }
    Ok(())
}

/// The HEAD commit, once every file the stations cover has the same content on
/// it as in the work tree.
fn committed_head(ws: &Workspace, stations: &[CarryStation]) -> Result<String> {
    let paths: BTreeSet<&str> = stations.iter().flat_map(|s| covered(s).into_keys()).collect();
    let on_head = |paths: Vec<&str>| {
        let (present, gone) = split_scope(&ws.root, paths);
        speclink_core::tasks::head_commit_for_scope(&ws.root, &present, &gone)
    };
    if let Some(head) = on_head(paths.iter().copied().collect()) {
        return Ok(head);
    }
    match paths.iter().find(|p| on_head(vec![p]).is_none()) {
        Some(path) => bail!("'{path}' differs from HEAD — commit it first, then run this again"),
        None => bail!("cannot compare the stamped files with HEAD"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use speclink_core::model::ReviewedScopeEntry;
    use speclink_core::station::{content_fingerprint_bytes, CarryStatus, CarryTicket, REVIEW, VERIFY};
    use std::process::Command;

    /// A throwaway repo with a `trunk` and a `work` branch forked from the same
    /// commit: the change is made and "stamped" on `work`, `trunk` moves on, and
    /// `work` is rebased.
    struct Repo {
        dir: tempfile::TempDir,
    }

    impl Repo {
        fn new(files: &[(&str, &[u8])]) -> Repo {
            let repo = Repo { dir: tempfile::tempdir().unwrap() };
            repo.git(&["init", "-q"]);
            for (key, value) in [
                ("user.name", "Sandbox Tester"),
                ("user.email", "sandbox@example.com"),
                ("commit.gpgsign", "false"),
                ("core.autocrlf", "false"),
            ] {
                repo.git(&["config", key, value]);
            }
            repo.git(&["checkout", "-q", "-b", "trunk"]);
            repo.commit("init", files);
            repo.git(&["branch", "work"]);
            repo
        }

        fn output(&self, args: &[&str]) -> std::process::Output {
            Command::new("git").args(args).current_dir(self.dir.path()).output().expect("git runs")
        }

        fn git(&self, args: &[&str]) -> String {
            let out = self.output(args);
            assert!(out.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&out.stderr));
            String::from_utf8_lossy(&out.stdout).trim().to_string()
        }

        fn write(&self, path: &str, content: &[u8]) {
            let full = self.dir.path().join(path);
            std::fs::create_dir_all(full.parent().unwrap()).unwrap();
            std::fs::write(full, content).unwrap();
        }

        fn commit(&self, message: &str, files: &[(&str, &[u8])]) -> String {
            for (path, content) in files {
                self.write(path, content);
            }
            self.git(&["add", "-A"]);
            self.git(&["commit", "-q", "-m", message]);
            self.git(&["rev-parse", "HEAD"])
        }

        fn on(&self, branch: &str, message: &str, files: &[(&str, &[u8])]) -> String {
            self.git(&["checkout", "-q", branch]);
            self.commit(message, files)
        }

        /// Rebase `work` onto `trunk`; `false` when git stops on a conflict.
        fn rebase(&self) -> bool {
            self.git(&["checkout", "-q", "work"]);
            self.output(&["rebase", "-q", "trunk"]).status.success()
        }

        /// Settle the conflict with the given contents and finish the rebase.
        fn resolve(&self, files: &[(&str, &[u8])]) {
            for (path, content) in files {
                self.write(path, content);
            }
            self.git(&["add", "-A"]);
            self.git(&["-c", "core.editor=true", "rebase", "--continue"]);
        }

        fn ws(&self) -> Workspace {
            Workspace { root: self.dir.path().to_path_buf(), spec_dir_name: "speclink".to_string() }
        }

        /// A review stamp over `paths` as they are at `commit`, with an open
        /// ticket over `rechecked` when that is not empty.
        fn station(&self, commit: &str, paths: &[&str], rechecked: &[&str]) -> CarryStation {
            let hash_at = |path: &str| {
                content_fingerprint_bytes(&self.output(&["show", &format!("{commit}:{path}")]).stdout)
            };
            CarryStation {
                station: &REVIEW,
                scope: paths
                    .iter()
                    .map(|p| ReviewedScopeEntry { path: p.to_string(), hash: hash_at(p) })
                    .collect(),
                ticket: (!rechecked.is_empty()).then(|| CarryTicket {
                    paths: rechecked.iter().map(|p| p.to_string()).collect(),
                    rounds: 1,
                }),
            }
        }

        /// The verdicts of one review station against `trunk` and `stamped`.
        fn verdicts(&self, stamped: &str, paths: &[&str], rechecked: &[&str]) -> Vec<(String, CarryStatus)> {
            let stations = [self.station(stamped, paths, rechecked)];
            let assessed = assess(&self.ws(), "trunk", stamped, &stations).expect("assessed");
            assert_eq!(assessed.head, self.git(&["rev-parse", "HEAD"]));
            assessed.stations[0].files.iter().map(|f| (f.path.clone(), f.status)).collect()
        }

        fn refusal(&self, base: &str, stamped: &str, stations: &[CarryStation]) -> String {
            assess(&self.ws(), base, stamped, stations).err().expect("refused").to_string()
        }
    }

    /// Forty numbered lines with the given (1-based) lines replaced.
    fn lines(edits: &[(usize, &str)]) -> Vec<u8> {
        lines_with("\n", edits)
    }

    fn lines_with(eol: &str, edits: &[(usize, &str)]) -> Vec<u8> {
        (1..=40)
            .map(|n| {
                let text = edits.iter().find(|(at, _)| *at == n).map(|(_, t)| t.to_string());
                format!("{}{eol}", text.unwrap_or_else(|| format!("line {n}")))
            })
            .collect::<String>()
            .into_bytes()
    }

    fn one(path: &str, status: CarryStatus) -> Vec<(String, CarryStatus)> {
        vec![(path.to_string(), status)]
    }

    #[test]
    fn stamp_carry_another_line_of_the_same_file_is_the_same_edit() {
        // spec「主分支改了同一個檔的其他行」
        let repo = Repo::new(&[("app.txt", &lines(&[]))]);
        let stamped = repo.on("work", "change", &[("app.txt", &lines(&[(5, "mine")]))]);
        repo.on("trunk", "main", &[("app.txt", &lines(&[(35, "theirs")]))]);
        assert!(repo.rebase());
        assert_eq!(repo.verdicts(&stamped, &["app.txt"], &[]), one("app.txt", CarryStatus::SameEdit));
    }

    #[test]
    fn stamp_carry_an_edit_next_to_the_change_is_still_the_same_edit() {
        // D2：上下文不參與比較，主分支改緊鄰的行也不影響——git 自己不肯合併
        // 相鄰的修改，所以這裡走解衝突、兩邊都保留的路。
        let repo = Repo::new(&[("app.txt", &lines(&[]))]);
        let stamped = repo.on("work", "change", &[("app.txt", &lines(&[(5, "mine")]))]);
        repo.on("trunk", "main", &[("app.txt", &lines(&[(6, "theirs")]))]);
        assert!(!repo.rebase());
        repo.resolve(&[("app.txt", &lines(&[(5, "mine"), (6, "theirs")]))]);
        assert_eq!(repo.verdicts(&stamped, &["app.txt"], &[]), one("app.txt", CarryStatus::SameEdit));
    }

    #[test]
    fn stamp_carry_files_the_main_branch_left_alone_are_unchanged() {
        // spec「主分支只改了別的檔」
        let repo = Repo::new(&[("app.txt", &lines(&[])), ("other.txt", b"a\n")]);
        let stamped = repo.on("work", "change", &[("app.txt", &lines(&[(5, "mine")]))]);
        repo.on("trunk", "main", &[("other.txt", b"b\n")]);
        assert!(repo.rebase());
        assert_eq!(repo.verdicts(&stamped, &["app.txt"], &[]), one("app.txt", CarryStatus::Unchanged));
    }

    #[test]
    fn stamp_carry_the_four_verdicts() {
        // spec Example「四種判定」：主分支對該檔的修改、解衝突後的內容、未結工單。
        let mine = [(5, "mine")];
        // (row, main's edit, conflict resolution, in the ticket, verdict)
        type Row<'a> = (&'a str, Option<Vec<u8>>, Option<Vec<u8>>, bool, CarryStatus);
        // 第六列「主分支沒動過、自己的行換了位置」在下一個測試：它不經過解衝突。
        let rows: [Row<'_>; 5] = [
            ("main left it alone", None, None, false, CarryStatus::Unchanged),
            ("main changed another line", Some(lines(&[(35, "theirs")])), None, false, CarryStatus::SameEdit),
            (
                "same place, both kept",
                Some(lines(&[(6, "theirs")])),
                Some(lines(&[(5, "mine"), (6, "theirs")])),
                true,
                CarryStatus::Rechecked,
            ),
            (
                "same place, rewritten, rechecked",
                Some(lines(&[(5, "theirs")])),
                Some(lines(&[(5, "mine and theirs")])),
                true,
                CarryStatus::Rechecked,
            ),
            (
                "same place, rewritten, not rechecked",
                Some(lines(&[(5, "theirs")])),
                Some(lines(&[(5, "mine and theirs")])),
                false,
                CarryStatus::Changed,
            ),
        ];
        for (row, theirs, resolution, in_ticket, want) in rows {
            let repo = Repo::new(&[("app.txt", &lines(&[])), ("other.txt", b"a\n")]);
            let stamped = repo.on("work", "change", &[("app.txt", &lines(&mine))]);
            match &theirs {
                Some(content) => repo.on("trunk", "main", &[("app.txt", content)]),
                None => repo.on("trunk", "main", &[("other.txt", b"b\n")]),
            };
            assert_eq!(repo.rebase(), resolution.is_none(), "{row}");
            if let Some(content) = &resolution {
                repo.resolve(&[("app.txt", content)]);
            }
            let rechecked: &[&str] = if in_ticket { &["app.txt"] } else { &[] };
            assert_eq!(repo.verdicts(&stamped, &["app.txt"], rechecked), one("app.txt", want), "{row}");
        }
    }

    #[test]
    fn stamp_carry_own_lines_that_moved_are_changed() {
        // spec「自己加的行換了位置」：主分支沒動過這個檔，加減的行又相同，
        // 內容不同就只可能是這個變更自己搬動的。
        let code = |body: &str| format!("lock();\nread();\n{body}done();\n").into_bytes();
        let repo = Repo::new(&[("app.txt", &code("unlock();\n")), ("other.txt", b"a\n")]);
        let stamped = repo.on("work", "change", &[("app.txt", &code("write();\nunlock();\n"))]);
        repo.on("trunk", "main", &[("other.txt", b"b\n")]);
        assert!(repo.rebase());
        repo.commit("move it", &[("app.txt", &code("unlock();\nwrite();\n"))]);
        assert_eq!(repo.verdicts(&stamped, &["app.txt"], &[]), one("app.txt", CarryStatus::Changed));
    }

    #[test]
    fn stamp_carry_a_file_the_main_branch_moved_needs_both_paths_checked() {
        // spec「主分支把檔搬走」：git 把修改套進新路徑，沒有衝突。
        let repo = Repo::new(&[("src/c.rs", &lines(&[]))]);
        let stamped = repo.on("work", "change", &[("src/c.rs", &lines(&[(5, "mine")]))]);
        repo.git(&["checkout", "-q", "trunk"]);
        repo.git(&["mv", "src/c.rs", "src/moved.rs"]);
        repo.git(&["commit", "-q", "-m", "main moves it"]);
        assert!(repo.rebase());
        let both = |status| vec![("src/c.rs".to_string(), status), ("src/moved.rs".to_string(), status)];
        assert_eq!(repo.verdicts(&stamped, &["src/c.rs"], &[]), both(CarryStatus::Changed));
        // 只複查舊路徑不夠：新路徑才是這個變更的內容所在。
        assert_eq!(
            repo.verdicts(&stamped, &["src/c.rs"], &["src/c.rs"]),
            vec![
                ("src/c.rs".to_string(), CarryStatus::Rechecked),
                ("src/moved.rs".to_string(), CarryStatus::Changed),
            ]
        );
        assert_eq!(
            repo.verdicts(&stamped, &["src/c.rs"], &["src/c.rs", "src/moved.rs"]),
            both(CarryStatus::Rechecked)
        );
    }

    #[test]
    fn stamp_carry_a_file_edited_only_in_the_merge_needs_a_recheck() {
        // spec「合併時多改了章沒涵蓋的檔」：每一站都列出它，除非那一站查過。
        let repo = Repo::new(&[("app.txt", &lines(&[])), ("other.txt", b"a\n"), ("文件/y z.rs", b"old\n")]);
        let stamped = repo.on("work", "change", &[("app.txt", &lines(&[(5, "mine")]))]);
        repo.on("trunk", "main", &[("other.txt", b"b\n")]);
        assert!(repo.rebase());
        repo.commit("adapt", &[("文件/y z.rs", b"new\n")]);
        let review = repo.station(&stamped, &["app.txt"], &["文件/y z.rs"]);
        let verify = CarryStation { station: &VERIFY, ..repo.station(&stamped, &["app.txt"], &[]) };
        let stations = [review, verify];
        let assessed = assess(&repo.ws(), "trunk", &stamped, &stations).expect("assessed");
        let of = |i: usize| assessed.stations[i].files.iter().map(|f| (f.path.as_str(), f.status)).collect::<Vec<_>>();
        assert_eq!(of(0), [("app.txt", CarryStatus::Unchanged), ("文件/y z.rs", CarryStatus::Rechecked)]);
        assert_eq!(of(1), [("app.txt", CarryStatus::Unchanged), ("文件/y z.rs", CarryStatus::Changed)]);
    }

    #[test]
    fn stamp_carry_leaves_out_what_no_station_can_see() {
        // spec「從不記錄的檔不列入」，以及蓋章時就改過而章沒有的檔。
        let repo = Repo::new(&[("app.txt", &lines(&[])), ("other.txt", b"a\n"), ("known.txt", b"a\n")]);
        let stamped =
            repo.on("work", "change", &[("app.txt", &lines(&[(5, "mine")])), ("known.txt", b"b\n")]);
        repo.on("trunk", "main", &[("other.txt", b"b\n")]);
        assert!(repo.rebase());
        repo.commit(
            "merge leftovers",
            &[
                (".claude/skills/demo/SKILL.md", b"skill\n"),
                (".gitignore", b"target\n"),
                ("speclink/changes/demo/tasks.md", b"- [x] 1.1 a\n"),
                ("known.txt", b"c\n"),
            ],
        );
        assert_eq!(repo.verdicts(&stamped, &["app.txt"], &[]), one("app.txt", CarryStatus::Unchanged));
    }

    #[test]
    fn stamp_carry_an_edit_the_main_branch_already_has_is_changed() {
        // spec「主分支已經有相同的修改」：rebase 後那一行不再是本變更的差異。
        let repo = Repo::new(&[("app.txt", &lines(&[]))]);
        let stamped = repo.on("work", "change", &[("app.txt", &lines(&[(5, "mine"), (20, "also mine")]))]);
        repo.on("trunk", "main", &[("app.txt", &lines(&[(5, "mine"), (35, "theirs")]))]);
        assert!(repo.rebase());
        assert_eq!(repo.verdicts(&stamped, &["app.txt"], &[]), one("app.txt", CarryStatus::Changed));
    }

    #[test]
    fn stamp_carry_line_endings_do_not_count() {
        // spec「行尾不同不影響判定」：主分支把整個檔改成 CRLF，又改了別行。
        let repo = Repo::new(&[("app.txt", &lines(&[]))]);
        let stamped = repo.on("work", "change", &[("app.txt", &lines(&[(5, "mine")]))]);
        repo.on("trunk", "main", &[("app.txt", &lines_with("\r\n", &[(35, "theirs")]))]);
        assert!(!repo.rebase(), "every line changed on both sides");
        repo.resolve(&[("app.txt", &lines_with("\r\n", &[(5, "mine"), (35, "theirs")]))]);
        assert_eq!(repo.verdicts(&stamped, &["app.txt"], &[]), one("app.txt", CarryStatus::SameEdit));
    }

    #[test]
    fn stamp_carry_a_binary_file_is_never_the_same_edit() {
        // spec：二進位檔的指紋不同時不判為 sameEdit——本變更沒碰它也一樣。
        let repo = Repo::new(&[("logo.bin", b"\0one"), ("app.txt", &lines(&[]))]);
        let stamped = repo.on("work", "change", &[("app.txt", &lines(&[(5, "mine")]))]);
        repo.on("trunk", "main", &[("logo.bin", b"\0two")]);
        assert!(repo.rebase());
        assert_eq!(
            repo.verdicts(&stamped, &["app.txt", "logo.bin"], &[]),
            vec![
                ("app.txt".to_string(), CarryStatus::Unchanged),
                ("logo.bin".to_string(), CarryStatus::Changed),
            ]
        );
    }

    #[test]
    fn stamp_carry_a_file_the_change_only_read_is_the_same_edit() {
        // 章也涵蓋本變更沒改、只是檢查過的檔：兩份差異都是空的，就是沒有不同。
        let repo = Repo::new(&[("app.txt", &lines(&[])), ("read.txt", &lines(&[]))]);
        let stamped = repo.on("work", "change", &[("app.txt", &lines(&[(5, "mine")]))]);
        repo.on("trunk", "main", &[("read.txt", &lines(&[(35, "theirs")]))]);
        assert!(repo.rebase());
        assert_eq!(repo.verdicts(&stamped, &["read.txt"], &[]), one("read.txt", CarryStatus::SameEdit));
    }

    #[test]
    fn stamp_carry_a_file_that_is_gone_needs_a_recheck() {
        // 檔已不在工作目錄：沒有內容可以記指紋，即使本變更從沒改過它也要複查。
        let repo = Repo::new(&[("app.txt", &lines(&[])), ("read.txt", b"a\n")]);
        let stamped = repo.on("work", "change", &[("app.txt", &lines(&[(5, "mine")]))]);
        repo.git(&["checkout", "-q", "trunk"]);
        repo.git(&["rm", "-q", "read.txt"]);
        repo.git(&["commit", "-q", "-m", "main drops it"]);
        assert!(repo.rebase());
        assert_eq!(repo.verdicts(&stamped, &["read.txt"], &[]), one("read.txt", CarryStatus::Changed));
        // 複查過就站得住，且沒有指紋。
        let stations = [repo.station(&stamped, &["read.txt"], &["read.txt"])];
        let assessed = assess(&repo.ws(), "trunk", &stamped, &stations).expect("assessed");
        assert_eq!(
            assessed.stations[0].files,
            vec![CarryFile { path: "read.txt".into(), status: CarryStatus::Rechecked, hash: None }]
        );
    }

    #[test]
    fn stamp_carry_paths_with_spaces_and_chinese() {
        let path = "文件 目錄/應用 程式.txt";
        let repo = Repo::new(&[(path, &lines(&[]))]);
        let stamped = repo.on("work", "change", &[(path, &lines(&[(5, "我的修改")]))]);
        repo.on("trunk", "main", &[(path, &lines(&[(35, "主分支")]))]);
        assert!(repo.rebase());
        assert_eq!(repo.verdicts(&stamped, &[path], &[]), one(path, CarryStatus::SameEdit));
    }

    #[test]
    fn stamp_carry_pathspec_magic_is_a_plain_name() {
        // `:(top)*.txt` 若被當成 pathspec，會把別的檔的差異也算進來。
        let repo = Repo::new(&[("a[1].txt", &lines(&[])), ("a1.txt", &lines(&[]))]);
        let stamped = repo.on(
            "work",
            "change",
            &[("a[1].txt", &lines(&[(5, "mine")])), ("a1.txt", &lines(&[(9, "mine too")]))],
        );
        repo.on("trunk", "main", &[("a[1].txt", &lines(&[(35, "theirs")])), ("a1.txt", &lines(&[(9, "x")]))]);
        assert!(!repo.rebase());
        repo.resolve(&[("a1.txt", &lines(&[(9, "x, mine too")]))]);
        assert_eq!(repo.verdicts(&stamped, &["a[1].txt"], &[]), one("a[1].txt", CarryStatus::SameEdit));
    }

    #[test]
    fn stamp_carry_ignores_the_users_diff_settings() {
        let repo = Repo::new(&[("app.txt", &lines(&[]))]);
        let stamped = repo.on("work", "change", &[("app.txt", &lines(&[(5, "mine")]))]);
        repo.on("trunk", "main", &[("app.txt", &lines(&[(35, "theirs")]))]);
        assert!(repo.rebase());
        for (key, value) in [
            ("diff.algorithm", "histogram"),
            ("diff.external", "false"),
            ("color.ui", "always"),
            ("diff.noprefix", "true"),
            ("diff.interHunkContext", "50"),
        ] {
            repo.git(&["config", key, value]);
        }
        assert_eq!(repo.verdicts(&stamped, &["app.txt"], &[]), one("app.txt", CarryStatus::SameEdit));
    }

    #[test]
    fn stamp_carry_lists_what_only_the_ticket_covers_in_path_order() {
        // 複查時的修正動到章外的檔：它也是這一站的檔。
        let repo = Repo::new(&[("m.txt", &lines(&[])), ("a.txt", b"a\n"), ("z.txt", b"z\n")]);
        let stamped = repo.on("work", "change", &[("m.txt", &lines(&[(5, "mine")]))]);
        repo.on("trunk", "main", &[("m.txt", &lines(&[(35, "theirs")]))]);
        assert!(repo.rebase());
        repo.commit("fix", &[("a.txt", b"fixed\n")]);
        assert_eq!(
            repo.verdicts(&stamped, &["m.txt", "z.txt"], &["m.txt", "a.txt"]),
            vec![
                ("a.txt".to_string(), CarryStatus::Rechecked),
                ("m.txt".to_string(), CarryStatus::Rechecked),
                ("z.txt".to_string(), CarryStatus::Unchanged),
            ]
        );
    }

    #[test]
    fn stamp_carry_judges_each_station_by_its_own_ticket() {
        let repo = Repo::new(&[("app.txt", &lines(&[]))]);
        let stamped = repo.on("work", "change", &[("app.txt", &lines(&[(5, "mine")]))]);
        repo.on("trunk", "main", &[("app.txt", &lines(&[(5, "theirs")]))]);
        assert!(!repo.rebase());
        repo.resolve(&[("app.txt", &lines(&[(5, "both")]))]);
        let review = repo.station(&stamped, &["app.txt"], &["app.txt"]);
        let verify = CarryStation { station: &VERIFY, ..repo.station(&stamped, &["app.txt"], &[]) };
        let stations = [review, verify];
        let assessed = assess(&repo.ws(), "trunk", &stamped, &stations).expect("assessed");
        let hash = Some(content_fingerprint_bytes(&lines(&[(5, "both")])));
        let [review, verify] = [0, 1].map(|i: usize| &assessed.stations[i].files[0]);
        assert_eq!(review.status, CarryStatus::Rechecked);
        assert_eq!(verify.status, CarryStatus::Changed);
        assert_eq!(review.hash, hash, "the fingerprint of the merged content");
    }

    #[test]
    fn stamp_carry_leaves_the_checkout_and_git_alone() {
        let repo = Repo::new(&[("app.txt", &lines(&[]))]);
        let stamped = repo.on("work", "change", &[("app.txt", &lines(&[(5, "mine")]))]);
        repo.on("trunk", "main", &[("app.txt", &lines(&[(35, "theirs")]))]);
        assert!(repo.rebase());
        let state = || {
            let index = std::fs::read(repo.dir.path().join(".git/index")).unwrap();
            (repo.git(&["for-each-ref"]), repo.git(&["status", "--porcelain"]), index)
        };
        repo.git(&["status"]);
        let before = state();
        repo.verdicts(&stamped, &["app.txt"], &[]);
        assert_eq!(state(), before);
    }

    // --- the checks before any verdict ---

    #[test]
    fn stamp_carry_refuses_a_rev_it_cannot_use() {
        let repo = Repo::new(&[("app.txt", &lines(&[]))]);
        let stamped = repo.on("work", "change", &[("app.txt", &lines(&[(5, "mine")]))]);
        let station = || [repo.station(&stamped, &["app.txt"], &[])];
        for (base, rev, named) in [
            ("no-such-ref", "work", "--base 'no-such-ref'"),
            ("trunk", "no-such-ref", "--stamped 'no-such-ref'"),
            ("--output=x", "work", "--base '--output=x'"),
            ("trunk", "-x", "--stamped '-x'"),
        ] {
            let message = repo.refusal(base, rev, &station());
            assert!(message.contains(named), "{base} {rev}: {message}");
        }
        // `--base` has to be under HEAD: before the rebase it is not.
        repo.on("trunk", "main", &[("app.txt", &lines(&[(35, "theirs")]))]);
        repo.git(&["checkout", "-q", "work"]);
        let message = repo.refusal("trunk", &stamped, &station());
        assert!(message.contains("--base 'trunk'") && message.contains("ancestor of HEAD"), "{message}");
    }

    #[test]
    fn stamp_carry_refuses_a_stamped_commit_with_other_content() {
        // spec「stamped 的內容與章不符」：點名第一個不符的檔。
        let repo = Repo::new(&[("a.txt", b"a\n"), ("app.txt", &lines(&[]))]);
        let stamped = repo.on("work", "change", &[("app.txt", &lines(&[(5, "mine")]))]);
        let station = repo.station(&stamped, &["a.txt", "app.txt"], &[]);
        let message = repo.refusal("trunk", "trunk", &[station]);
        assert!(message.contains("'app.txt'") && message.contains("--stamped 'trunk'"), "{message}");
        // 檔根本不在那個 commit 裡，也是不符。
        repo.commit("new file", &[("new.txt", b"n\n")]);
        let station = repo.station("HEAD", &["new.txt"], &[]);
        let message = repo.refusal("trunk", &stamped, &[station]);
        assert!(message.contains("'new.txt'"), "{message}");
    }

    #[test]
    fn stamp_carry_refuses_uncommitted_files() {
        // spec「有未提交的修改時拒絕」：章內的檔與工單涵蓋的檔都算。
        let repo = Repo::new(&[("app.txt", &lines(&[])), ("fix.txt", b"a\n")]);
        let stamped = repo.on("work", "change", &[("app.txt", &lines(&[(5, "mine")]))]);
        let station = || [repo.station(&stamped, &["app.txt"], &["app.txt", "fix.txt"])];
        for path in ["app.txt", "fix.txt"] {
            let committed = std::fs::read(repo.dir.path().join(path)).unwrap();
            repo.write(path, b"not committed\n");
            let message = repo.refusal("trunk", &stamped, &station());
            assert!(message.contains(&format!("'{path}'")) && message.contains("commit"), "{message}");
            std::fs::remove_file(repo.dir.path().join(path)).unwrap();
            let message = repo.refusal("trunk", &stamped, &station());
            assert!(message.contains(&format!("'{path}'")), "an uncommitted deletion: {message}");
            repo.write(path, &committed);
        }
        assert!(assess(&repo.ws(), "trunk", &stamped, &station()).is_ok());
    }

    #[test]
    fn stamp_carry_refuses_a_folder_that_is_not_a_checkout() {
        let dir = tempfile::tempdir().unwrap();
        let ws = Workspace { root: dir.path().to_path_buf(), spec_dir_name: "speclink".to_string() };
        let message = assess(&ws, "trunk", "work", &[]).err().expect("refused").to_string();
        assert!(message.contains("git checkout"), "{message}");
    }
}
