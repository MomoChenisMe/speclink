//! The parse entry: verb text in, a parsed verb or a parse error out.
//!
//! The root parser carries the same global flag the CLI has (`--no-color`)
//! and the bin name `speclink`, so a usage error reads exactly like the CLI's
//! stderr. clap's `try_parse_from` never prints or exits; the rendered text
//! comes back inside [`ParseError`].

use clap::{Args, CommandFactory, FromArgMatches, Parser};

use crate::families::{station, SpecVerb, ToCommand};
use crate::inputs::{CommandTarget, StdinPolicy, VerbInputs};

// The flags every verb accepts — one definition, flattened into the CLI's
// root as well. (A doc comment here would become the root's help text.)
#[derive(Args, Debug)]
pub struct GlobalArgs {
    /// Disable colored output
    #[arg(long, global = true)]
    pub no_color: bool,
}

#[derive(Parser)]
#[command(name = "speclink")]
struct VerbLine {
    #[command(flatten)]
    _global: GlobalArgs,
    #[command(subcommand)]
    verb: SpecVerb,
}

/// Why `parse` returned no verb.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParseErrorKind {
    /// The argv does not fit the vocabulary (unknown verb or flag, missing
    /// argument, extra positional).
    Usage,
    /// The argv asked for help or version text; `message` is that text.
    Help,
}

/// A parse failure: clap's own text, without ANSI color codes or the final
/// newline, plus the exit code clap would have used.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError {
    pub kind: ParseErrorKind,
    pub message: String,
    pub exit_code: i32,
}

/// One parsed spec verb.
#[derive(Debug)]
pub struct ParsedVerb {
    verb: SpecVerb,
    // `Some(flag)` for the two stamps: whether their host-only `--stdin` came.
    stamp_stdin: Option<bool>,
}

impl ParsedVerb {
    /// The verb's stable name: its subcommand words, e.g. `new artifact`.
    pub fn name(&self) -> &'static str {
        self.verb.name()
    }

    /// The parsed verb itself, for the facts only argv holds.
    pub fn spec(&self) -> &SpecVerb {
        &self.verb
    }

    /// Whether this verb is `review stamp` or `verify stamp`.
    pub fn is_stamp(&self) -> bool {
        self.stamp_stdin.is_some()
    }

    /// Whether this verb is a stamp whose scope comes with it, on stdin: it
    /// was given the host-only `--stdin`. Any other stamp takes the scope from
    /// the files of the checkout.
    pub fn brings_stamp_scope(&self) -> bool {
        self.stamp_stdin == Some(true)
    }

    /// Whether this verb reads stdin — see [`StdinPolicy`]. A stamp reads it
    /// only with its host-only `--stdin`.
    pub fn stdin_policy(&self) -> StdinPolicy {
        match self.stamp_stdin {
            Some(flagged) => StdinPolicy::WhenFlagged { flagged },
            None => self.verb.stdin_policy(),
        }
    }

}

/// A verb the caller parsed with its own tree (the CLI flattens [`SpecVerb`]
/// into its root), which has no host-only `--stdin` on the stamps.
impl From<SpecVerb> for ParsedVerb {
    fn from(verb: SpecVerb) -> ParsedVerb {
        let stamp_stdin = station::is_stamp(&verb).then_some(false);
        ParsedVerb { verb, stamp_stdin }
    }
}

impl ToCommand for ParsedVerb {
    /// The engine command this verb stands for (see `SpecVerb`'s [`ToCommand`]).
    fn to_command(
        &self,
        inputs: VerbInputs,
    ) -> Result<CommandTarget, speclink_core::command::CommandError> {
        // A stamp's stdin is its scope JSON, read under the host-only flag.
        match (&self.verb, self.stamp_stdin) {
            (SpecVerb::Review(a), Some(flagged)) => a.command_with(inputs, flagged),
            (SpecVerb::Verify(a), Some(flagged)) => a.command_with(inputs, flagged),
            (verb, _) => verb.to_command(inputs),
        }
    }
}

/// Parse one verb's argv (without the program name, e.g. `["list", "--json"]`).
pub fn parse<I, T>(argv: I) -> Result<ParsedVerb, ParseError>
where
    I: IntoIterator<Item = T>,
    T: Into<std::ffi::OsString> + Clone,
{
    let line = std::iter::once(std::ffi::OsString::from("speclink"))
        .chain(argv.into_iter().map(Into::into));
    let mut tree = verb_tree();
    let matches = tree.try_get_matches_from_mut(line).map_err(parse_error)?;
    let VerbLine { verb, .. } =
        VerbLine::from_arg_matches(&matches).map_err(|e| parse_error(e.format(&mut tree)))?;
    Ok(ParsedVerb { verb, stamp_stdin: station::stamp_stdin_of(&matches) })
}

