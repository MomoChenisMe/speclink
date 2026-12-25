use super::*;

fn of(argv: &[&str]) -> Option<Tool> {
    tool(&argv.iter().map(|arg| arg.to_string()).collect::<Vec<_>>())
}

/// 指令寫成一行，以空白分成各個參數。
fn line(command: &str) -> Option<Tool> {
    of(&command.split(' ').collect::<Vec<_>>())
}

/// 規格「一般終端機的圖示依執行的程式」的範例表。
#[test]
fn commands_in_the_spec_have_their_icons() {
    let cases = [
        (vec!["cargo", "test", "-p", "acme-core"], Some(Tool::Rust)),
        (vec!["node", "/work/node_modules/vite/bin/vite.js", "--port", "5173"], Some(Tool::Vite)),
        (vec!["node", "server.js"], Some(Tool::Node)),
        // npm 與 Redis 把整句寫成程式的名稱。
        (vec!["npm exec vitest run"], Some(Tool::Vitest)),
        (vec!["npx", "vite@latest"], Some(Tool::Vite)),
        (vec!["node (vitest)"], Some(Tool::Vitest)),
        (vec!["npm run dev"], Some(Tool::Npm)),
        (vec!["/opt/homebrew/bin/python3.13", "-m", "http.server"], Some(Tool::Python)),
        (vec!["postgres", "-D", "data"], Some(Tool::Postgresql)),
        (vec!["redis-server *:6379"], Some(Tool::Redis)),
        (vec!["htop"], None),
        (vec!["-zsh"], None),
    ];
    for (argv, expected) in cases {
        assert_eq!(of(&argv), expected, "{argv:?}");
    }
}

#[test]
fn every_program_name_in_the_table_is_recognized() {
    let table = [
        (Tool::Node, "node"),
        (Tool::Npm, "npm npx npm-cli npx-cli"),
        (Tool::Pnpm, "pnpm pnpx"),
        (Tool::Bun, "bun bunx"),
        (Tool::Vite, "vite"),
        (Tool::Vitest, "vitest"),
        (Tool::Typescript, "tsc tsx ts-node"),
        (Tool::Rust, "cargo rustc rustup"),
        (Tool::Python, "python python2 python3 ipython pip pip3 uv uvx"),
        (Tool::Go, "go"),
        (Tool::Postgresql, "postgres psql pg_ctl"),
        (Tool::Redis, "redis-server redis-cli"),
        (Tool::Docker, "docker docker-compose"),
        (Tool::Git, "git"),
    ];
    for (expected, names) in table {
        for name in names.split(' ') {
            assert_eq!(of(&[name]), Some(expected), "{name}");
            assert_eq!(of(&[&format!("/usr/local/bin/{name}"), "--help"]), Some(expected), "{name} 的完整路徑");
        }
    }
}

#[test]
fn windows_paths_and_extensions_do_not_matter() {
    // 在三個平台上都這樣切，不靠當下平台的路徑規則。
    let cases = [
        (vec![r"C:\Users\me\.cargo\bin\cargo.exe", "build"], Tool::Rust),
        (vec![r"C:\Program Files\nodejs\node.exe", r"C:\work\node_modules\vite\bin\vite.js"], Tool::Vite),
        (vec![r"C:\Python\Python3.13.EXE"], Tool::Python),
        (vec!["/Users/me/My Tools/git", "log"], Tool::Git),
    ];
    for (argv, expected) in cases {
        assert_eq!(of(&argv), Some(expected), "{argv:?}");
    }
}

/// 資料夾的名稱裡有空白，而且第一段剛好是認得的名字：看的是檔名。
#[test]
fn a_folder_named_like_a_program_is_not_one() {
    for path in [
        "/Users/me/Go Projects/bin/server",
        "/Users/me/git repos/acme/run",
        r"D:\Node Projects\acme\server.exe",
        "/Volumes/Docker Data/bin/htop",
    ] {
        assert_eq!(of(&[path]), None, "{path}");
        assert_eq!(of(&[path, "--port", "80"]), None, "{path} 加上參數");
    }
}

#[test]
fn a_program_run_by_another_is_the_one_shown() {
    let cases = [
        ("npx vite", Tool::Vite),
        ("npx --yes vitest run", Tool::Vitest),
        ("npm exec -- tsc --watch", Tool::Typescript),
        ("npm x vite", Tool::Vite),
        ("pnpm exec tsc", Tool::Typescript),
        ("pnpm dlx vite", Tool::Vite),
        ("pnpx vite", Tool::Vite),
        ("bunx vitest", Tool::Vitest),
        ("bun x vite", Tool::Vite),
        ("bun vite", Tool::Vite),
        ("bun --bun node_modules/.bin/vite", Tool::Vite),
        // 套件後面可以接版本。
        ("npx vite@latest", Tool::Vite),
        ("npm exec vitest@3 run", Tool::Vitest),
        ("npx tsx@4.19 a.ts", Tool::Typescript),
        ("node --max-old-space-size=4096 node_modules/typescript/bin/tsc", Tool::Typescript),
        // node 執行 npm，npm 再執行別的。
        ("node /usr/local/lib/node_modules/npm/bin/npm-cli.js exec vitest", Tool::Vitest),
        ("node /usr/local/lib/node_modules/npm/bin/npx-cli.js vite", Tool::Vite),
        // 看不出執行什麼，或那一個沒有圖示：用執行它的那一個。
        ("npx cowsay git", Tool::Npm),
        ("npm exec", Tool::Npm),
        ("pnpm run dev", Tool::Pnpm),
        ("pnpm vite", Tool::Pnpm),
        ("bun run dev", Tool::Bun),
        ("node --version", Tool::Node),
        ("node", Tool::Node),
        // 後面接的是參數，不是它執行的程式。
        ("git add node", Tool::Git),
        ("cargo run --bin vite", Tool::Rust),
        ("docker run redis-server", Tool::Docker),
    ];
    for (command, expected) in cases {
        assert_eq!(line(command), Some(expected), "{command}");
    }
}

/// 整句寫成程式的名稱時，最後一段路徑不是程式。
#[test]
fn a_title_is_read_from_its_first_word() {
    assert_eq!(of(&["npm exec vitest run packages/git"]), Some(Tool::Vitest));
    // npm 把其他參數清成空字串。
    assert_eq!(of(&["npm exec vite", "", ""]), Some(Tool::Vite));
    assert_eq!(of(&["/opt/homebrew/bin/redis-server 127.0.0.1:6379"]), Some(Tool::Redis));
    // Vitest 把自己的名稱改成這樣（3.2.6 實測），編號是第幾個子程序。
    assert_eq!(of(&["node (vitest)", "", "", "", ""]), Some(Tool::Vitest));
    assert_eq!(of(&["node (vitest 2)", ""]), Some(Tool::Vitest));
}

#[test]
fn nothing_to_recognize_has_no_icon() {
    for argv in [&[] as &[&str], &[""], &["", ""], &[" "], &["/"], &["."], &["zsh"], &["vim", "git"], &["my-node"], &["gitk"]] {
        assert_eq!(of(argv), None, "{argv:?}");
    }
}
