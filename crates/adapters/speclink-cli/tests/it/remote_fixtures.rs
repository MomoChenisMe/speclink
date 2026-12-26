//! What the canned servers of the remote tests share.

use crate::door::PROJECT;
use std::io::{Read as _, Write as _};
use std::net::{TcpListener, TcpStream};
use std::thread::JoinHandle;

/// `GET /changes/{name}` of a change without a stamp, which an archive reads first.
const UNSTAMPED: &str = r#"{"changeName":"demo","schemaName":"spec-driven","isComplete":true,"applyRequires":[],"artifacts":[],"review":{"state":"none"},"verify":{"state":"none"}}"#;

/// The change that `routes` archive, without a stamp, when they do not give it.
pub(crate) fn unstamped_change(
    routes: &[(&'static str, &'static str, u16, String)],
) -> Option<(&'static str, &'static str, u16, String)> {
    let change = routes.iter().find_map(|(_, suffix, _, _)| suffix.strip_suffix("/archive"))?;
    let given = !change.starts_with("/changes/") || routes.iter().any(|(_, suffix, _, _)| *suffix == change);
    (!given).then(|| ("GET", change, 200, UNSTAMPED.to_string()))
}

/// A server that answers one request for each of `answers` (a JSON body, 200)
/// and takes no connection after them. Gives its project URL and, once it is
/// done, the request lines it saw.
pub(crate) fn gone_after(answers: Vec<String>) -> (String, JoinHandle<Vec<String>>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}{PROJECT}", listener.local_addr().unwrap());
    let served = std::thread::spawn(move || answers.iter().map(|body| answer_one(&listener, body)).collect());
    (base, served)
}

fn answer_one(listener: &TcpListener, body: &str) -> String {
    let (mut stream, _): (TcpStream, _) = listener.accept().unwrap();
    let mut request = [0u8; 4096];
    let read = stream.read(&mut request).unwrap();
    write!(
        stream,
        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    )
    .unwrap();
    String::from_utf8_lossy(&request[..read]).lines().next().unwrap_or_default().to_string()
}