/// The clap tree `parse` reads: the CLI's tree plus the stamps' host-only
/// `--stdin`.
pub(crate) fn verb_tree() -> clap::Command {
    station::with_stamp_stdin(VerbLine::command())
}

fn parse_error(e: clap::Error) -> ParseError {
    ParseError {
        kind: if e.use_stderr() { ParseErrorKind::Usage } else { ParseErrorKind::Help },
        message: e.render().to_string().trim_end().to_string(),
        exit_code: e.exit_code(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ANSI_ESC: char = '\u{1b}';

    #[test]
    fn only_the_two_stamps_are_stamps() {
        for argv in [&["review", "stamp", "x"][..], &["verify", "stamp", "x", "--stdin"]] {
            let parsed = parse(argv).expect("parses");
            assert!(parsed.is_stamp(), "{argv:?}");
            assert_eq!(parsed.brings_stamp_scope(), argv.contains(&"--stdin"), "{argv:?}");
            // The CLI's own tree gives the verb without the host-only flag.
            assert_eq!(ParsedVerb::from(parsed.verb).stamp_stdin, Some(false), "{argv:?}");
        }
        for argv in [&["review", "add-round", "x"][..], &["verify", "show", "x"], &["list"]] {
            let parsed = parse(argv).expect("parses");
            assert!(!parsed.is_stamp() && !parsed.brings_stamp_scope(), "{argv:?}");
            assert_eq!(ParsedVerb::from(parsed.verb).stamp_stdin, None, "{argv:?}");
        }
    }

    #[test]
    fn claim_parses_to_a_claim_or_with_release_to_a_claim_release() {
        use speclink_core::command::Command;
        let command = |argv: &[&str]| match parse(argv.iter().copied()).expect("parses").to_command(VerbInputs::default()) {
            Ok(CommandTarget::Command(command)) => command,
            other => panic!("{argv:?} must convert to a command, got {other:?}"),
        };
        // `--json` picks the output form; it never changes the command.
        for argv in [&["claim", "x"][..], &["claim", "x", "--json"]] {
            assert_eq!(command(argv), Command::Claim { name: "x".into() }, "{argv:?}");
        }
        for argv in [&["claim", "x", "--release"][..], &["claim", "x", "--release", "--json"], &["claim", "--release", "x", "--no-color"]] {
            assert_eq!(command(argv), Command::ClaimRelease { name: "x".into() }, "{argv:?}");
            assert_eq!(parse(argv.iter().copied()).unwrap().name(), "claim", "{argv:?}");
        }
    }

    #[test]
    fn language_replace_takes_the_document_from_stdin_and_needs_the_flag() {
        // spec verb-contract「詞彙文件的寫入動詞」：內容來自 stdin，沒有 --stdin 是用法錯誤。
        use speclink_core::command::Command;
        let given = || VerbInputs { stdin: Some("# Language\n".to_string()), ..VerbInputs::default() };
        for argv in [&["language", "replace", "--stdin"][..], &["language", "replace", "--stdin", "--json", "--no-color"]] {
            let verb = parse(argv.iter().copied()).expect("parses");
            assert_eq!(verb.name(), "language replace", "{argv:?}");
            assert_eq!(verb.stdin_policy(), StdinPolicy::WhenFlagged { flagged: true }, "{argv:?}");
            assert_eq!(
                verb.to_command(given()).expect("converts"),
                CommandTarget::Command(Command::LanguageReplace { content: "# Language\n".into() }),
                "{argv:?}"
            );
        }
        // Unread stdin is empty content, which the engine refuses before any write.
        let unread = parse(["language", "replace", "--stdin"]).unwrap().to_command(VerbInputs::default());
        assert_eq!(unread.unwrap(), CommandTarget::Command(Command::LanguageReplace { content: String::new() }));

        for argv in [&["language", "replace"][..], &["language", "replace", "--json"]] {
            let err = parse(argv.iter().copied()).err().unwrap_or_else(|| panic!("{argv:?} must not parse"));
            assert_eq!((err.kind, err.exit_code), (ParseErrorKind::Usage, 2), "{argv:?}");
            assert!(
                err.message.contains("required arguments were not provided") && err.message.contains("--stdin"),
                "{}",
                err.message
            );
        }
    }

    #[test]
    fn discuss_restore_parses_to_a_restore_of_the_slug() {
        // spec discussion-docs「討論以 restore 動詞搬回進行中」：一個位置參數。
        use speclink_core::command::Command;
        for argv in [&["discuss", "restore", "demo"][..], &["discuss", "restore", "demo", "--json"], &["discuss", "restore", "--no-color", "demo"]] {
            let verb = parse(argv.iter().copied()).expect("parses");
            assert_eq!(verb.name(), "discuss restore", "{argv:?}");
            assert_eq!(verb.stdin_policy(), StdinPolicy::Never, "{argv:?}");
            assert_eq!(
                verb.to_command(VerbInputs::default()).expect("converts"),
                CommandTarget::Command(Command::DiscussRestore { slug: "demo".into() }),
                "{argv:?}"
            );
        }
        for argv in [&["discuss", "restore"][..], &["discuss", "restore", "a", "b"]] {
            let err = parse(argv.iter().copied()).err().unwrap_or_else(|| panic!("{argv:?} must not parse"));
            assert_eq!((err.kind, err.exit_code), (ParseErrorKind::Usage, 2), "{argv:?}");
        }
    }

    #[test]
    fn discuss_set_cut_parses_to_the_slug_the_cut_and_the_names() {
        // spec discussion-docs「以 set-cut 動詞改寫結論一刀的變更名稱」：三組位置參數，名稱一個以上，不讀 stdin。
        use speclink_core::command::Command;
        let want = Command::DiscussSetCut {
            slug: "talk-a".into(),
            cut: "cut 3".into(),
            changes: vec!["b".into(), "c".into(), "d".into()],
        };
        for argv in [
            &["discuss", "set-cut", "talk-a", "cut 3", "b", "c", "d"][..],
            &["discuss", "set-cut", "talk-a", "cut 3", "b", "c", "d", "--json"],
            &["discuss", "set-cut", "--no-color", "talk-a", "cut 3", "b", "c", "d"],
        ] {
            let verb = parse(argv.iter().copied()).expect("parses");
            assert_eq!(verb.name(), "discuss set-cut", "{argv:?}");
            assert_eq!(verb.stdin_policy(), StdinPolicy::Never, "{argv:?}");
            assert_eq!(
                verb.to_command(VerbInputs::default()).expect("converts"),
                CommandTarget::Command(want.clone()),
                "{argv:?}"
            );
        }
        for argv in [&["discuss", "set-cut", "talk-a", "cut 3"][..], &["discuss", "set-cut", "talk-a"], &["discuss", "set-cut"]] {
            let err = parse(argv.iter().copied()).err().unwrap_or_else(|| panic!("{argv:?} must not parse"));
            assert_eq!((err.kind, err.exit_code), (ParseErrorKind::Usage, 2), "{argv:?}");
        }
    }

    #[test]
    fn list_detail_goes_with_json_and_also_with_specs() {
        // spec verb-contract「清單的詳細輸出」：`--detail` 要和 `--json` 一起用，與
        // `--specs` 並用被接受（spec-list-detail-fields 的刻意變更）。檢查在這個共用的
        // 解析裡，CLI 與宿主套件因此給出同一個結果。
        use speclink_core::command::Command;
        let list_of = |argv: &[&str]| match parse(argv.iter().copied()).expect("parses").to_command(VerbInputs::default()) {
            Ok(CommandTarget::Command(Command::List { specs, changes, detail, .. })) => (specs, changes, detail),
            other => panic!("{argv:?} must convert to a list command, got {other:?}"),
        };
        let detail_of = |argv: &[&str]| list_of(argv).2;
        assert!(detail_of(&["list", "--json", "--detail"]));
        assert!(detail_of(&["list", "--detail", "--changes", "--sort", "name", "--json"]));
        assert!(!detail_of(&["list", "--json"]));
        assert!(!detail_of(&["list"]));
        assert_eq!(list_of(&["list", "--specs", "--json", "--detail"]), (true, false, true));
        assert_eq!(list_of(&["list", "--detail", "--json", "--specs", "--changes"]), (true, true, true));
        assert_eq!(list_of(&["list", "--specs", "--json"]), (true, false, false));

        let refused = |argv: &[&str]| {
            let err = parse(argv.iter().copied()).err().unwrap_or_else(|| panic!("{argv:?} must not parse"));
            assert_eq!(err.kind, ParseErrorKind::Usage, "{argv:?}");
            assert_eq!(err.exit_code, 2, "{argv:?}");
            err.message
        };
        let without_json = refused(&["list", "--detail"]);
        assert!(
            without_json.contains("required arguments were not provided") && without_json.contains("--json"),
            "{without_json}"
        );
        let with_archived = refused(&["list", "--archived", "--json", "--detail"]);
        assert!(
            with_archived.contains("cannot be used with")
                && with_archived.contains("--archived")
                && with_archived.contains("--detail"),
            "{with_archived}"
        );
    }

    #[test]
    fn list_archived_goes_with_json_and_with_no_other_section_flag() {
        // spec verb-contract「已封存變更的清單」：`--archived` 綁住 --json，與 --specs、
        // --changes、--detail 互斥；CLI 與宿主套件因此給出同一個用法錯誤。
        use speclink_core::command::Command;
        let archived_of = |argv: &[&str]| match parse(argv.iter().copied()).expect("parses").to_command(VerbInputs::default()) {
            Ok(CommandTarget::Command(Command::List { archived, .. })) => archived,
            other => panic!("{argv:?} must convert to a list command, got {other:?}"),
        };
        assert!(archived_of(&["list", "--archived", "--json"]));
        assert!(archived_of(&["list", "--json", "--archived", "--sort", "name"]));
        assert!(!archived_of(&["list", "--json"]));
        assert!(!archived_of(&["list"]));

        let refused = |argv: &[&str]| {
            let err = parse(argv.iter().copied()).err().unwrap_or_else(|| panic!("{argv:?} must not parse"));
            assert_eq!((err.kind, err.exit_code), (ParseErrorKind::Usage, 2), "{argv:?}");
            err.message
        };
        let without_json = refused(&["list", "--archived"]);
        assert!(without_json.contains("--json"), "{without_json}");
        for other in ["--specs", "--changes", "--detail"] {
            let message = refused(&["list", "--archived", "--json", other]);
            assert!(
                message.contains("cannot be used with") && message.contains("--archived") && message.contains(other),
                "{other}: {message}"
            );
        }
    }

    #[test]
    fn show_detail_goes_with_json_and_leaves_the_engine_command_alone() {
        // spec verb-contract「單筆變更的詳細輸出」：旗標在共用的解析裡綁住 --json，
        // 引擎的 Show 命令不多欄位（解構不帶 `..`，多一個欄位就編譯不過）。
        use speclink_core::command::Command;
        let parsed = parse(["show", "demo", "--json", "--detail"]).expect("parses");
        match parsed.to_command(VerbInputs::default()) {
            Ok(CommandTarget::Command(Command::Show { item, item_type })) => {
                assert_eq!((item.as_deref(), item_type), (Some("demo"), None));
            }
            other => panic!("show must convert to a show command, got {other:?}"),
        }
        let err = parse(["show", "demo", "--detail"]).err().expect("--detail without --json must not parse");
        assert_eq!((err.kind, err.exit_code), (ParseErrorKind::Usage, 2));
        assert!(
            err.message.contains("required arguments were not provided") && err.message.contains("--json"),
            "{}",
            err.message
        );
    }

    #[test]
    fn empty_argv_is_a_usage_error() {
        let err = parse(Vec::<String>::new()).err().expect("empty argv must not parse");
        assert_eq!(err.kind, ParseErrorKind::Usage);
        assert_eq!(err.exit_code, 2);
        assert!(!err.message.is_empty());
    }

    #[test]
    fn unknown_subcommand_is_a_usage_error() {
        let err = parse(["no-such-verb"]).err().expect("unknown verb must not parse");
        assert_eq!(err.kind, ParseErrorKind::Usage);
        assert!(err.message.contains("no-such-verb"), "{}", err.message);
    }

    #[test]
    fn help_is_reported_as_help_text() {
        let err = parse(["--help"]).err().expect("--help yields help text, not a verb");
        assert_eq!(err.kind, ParseErrorKind::Help);
        assert_eq!(err.exit_code, 0);
        assert!(err.message.starts_with("Usage: speclink"), "{}", err.message);
    }

    #[test]
    fn messages_carry_no_ansi_and_no_trailing_newline() {
        for argv in [vec![], vec!["no-such-verb"], vec!["--help"], vec!["--no-colr"]] {
            let err = parse(argv.clone()).err().expect("none of these parse");
            assert!(!err.message.contains(ANSI_ESC), "{argv:?}: {:?}", err.message);
            assert_eq!(err.message, err.message.trim_end(), "{argv:?}");
        }
    }

    /// Re-runs this test in a child process: there `parse` gets every probe
    /// argv; the parent checks that the child ran to its end (no exit from
    /// inside parse) and that clap wrote nothing to stdout or stderr.
    #[test]
    fn parse_neither_exits_nor_writes() {
        const PROBE: &str = "SPECLINK_VERBS_PARSE_PROBE";
        if std::env::var_os(PROBE).is_some() {
            for argv in [vec![], vec!["no-such-verb"], vec!["--help"], vec!["-h"], vec!["help"]] {
                let _ = parse(argv);
            }
            return;
        }
        let out = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "parse::tests::parse_neither_exits_nor_writes", "--nocapture"])
            .env(PROBE, "1")
            .output()
            .unwrap();
        let stdout = String::from_utf8_lossy(&out.stdout);
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(out.status.success(), "{stdout}{stderr}");
        assert!(stdout.contains("1 passed"), "the child stopped early: {stdout}");
        for text in [&stdout, &stderr] {
            assert!(!text.contains("Usage:") && !text.contains("error:"), "{text}");
        }
    }
}
