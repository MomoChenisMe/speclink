//! 在這台電腦上找執行檔（`hc` 與各種 agent），以及執行使用者的 shell。

use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::process::{Child, Command};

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

/// 放進自己的工作階段。從終端機打開 app 時，互動式的 shell 會把那個終端機搶過去，被強制結束後不會還。
pub fn apart(command: &mut Command) -> &mut Command {
    #[cfg(unix)]
    {
        use std::io::Error;
        use std::os::unix::process::CommandExt;
        // SAFETY: 在子程序執行 shell 之前呼叫，`setsid` 可以安全地在這時使用，也不碰這裡的記憶體。
        unsafe {
            command.pre_exec(|| if libc::setsid() == -1 { Err(Error::last_os_error()) } else { Ok(()) });
        }
    }
    command
}

/// 不等了。以 `apart` 執行的，連同它正在執行的程式一起結束：卡住的通常是它們，只結束 shell 的話會一直留著。
pub fn give_up(child: &mut Child) {
    // SAFETY: 只送出訊號。`child` 還沒有被 `wait` 收走，這個編號不會已經換成別的程式。
    #[cfg(unix)]
    unsafe {
        libc::kill(-(child.id() as libc::pid_t), libc::SIGKILL);
    }
    #[cfg(not(unix))]
    let _ = child.kill();
}

#[cfg(all(test, unix))]
pub(crate) mod fake;
