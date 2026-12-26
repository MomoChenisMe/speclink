//! How a request of the [client](crate::client) reaches the Server, and with
//! which login.
//!
//! The client assembles every request and translates every answer; a transport
//! only carries them. [`Http`] is this crate's own, with the bearer of the
//! CLI, of Speclink Desktop, or of a caller that renews it. A caller that has
//! its own login and network implements [`Transport`] itself.
//!
//! No message of this module carries a token.

use crate::RemoteError;
use std::io::Read;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// One request of the client, complete but for the login.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Request {
    pub method: &'static str,
    /// The whole URL with its query, as the client put it together: a name in
    /// it can hold `..` ([`Request::path_and_query`] resolves them).
    pub url: String,
    pub headers: Vec<(&'static str, String)>,
    pub body: Option<Vec<u8>>,
}

impl Request {
    /// The path and the query that reach the Server: percent-encoded, and with
    /// every `.` and `..` step resolved. It is the same reading of the URL that
    /// [`Http`] sends. `None` when the URL is not one.
    pub fn path_and_query(&self) -> Option<(String, Option<String>)> {
        let url = url::Url::parse(&self.url).ok()?;
        Some((url.path().to_string(), url.query().map(str::to_string)))
    }
}

/// The Server's answer. The client reads no response header.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Response {
    pub status: u16,
    pub body: Vec<u8>,
}

/// One way to reach the Server. An `Err` means that no answer came back; a
/// status of 400 or above is an answer, and the client translates it.
pub trait Transport: Send + Sync {
    fn send(&self, request: &Request) -> Result<Response, RemoteError>;
}

/// Connections that stay open between requests. A clone shares them.
///
/// After [`IDLE_LIMIT`] without a request they are not used again: something on
/// the way, such as a load balancer, can drop an idle connection without a
/// word, and the next request on it would wait for its whole timeout.
#[derive(Clone)]
pub struct HttpPool {
    /// The connections, and when a request last asked for them.
    held: Arc<Mutex<(ureq::Agent, Instant)>>,
    idle_limit: Duration,
}

/// Shorter than what load balancers and proxies commonly keep (60 seconds and
/// more).
const IDLE_LIMIT: Duration = Duration::from_secs(50);

impl HttpPool {
    #[allow(clippy::new_without_default)]
    pub fn new() -> HttpPool {
        HttpPool::with_idle_limit(IDLE_LIMIT)
    }

    fn with_idle_limit(idle_limit: Duration) -> HttpPool {
        HttpPool { held: Arc::new(Mutex::new((new_agent(), Instant::now()))), idle_limit }
    }

    fn agent(&self) -> ureq::Agent {
        let mut held = self.held.lock().unwrap();
        if held.1.elapsed() >= self.idle_limit {
            held.0 = new_agent();
        }
        held.1 = Instant::now();
        held.0.clone()
    }
}

fn new_agent() -> ureq::Agent {
    crate::http::agent_builder().timeout(Duration::from_secs(30)).build()
}

/// Gives the token of a caller that renews it. The argument is whether the
/// Server has just refused the last one.
type TokenSource = Box<dyn Fn(bool) -> Result<String, RemoteError> + Send + Sync>;

/// Requests over HTTP, each with an `Authorization: Bearer`.
pub struct Http {
    pool: HttpPool,
    token: Mutex<String>,
    source: Option<TokenSource>,
}

impl Http {
    /// With one token: a 401 is the answer.
    pub fn new(pool: HttpPool, token: String) -> Http {
        Http { pool, token: Mutex::new(token), source: None }
    }

    /// With a token that `source` gives, now and again after a 401. The Server
    /// did not run a request that it answers with 401, so that request, a write
    /// too, is sent once more with the new token. A second 401 is the answer.
    pub fn with_token_source(
        pool: HttpPool,
        source: impl Fn(bool) -> Result<String, RemoteError> + Send + Sync + 'static,
    ) -> Result<Http, RemoteError> {
        let token = usable(source(false)?)?;
        Ok(Http { pool, token: Mutex::new(token), source: Some(Box::new(source)) })
    }

    fn send_with(&self, request: &Request, token: &str) -> Result<Response, RemoteError> {
        let mut wire = self.pool.agent().request(request.method, &request.url).set("Authorization", &format!("Bearer {token}"));
        for (name, value) in &request.headers {
            wire = wire.set(name, value);
        }
        let result = match &request.body {
            Some(body) => wire.send_bytes(body),
            None => wire.call(),
        };
        match result {
            Ok(answer) => {
                let status = answer.status();
                let mut body = Vec::new();
                // Content that breaks off is content that does not parse.
                if answer.into_reader().read_to_end(&mut body).is_err() {
                    body.clear();
                }
                Ok(Response { status, body })
            }
            Err(ureq::Error::Status(status, answer)) => {
                Ok(Response { status, body: answer.into_string().unwrap_or_default().into_bytes() })
            }
            Err(ureq::Error::Transport(error)) => Err(crate::http::translate_transport_error(&error)),
        }
    }
}

