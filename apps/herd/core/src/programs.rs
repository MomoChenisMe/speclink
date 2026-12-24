//! 在這台電腦上找執行檔：`hc` 與各種 agent。

use std::ffi::OsStr;
use std::path::{Path, PathBuf};

/// 找執行檔的資料夾：`PATH` 的各項，再來是從 Finder 打開的 app 看不到的三個常見位置。
pub fn search_dirs(path: Option<&OsStr>, home: Option<&Path>) -> Vec<PathBuf> {
    let on_path = path.map(|path| std::env::split_paths(path).collect::<Vec<_>>()).unwrap_or_default();
    let in_home = home.map(|home| home.join(".local/bin"));
    // 相對的項目會變成「app 目前的資料夾裡的執行檔」，不採用。
    on_path
        .into_iter()
        .filter(|dir| dir.is_absolute())
        .chain(in_home)
        .chain(["/opt/homebrew/bin", "/usr/local/bin"].map(PathBuf::from))
        .collect()
}

/// 在這些資料夾裡找執行檔。
pub fn find_program(dirs: &[PathBuf], name: &str) -> Option<PathBuf> {
    #[cfg(unix)]
    let can_run = |file: &PathBuf| {
        use std::os::unix::fs::PermissionsExt;
        file.metadata().is_ok_and(|found| found.is_file() && found.permissions().mode() & 0o111 != 0)
    };
    #[cfg(not(unix))]
    let can_run = |file: &PathBuf| file.is_file();
    let names = if cfg!(windows) { vec![format!("{name}.exe"), format!("{name}.cmd")] } else { vec![name.to_string()] };
    dirs.iter().flat_map(|dir| names.iter().map(|name| dir.join(name))).find(can_run)
}
