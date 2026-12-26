//! `createEngine` with the specs on a Server: how one dispatch reaches it.
//!
//! The requests, the handshake and the error translation are speclink-remote's,
//! the ones the CLI has. This module adds what a program that embeds the
//! engine needs: its own function as the way to the Server, or its own token;
//! a border around the project it named; and sentences that name the fields of
//! `createEngine` where the CLI's name its commands and files.
//!
//! Nothing here reads a login of the CLI, `.speclink.yaml` or an environment
//! variable, and no message has a token in it.

use crate::js_bridge::{BridgeFailure, JsBridge};
use crate::port_bridge::settle_call;
use percent_encoding::percent_decode_str;
use speclink_checkout::RemoteSpecs;
use speclink_core::command::CommandError;
use speclink_host::http::{API_ROOT, NAME_THE_REPO};
use speclink_protocol::error::{ErrorReason, ErrorResponse};
use speclink_remote::client::Client;
use speclink_remote::transport::{Http, HttpPool, Request, Response, Transport};
use speclink_remote::{translate_protocol_error, RemoteError, CHECK_URL, LOG_IN, UPGRADE};

/// Whether `url` is the URL of one project, by the rule for `remote.url` of
/// `.speclink.yaml`: the address of a Server, and a project that is one path
/// segment. Anything else would be sent as another URL than it reads.
pub(crate) fn is_project_url(url: &str) -> bool {
    let Ok((_, after)) = speclink_remote::auth::split_server_root(url) else { return false };
    let key = after.strip_prefix(API_ROOT).and_then(|rest| rest.strip_prefix("/projects/"));
    key.map(|key| percent_decode_str(key.strip_suffix('/').unwrap_or(key)).decode_utf8())
        .is_some_and(|key| key.is_ok_and(|key| speclink_remote::auth::is_single_path_segment(&key)))
}

/// The Server of one engine instance. It holds no answer of the Server: every
/// dispatch does the handshake again.
pub(crate) struct Server {
    /// The project's URL. [`Connection::Send`] sees only its path.
    url: String,
    repo: Option<String>,
    connection: Connection,
}

enum Connection {
    /// The caller's `send` function.
    Send(JsBridge),
    /// The engine's own connections, kept between dispatches.
    Http { pool: HttpPool, token: Token },
}

pub(crate) enum Token {
    Text(String),
    /// The caller's `token` function.
    Function(JsBridge),
}

impl Server {
    /// Over the caller's `send`. `project` is percent-encoded.
    pub(crate) fn over_send(project: &str, repo: Option<String>, send: JsBridge) -> Server {
        // The client puts its requests together as whole URLs. No request goes
        // to this host: `send` gets the path and the query.
        let url = format!("http://speclink.invalid{API_ROOT}/projects/{project}");
        Server { url, repo, connection: Connection::Send(send) }
    }

    pub(crate) fn over_http(url: String, repo: Option<String>, token: Token) -> Server {
        Server { url, repo, connection: Connection::Http { pool: HttpPool::new(), token } }
    }

    /// The handshake, then the connection a verb runs on. The repo the
    /// handshake confirmed goes with every request after it.
    pub(crate) fn connect(&self) -> Result<RemoteSpecs, CommandError> {
        self.try_connect().map_err(speclink_checkout::server_failure)
    }

    fn try_connect(&self) -> Result<RemoteSpecs, RemoteError> {
        let way = InProject { url: self.url.trim_end_matches('/').to_string(), way: self.transport()? };
        let client = Client::with_transport(&self.url, self.repo.as_deref(), Box::new(way));
        let binding = client.handshake()?;
        let specs = RemoteSpecs::new(client.with_confirmed_repo(&binding), &binding);
        Ok(match self.connection {
            Connection::Send(_) => specs.without_source(),
            Connection::Http { .. } => specs,
        })
    }

    fn transport(&self) -> Result<Box<dyn Transport>, RemoteError> {
        Ok(match &self.connection {
            Connection::Send(bridge) => Box::new(SendFunction(bridge.clone())),
            Connection::Http { pool, token: Token::Text(token) } => Box::new(Http::new(pool.clone(), token.clone())),
            Connection::Http { pool, token: Token::Function(bridge) } => {
                let bridge = bridge.clone();
                Box::new(Http::with_token_source(pool.clone(), move |refresh| ask_for_token(&bridge, refresh))?)
            }
        })
    }

    /// `text` with the advice for a user of the CLI replaced: nobody who runs
    /// this engine can follow it.
    pub(crate) fn in_own_words(&self, text: &str) -> String {
        let (log_in, check_url) = match self.connection {
            Connection::Send(_) => (
                "authentication failed — the Server did not accept who 'send' of createEngine's store sent the request for",
                "look at the Server that 'send' of createEngine's store sends to",
            ),
            Connection::Http { .. } => (
                "authentication failed — the Server did not accept 'token' of createEngine's store",
                "check 'url' of createEngine's store",
            ),
        };
        text.replace(LOG_IN, log_in)
            .replace(CHECK_URL, check_url)
            .replace(
                UPGRADE,
                "the Server does not support the API version of this @speclink/engine — upgrade the package or the Server",
            )
            .replace(NAME_THE_REPO, "name one with 'repo' of createEngine's store")
    }

    pub(crate) fn failure_in_own_words(&self, e: CommandError) -> CommandError {
        CommandError { message: self.in_own_words(&e.message), ..e }
    }
}