impl Transport for Http {
    fn send(&self, request: &Request) -> Result<Response, RemoteError> {
        let token = self.token.lock().unwrap().clone();
        let answer = self.send_with(request, &token)?;
        let Some(source) = self.source.as_ref().filter(|_| answer.status == 401) else {
            return Ok(answer);
        };
        let renewed = usable(source(true)?)?;
        self.token.lock().unwrap().clone_from(&renewed);
        self.send_with(request, &renewed)
    }
}

/// Whether `text` can be a token: it has to stand in a header. ureq refuses the
/// others as a failed connection, which would send the reader to check the URL.
pub fn is_token(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_graphic())
}

fn usable(token: String) -> Result<String, RemoteError> {
    if is_token(&token) {
        return Ok(token);
    }
    Err(RemoteError {
        message: "the token function gave a value that is not a token — a token is not empty, and holds no space, \
                  line break or other character outside visible ASCII"
            .into(),
        reason: None,
        status: None,
        evidence: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A server that keeps every request and answers them with `statuses` in
    /// turn; the last one stays.
    struct Server {
        base: String,
        http: Arc<tiny_http::Server>,
        seen: Arc<Mutex<Vec<Seen>>>,
    }

    #[derive(Debug, Clone, PartialEq)]
    struct Seen {
        line: String,
        authorization: String,
        body: String,
    }

    fn server(statuses: &[u16]) -> Server {
        let http = Arc::new(tiny_http::Server::http("127.0.0.1:0").unwrap());
        let base = format!("http://127.0.0.1:{}", http.server_addr().to_ip().unwrap().port());
        let seen = Arc::new(Mutex::new(Vec::new()));
        let (incoming, sink) = (http.clone(), seen.clone());
        let mut statuses = statuses.to_vec();
        std::thread::spawn(move || {
            for mut request in incoming.incoming_requests() {
                let mut body = String::new();
                request.as_reader().read_to_string(&mut body).unwrap();
                let authorization = request.headers().iter().find(|h| h.field.equiv("Authorization"));
                sink.lock().unwrap().push(Seen {
                    line: format!("{} {}", request.method(), request.url()),
                    authorization: authorization.map(|h| h.value.to_string()).unwrap_or_default(),
                    body,
                });
                let status = if statuses.len() > 1 { statuses.remove(0) } else { statuses[0] };
                let _ = request.respond(tiny_http::Response::from_string("{}").with_status_code(status));
            }
        });
        Server { base, http, seen }
    }

    impl Drop for Server {
        fn drop(&mut self) {
            self.http.unblock();
        }
    }

    impl Server {
        fn write(&self) -> Request {
            Request {
                method: "POST",
                url: format!("{}/changes/demo/archive", self.base),
                headers: vec![("Content-Type", "application/json".into())],
                body: Some(br#"{"content":"x"}"#.to_vec()),
            }
        }

        fn seen(&self) -> Vec<Seen> {
            self.seen.lock().unwrap().clone()
        }

        fn tokens(&self) -> Vec<String> {
            self.seen().into_iter().map(|seen| seen.authorization).collect()
        }
    }

    /// A source that gives `tokens` in turn and keeps what it was asked.
    fn source(tokens: &[&str]) -> (impl Fn(bool) -> Result<String, RemoteError> + Send + Sync + 'static, Arc<Mutex<Vec<bool>>>) {
        let asked = Arc::new(Mutex::new(Vec::new()));
        let (tokens, log): (Vec<String>, _) = (tokens.iter().map(|t| t.to_string()).collect(), asked.clone());
        let give = move |refresh| {
            let mut log = log.lock().unwrap();
            log.push(refresh);
            Ok(tokens[log.len() - 1].clone())
        };
        (give, asked)
    }

    fn asked(log: &Arc<Mutex<Vec<bool>>>) -> Vec<bool> {
        log.lock().unwrap().clone()
    }

    #[test]
    fn a_401_is_retried_once_with_a_new_token() {
        let server = server(&[401, 200]);
        let (give, log) = source(&["old-token", "new-token"]);
        let http = Http::with_token_source(HttpPool::new(), give).unwrap();
        assert_eq!(asked(&log), [false], "one token when the connection starts");
        assert_eq!(http.send(&server.write()).unwrap().status, 200);
        assert_eq!(asked(&log), [false, true]);

        // The write arrives again as it was; only the login differs.
        let [first, second] = <[Seen; 2]>::try_from(server.seen()).unwrap();
        assert_eq!((first.authorization.as_str(), second.authorization.as_str()), ("Bearer old-token", "Bearer new-token"));
        assert_eq!((&first.line, &first.body), (&second.line, &second.body));
        assert_eq!(first.body, r#"{"content":"x"}"#);

        // The next request keeps the new one.
        http.send(&server.write()).unwrap();
        assert_eq!(server.tokens()[2], "Bearer new-token");
        assert_eq!(asked(&log), [false, true]);
    }

    #[test]
    fn a_second_401_is_the_answer() {
        let server = server(&[401]);
        let (give, log) = source(&["old-token", "new-token"]);
        let http = Http::with_token_source(HttpPool::new(), give).unwrap();
        assert_eq!(http.send(&server.write()).unwrap().status, 401);
        assert_eq!((server.seen().len(), asked(&log)), (2, vec![false, true]));
    }

    #[test]
    fn a_403_and_a_fixed_token_are_not_retried() {
        let refused = server(&[403]);
        let (give, log) = source(&["old-token"]);
        let http = Http::with_token_source(HttpPool::new(), give).unwrap();
        assert_eq!(http.send(&refused.write()).unwrap().status, 403);
        assert_eq!((refused.seen().len(), asked(&log)), (1, vec![false]));

        let expired = server(&[401]);
        let http = Http::new(HttpPool::new(), "old-token".into());
        assert_eq!(http.send(&expired.write()).unwrap().status, 401);
        assert_eq!(expired.seen().len(), 1);
    }

    #[test]
    fn a_value_that_is_not_a_token_is_refused_and_not_shown() {
        for value in ["", " ", "secret\n", "secret token", "secret\u{0}", "秘密secret"] {
            let (give, _) = source(&[value]);
            let error = Http::with_token_source(HttpPool::new(), give).err().expect(value);
            assert!(error.message.starts_with("the token function gave a value that is not a token"), "{error}");
            assert!(!error.message.contains("secret"), "{error}");
        }

        // The same check for the token that comes after a 401.
        let server = server(&[401]);
        let (give, _) = source(&["old-token", "secret\n"]);
        let http = Http::with_token_source(HttpPool::new(), give).unwrap();
        let error = http.send(&server.write()).unwrap_err();
        assert!(!error.message.contains("secret") && !error.message.contains("old-token"), "{error}");
        assert_eq!(server.seen().len(), 1, "nothing is sent with it");
    }

    #[test]
    fn a_connection_that_waited_too_long_is_not_used_again() {
        let http = tiny_http::Server::http("127.0.0.1:0").unwrap();
        let url = format!("http://127.0.0.1:{}/binding", http.server_addr().to_ip().unwrap().port());
        let ports = Arc::new(Mutex::new(Vec::new()));
        let sink = ports.clone();
        std::thread::spawn(move || {
            for request in http.incoming_requests() {
                sink.lock().unwrap().push(request.remote_addr().unwrap().port());
                let _ = request.respond(tiny_http::Response::from_string("{}"));
            }
        });
        let request = Request { method: "GET", url, headers: vec![], body: None };
        let connections = |idle: Duration| {
            ports.lock().unwrap().clear();
            let http = Http::new(HttpPool::with_idle_limit(idle), "t".into());
            for _ in 0..3 {
                assert_eq!(http.send(&request).unwrap().status, 200);
            }
            let mut seen = ports.lock().unwrap().clone();
            seen.dedup();
            seen.len()
        };
        assert_eq!(connections(IDLE_LIMIT), 1);
        assert_eq!(connections(Duration::ZERO), 3);
    }

    #[test]
    fn a_source_that_fails_ends_the_request() {
        let failed = || RemoteError { message: "no session".into(), reason: None, status: None, evidence: None };
        let error = Http::with_token_source(HttpPool::new(), move |_| Err(failed())).err().unwrap();
        assert_eq!(error.message, "no session");
    }

    #[test]
    fn the_error_of_a_server_that_is_not_there_holds_no_token() {
        let url = format!("http://127.0.0.1:{}/binding", crate::http::tests::closed_port());
        let request = Request { method: "GET", url, headers: vec![], body: None };
        let error = Http::new(HttpPool::new(), "secret-token".into()).send(&request).unwrap_err();
        assert!(!error.message.contains("secret-token"), "{error}");
        assert!(!format!("{error:?}").contains("secret-token"));
    }

    #[test]
    fn a_path_is_read_with_its_steps_resolved() {
        let at = |url: &str| Request { method: "GET", url: url.into(), headers: vec![], body: None }.path_and_query();
        let read = |path: &str, query: Option<&str>| Some((path.to_string(), query.map(str::to_string)));
        assert_eq!(at("http://h/projects/a/changes/demo"), read("/projects/a/changes/demo", None));
        assert_eq!(at("http://h/projects/a/search?q=a+b"), read("/projects/a/search", Some("q=a+b")));
        assert_eq!(at("http://h/projects/a/changes/../../b"), read("/projects/b", None));
        assert_eq!(at("http://h/projects/a/changes/%2e%2E/x"), read("/projects/a/x", None));
        assert_eq!(at("not a url"), None);
    }
}
