//! 一般終端機在執行哪一種程式，前端依它換圖示。只送出是哪一種：指令裡可能有密碼或金鑰。

use serde::Serialize;

/// 有圖示的程式。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Tool {
    Node,
    Npm,
    Pnpm,
    Bun,
    Vite,
    Vitest,
    Typescript,
    Rust,
    Python,
    Go,
    Postgresql,
    Redis,
    Docker,
    Git,
}

/// `command` 是 `Terminal::command` 給的指令。認不出來時是 `None`。
pub fn tool(command: &[String]) -> Option<Tool> {
    let argv: Vec<&str> = command.iter().map(String::as_str).collect();
    let (program, rest) = argv.split_first()?;
    // npm 與 Redis 把整句寫成程式的名稱，例如 `npm exec vitest run`。
    let words = || running(&program.split_whitespace().chain(rest.iter().copied()).collect::<Vec<_>>());
    let is_path = program.split_whitespace().next()?.contains(SEPARATORS);
    // 路徑裡可能有空白，先當成一個檔名；不是路徑時，整句的最後一段不是程式，例如 `npm run lint packages/git`。
    if is_path { running(&argv).or_else(words) } else { words() }
}

/// 執行的程式。它在執行別的而且認得出來時，是被執行的那一個。
fn running(argv: &[&str]) -> Option<Tool> {
    let (program, rest) = argv.split_first()?;
    let name = file_name(program);
    let own = named(&name)?;
    let inner = match (name.as_str(), arguments(rest)) {
        ("npm" | "npm-cli" | "pnpm" | "bun", ["exec" | "x" | "dlx", rest @ ..]) => arguments(rest),
        ("node" | "npx" | "npx-cli" | "pnpx" | "bun" | "bunx", rest) => rest,
        _ => &[],
    };
    running(inner).or(Some(own))
}

/// 從第一個不是選項的參數開始。
fn arguments<'a, 'b>(argv: &'a [&'b str]) -> &'a [&'b str] {
    let first = argv.iter().position(|arg| !arg.is_empty() && !arg.starts_with('-'));
    &argv[first.unwrap_or(argv.len())..]
}

/// 兩種寫法都認，不靠目前的平台：argv 是別的程式寫的。
const SEPARATORS: [char; 2] = ['/', '\\'];

/// 沒有資料夾與副檔名的小寫檔名。
fn file_name(path: &str) -> String {
    let name = path.rsplit(SEPARATORS).next().unwrap_or_default();
    name.rsplit_once('.').map_or(name, |(stem, _)| stem).to_lowercase()
}

fn named(name: &str) -> Option<Tool> {
    Some(match name {
        "node" => Tool::Node,
        "npm" | "npx" | "npm-cli" | "npx-cli" => Tool::Npm,
        "pnpm" | "pnpx" => Tool::Pnpm,
        "bun" | "bunx" => Tool::Bun,
        "vite" => Tool::Vite,
        "vitest" => Tool::Vitest,
        "tsc" | "tsx" | "ts-node" => Tool::Typescript,
        "cargo" | "rustc" | "rustup" => Tool::Rust,
        "uv" | "uvx" => Tool::Python,
        "go" => Tool::Go,
        "postgres" | "psql" | "pg_ctl" => Tool::Postgresql,
        "redis-server" | "redis-cli" => Tool::Redis,
        "docker" | "docker-compose" => Tool::Docker,
        "git" => Tool::Git,
        // 檔名常帶版本，例如 `python3.13`。
        _ => match name.trim_end_matches(|c: char| c.is_ascii_digit() || c == '.') {
            "python" | "ipython" | "pip" => Tool::Python,
            _ => return None,
        },
    })
}

#[cfg(test)]
mod tests;