/// A failure of this side of the connection: no answer of the Server.
fn own_failure(message: String) -> RemoteError {
    RemoteError { message, reason: None, status: None, evidence: None }
}

/// The token function's answer. A value that is no text goes on as an empty
/// one, which the connection refuses with the rule for a token.
fn ask_for_token(bridge: &JsBridge, refresh: bool) -> Result<String, RemoteError> {
    let token = settle_call(bridge, "token", serde_json::json!([refresh]))
        .map_err(|e| own_failure(format!("the 'token' function of createEngine's store failed: {}", e.message)))?;
    Ok(token.as_str().unwrap_or_default().to_string())
}

/// Requests through the caller's function, which has the login and the
/// network. index.js turns the content between text and bytes.
struct SendFunction(JsBridge);

/// What index.js gives for the function's answer.
#[derive(serde::Deserialize)]
#[serde(untagged)]
enum Answer {
    Response { status: u16, body: String },
    /// The answer is not a response; the text says how.
    Malformed { malformed: String },
}

impl Transport for SendFunction {
    fn send(&self, request: &Request) -> Result<Response, RemoteError> {
        let failed = |e: BridgeFailure| {
            RemoteError::unreachable(format_args!("'send' of createEngine's store failed: {}", e.message))
        };
        let (path, query) = request.path_and_query().ok_or_else(nothing_there)?;
        let headers: serde_json::Map<String, serde_json::Value> =
            request.headers.iter().map(|(name, value)| (name.to_ascii_lowercase(), value.as_str().into())).collect();
        let mut sent = serde_json::json!({ "method": request.method, "path": path, "headers": headers });
        if let Some(query) = query {
            sent["query"] = query.into();
        }
        if let Some(body) = &request.body {
            sent["body"] = String::from_utf8_lossy(body).into();
        }
        let answer = settle_call(&self.0, "send", serde_json::json!([sent])).map_err(failed)?;
        match serde_json::from_value(answer).expect("index.js gives one of the two") {
            Answer::Response { status, body } => Ok(Response { status, body: body.into_bytes() }),
            Answer::Malformed { malformed } => Err(own_failure(format!(
                "'send' of createEngine's store must give {{ status, headers, body }}, as host.handleRequest does — {malformed}"
            ))),
        }
    }
}

/// What goes around both connections.
///
/// Only the requests of the project pass, and only with names that are no path.
/// The client encodes every name, so the Server takes it as written; but a
/// proxy before the Server can decode `..%2F..%2Fbeta` and resolve it
/// ([`as_one_step`]). A user of the CLI does that with their own
/// permission; here an agent often gives the names, and the project is what
/// the caller limited it to.
struct InProject {
    /// The project's URL, without a slash at the end.
    url: String,
    way: Box<dyn Transport>,
}

impl Transport for InProject {
    fn send(&self, request: &Request) -> Result<Response, RemoteError> {
        let path = request.url.strip_prefix(&self.url).ok_or_else(nothing_there)?;
        let path = path.split_once('?').map_or(path, |(path, _)| path);
        for step in path.split('/').skip(1) {
            let name = percent_decode_str(step).decode_utf8_lossy();
            // A proxy that cuts `DELETE /changes/demo#x/review` at the `#`
            // deletes the change `demo`. A deletion names a change or a
            // discussion, and those never have a `#` or a `?`.
            let last = as_one_step(&name).filter(|last| request.method != "DELETE" || !last.contains(['#', '?']));
            if last.is_none() {
                return Err(RemoteError { message: format!("'{name}' cannot be a name in the project"), ..nothing_there() });
            }
        }
        let answer = self.way.send(request)?;
        match fault(&answer) {
            Some(words) => Err(own_failure(format!("the Server failed — {words}"))),
            None => Ok(answer),
        }
    }
}

/// How many times decoding may change a name. Every layer costs one more pass
/// over the name, and an agent can give one with thousands of layers.
const MAX_DECODES: usize = 5;

/// What `name` is when decoding changes it no more, if it is then one step of
/// a path. It is so for a proxy that percent-decodes the path, however often
/// it does: decoding keeps a slash, a control character and the first
/// characters `..`, so the last name shows them all. Two dots count at the
/// start of a longer name too: a proxy can cut the name at a `#` or a `?`, and
/// a URL parser drops a tab between them.
fn as_one_step(name: &str) -> Option<String> {
    let mut name = name.to_string();
    for _ in 0..=MAX_DECODES {
        let next = percent_decode_str(&name).decode_utf8_lossy().into_owned();
        if next == name {
            let one_step = !matches!(&*name, "" | ".")
                && !name.starts_with("..")
                && !name.contains(|c: char| matches!(c, '/' | '\\') || c.is_control());
            return one_step.then_some(name);
        }
        name = next;
    }
    None
}

/// The Server's words for its own fault. The client has one sentence for every
/// 500, which advises to check the address, and `unavailable` as its kind. A
/// program would then try again; but a Server answers this for a name that
/// exists already, too, and then it fails every time.
fn fault(answer: &Response) -> Option<String> {
    if answer.status < 500 {
        return None;
    }
    let said: ErrorResponse = serde_json::from_slice(&answer.body).ok()?;
    (said.reason == ErrorReason::Internal && !said.message.is_empty()).then_some(said.message)
}

/// The failure for a name that is not in the project: a Server's 404.
fn nothing_there() -> RemoteError {
    RemoteError { reason: Some("not_found".into()), ..translate_protocol_error(404, "") }
}
