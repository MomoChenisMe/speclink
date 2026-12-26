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
use speclink_checkout::RemoteSpecs;
use speclink_core::command::CommandError;
use speclink_host::http::API_ROOT;
use speclink_remote::client::Client;
use speclink_remote::transport::{Http, HttpPool, Request, Response, Transport};
use speclink_remote::{translate_protocol_error, RemoteError, CHECK_URL, LOG_IN, UPGRADE};
use std::sync::Arc;

/// The Server of one engine instance. It holds no answer of the Server: every
/// dispatch does the handshake again.
pub(crate) struct Server {
    /// The project's URL. [`Door::Send`] sees only its path.
    url: String,
    repo: Option<String>,
    door: Door,
}

enum Door {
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
        Server { url, repo, door: Door::Send(send) }
    }

    pub(crate) fn over_http(url: String, repo: Option<String>, token: Token) -> Server {
        Server { url, repo, door: Door::Http { pool: HttpPool::new(), token } }
    }

    /// The handshake, then the connection a verb runs on. The repo the
    /// handshake confirmed goes with every request after it.
    pub(crate) fn connect(&self) -> Result<RemoteSpecs, CommandError> {
        self.try_connect().map_err(speclink_checkout::server_failure)
    }

    fn try_connect(&self) -> Result<RemoteSpecs, RemoteError> {
        let way = InProject::new(&self.url, self.transport()?);
        let client = |repo: Option<&str>| Client::with_transport(&self.url, repo, Box::new(way.clone()));
        let given = self.repo.as_deref();
        let binding = client(given).handshake()?;
        let repo = given.or(Some(binding.repo.key.as_str()).filter(|key| !key.is_empty()));
        let specs = RemoteSpecs::new(client(repo), &binding);
        Ok(match self.door {
            Door::Send(_) => specs.from_unknown_server(),
            Door::Http { .. } => specs,
        })
    }

    fn transport(&self) -> Result<Arc<dyn Transport>, RemoteError> {
        Ok(match &self.door {
            Door::Send(bridge) => Arc::new(Send(bridge.clone())),
            Door::Http { pool, token: Token::Text(token) } => Arc::new(Http::new(pool.clone(), token.clone())),
            Door::Http { pool, token: Token::Function(bridge) } => {
                let bridge = bridge.clone();
                Arc::new(Http::with_token_source(pool.clone(), move |refresh| ask_for_token(&bridge, refresh))?)
            }
        })
    }

    /// `text` with the advice for a user of the CLI replaced: nobody who runs
    /// this engine can follow it.
    pub(crate) fn in_own_words(&self, text: &str) -> String {
        let (log_in, check_url) = match self.door {
            Door::Send(_) => (
                "authentication failed — the Server did not accept who 'send' of createEngine's store sent the request for",
                "look at the Server that 'send' of createEngine's store sends to",
            ),
            Door::Http { .. } => (
                "authentication failed — the Server did not accept 'token' of createEngine's store",
                "check 'url' of createEngine's store",
            ),
        };
        text.replace(LOG_IN, log_in).replace(CHECK_URL, check_url).replace(
            UPGRADE,
            "the Server does not support the API version of this @speclink/engine — upgrade the package or the Server",
        )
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
struct Send(JsBridge);

/// What index.js gives for the function's answer.
#[derive(serde::Deserialize)]
#[serde(untagged)]
enum Answer {
    Response { status: u16, body: String },
    /// The answer is not a response; the text says how.
    Malformed { malformed: String },
}

impl Transport for Send {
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

/// Lets only the requests of one project through. The client puts names into
/// URLs, and a name such as `../../beta/changes/x` makes one that reaches
/// another project. A user of the CLI may do that with their own permission;
/// here an agent often gives the names, and the project is what the caller
/// limited it to.
#[derive(Clone)]
struct InProject {
    /// The project's path and a slash.
    path: String,
    way: Arc<dyn Transport>,
}

impl InProject {
    fn new(url: &str, way: Arc<dyn Transport>) -> InProject {
        let project = Request { method: "GET", url: url.to_string(), headers: Vec::new(), body: None };
        let (path, _) = project.path_and_query().expect("index.js checked the URL");
        InProject { path: format!("{}/", path.trim_end_matches('/')), way }
    }
}

impl Transport for InProject {
    fn send(&self, request: &Request) -> Result<Response, RemoteError> {
        match request.path_and_query() {
            Some((path, _)) if path.starts_with(&self.path) => self.way.send(request),
            _ => Err(nothing_there()),
        }
    }
}

/// The failure for a name that is not in the project: a Server's 404.
fn nothing_there() -> RemoteError {
    RemoteError { reason: Some("not_found".into()), ..translate_protocol_error(404, "") }
}
