use super::*;

fn env(pairs: &'static [(&'static str, &'static str)]) -> impl Fn(&str) -> Option<String> {
    move |key| pairs.iter().find(|(k, _)| *k == key).map(|(_, v)| v.to_string())
}

#[test]
fn socket_path_takes_the_first_source_that_has_a_value() {
    let home = Path::new("/home/dev");
    let cases: [(&[(&str, &str)], &str); 6] = [
        (&[("HC_SOCKET", "/run/other.sock"), ("XDG_STATE_HOME", "/state")], "/run/other.sock"),
        (&[("XDG_STATE_HOME", "/state")], "/state/herdr-core/default/default.sock"),
        (&[("XDG_STATE_HOME", "/state"), ("HC_SESSION", "lab")], "/state/herdr-core/lab/lab.sock"),
        (&[], "/home/dev/.local/state/herdr-core/default/default.sock"),
        (&[("HC_SESSION", "lab")], "/home/dev/.local/state/herdr-core/lab/lab.sock"),
        // 空字串等於沒設定。
        (&[("HC_SOCKET", ""), ("XDG_STATE_HOME", ""), ("HC_SESSION", "")], "/home/dev/.local/state/herdr-core/default/default.sock"),
    ];
    for (pairs, expected) in cases {
        let pairs: &'static [(&'static str, &'static str)] = Box::leak(pairs.to_vec().into_boxed_slice());
        assert_eq!(socket_path(env(pairs), Some(home)), Some(PathBuf::from(expected)), "{pairs:?}");
    }
}

#[test]
fn socket_path_is_unknown_without_any_source() {
    assert_eq!(socket_path(env(&[]), None), None);
}

#[cfg(unix)]
mod over_a_socket {
    use std::io::{BufRead, BufReader, Write};
    use std::os::unix::net::UnixListener;
    use std::time::Duration;

    use super::super::*;
    use crate::link::fake_core::FakeCore;

    const WAIT: Duration = Duration::from_secs(5);

    #[test]
    fn hello_reports_the_version_of_the_core() {
        let core = FakeCore::start();
        let hello = Conn::open(&core.socket, WAIT).unwrap().hello().unwrap();
        assert_eq!(hello.version.as_deref(), Some("0.1.23"));
        assert_eq!(core.calls("hello")[0]["generation"], 1);
    }

    #[test]
    fn hello_refuses_a_core_that_speaks_another_generation() {
        let core = FakeCore::start();
        core.speak_another_generation();
        let refused = Conn::open(&core.socket, WAIT).unwrap().hello().unwrap_err();
        assert!(matches!(refused, HelloError::Incompatible { version: None }), "{refused:?}");
    }

    #[test]
    fn hello_refuses_a_core_without_a_method_the_app_needs() {
        let core = FakeCore::start();
        core.drop_method("terminal.read");
        let refused = Conn::open(&core.socket, WAIT).unwrap().hello().unwrap_err();
        let HelloError::Incompatible { version } = refused else { panic!("{refused:?}") };
        assert_eq!(version.as_deref(), Some("0.1.23"));
    }

    #[test]
    fn a_call_gives_up_when_the_core_does_not_answer() {
        let dir = tempfile::tempdir().unwrap();
        let socket = dir.path().join("s");
        let _listener = UnixListener::bind(&socket).unwrap();
        let mut conn = Conn::open(&socket, Duration::from_millis(50)).unwrap();
        let failed = conn.call("terminal.list", serde_json::json!({}));
        assert!(matches!(failed, Err(CallError::Broken(_))), "{failed:?}");
    }

    #[test]
    fn a_message_without_an_end_is_cut_off_instead_of_filling_memory() {
        let dir = tempfile::tempdir().unwrap();
        let socket = dir.path().join("s");
        let listener = UnixListener::bind(&socket).unwrap();
        std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            BufReader::new(stream.try_clone().unwrap()).read_line(&mut String::new()).unwrap();
            let chunk = vec![b'x'; 1 << 20];
            while stream.write_all(&chunk).is_ok() {}
        });
        let failed = Conn::open(&socket, WAIT).unwrap().call("terminal.list", serde_json::json!({}));
        let Err(CallError::Unreadable(reason)) = failed else { panic!("{failed:?}") };
        assert_eq!(reason, "error.hcMessageTooLong");
    }

    #[test]
    fn a_core_that_hangs_up_is_reported_with_a_message_key() {
        let dir = tempfile::tempdir().unwrap();
        let socket = dir.path().join("s");
        let listener = UnixListener::bind(&socket).unwrap();
        std::thread::spawn(move || {
            let (stream, _) = listener.accept().unwrap();
            BufReader::new(stream).read_line(&mut String::new()).unwrap();
        });
        let failed = Conn::open(&socket, WAIT).unwrap().call("terminal.list", serde_json::json!({}));
        let Err(CallError::Broken(reason)) = failed else { panic!("{failed:?}") };
        assert_eq!(reason, "error.hcDisconnected");
    }
}
