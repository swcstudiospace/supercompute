//! JSON-RPC transport boundary.
//!
//! The Julia clients POST JSON-RPC directly via HTTP.jl. This crate keeps
//! dependencies minimal (serde/serde_json only), so the actual HTTP POST is
//! behind the [`RpcTransport`] trait: all request construction, response
//! parsing and client logic in this crate is real and tested against
//! scripted transports; a production HTTP implementation of the trait is
//! the documented stub point (see [`UnavailableTransport`]).

use std::fmt;

use serde_json::Value;

#[derive(Debug, Clone, PartialEq)]
pub enum RpcError {
    /// The transport could not complete the request.
    Transport(String),
    /// The node returned a JSON-RPC `error` object (Julia: `error("RPC Error: …")`).
    NodeError(String),
    /// The response did not have the expected shape.
    MalformedResponse(String),
    /// Polling for a receipt exceeded the attempt budget (Julia: `error("Transaction timeout: …")`).
    Timeout(String),
}

impl fmt::Display for RpcError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RpcError::Transport(m) => write!(f, "RPC transport error: {m}"),
            RpcError::NodeError(m) => write!(f, "RPC Error: {m}"),
            RpcError::MalformedResponse(m) => write!(f, "malformed RPC response: {m}"),
            RpcError::Timeout(m) => write!(f, "Transaction timeout: {m}"),
        }
    }
}
impl std::error::Error for RpcError {}

/// Sends one JSON-RPC request body to `url` and returns the parsed response
/// object. Implementations perform the HTTP POST (Julia: `HTTP.post` with
/// `Content-Type: application/json`).
pub trait RpcTransport {
    fn post_json(&self, url: &str, body: &Value) -> Result<Value, RpcError>;
}

/// Documented stub transport: no HTTP client is in this crate's dependency
/// set, so this transport always reports the boundary honestly instead of
/// pretending to reach a node. Wire a real HTTP implementation of
/// [`RpcTransport`] to talk to a live network.
#[derive(Debug, Clone, Copy, Default)]
pub struct UnavailableTransport;

impl RpcTransport for UnavailableTransport {
    fn post_json(&self, url: &str, _body: &Value) -> Result<Value, RpcError> {
        Err(RpcError::Transport(format!(
            "no HTTP transport configured for {url}: qr-web3-chains models the \
             client surface and request/response logic; supply an RpcTransport \
             implementation to reach a live node"
        )))
    }
}

/// Build a JSON-RPC request object and dispatch it through `transport`,
/// applying the Julia `rpc_call` error rule: a top-level `error` key in the
/// response is an error carrying the server's message.
pub fn rpc_call<T: RpcTransport>(
    transport: &T,
    rpc_url: &str,
    method: &str,
    params: Value,
    request_id: u64,
) -> Result<Value, RpcError> {
    let request = serde_json::json!({
        "jsonrpc": "2.0",
        "method": method,
        "params": params,
        "id": request_id,
    });
    let result = transport.post_json(rpc_url, &request)?;
    if let Some(err) = result.get("error") {
        let message = err
            .get("message")
            .and_then(|m| m.as_str())
            .unwrap_or("unknown error")
            .to_string();
        return Err(RpcError::NodeError(message));
    }
    Ok(result)
}

/// Extract the `result` field of a response.
pub fn result_field(response: &Value) -> Result<&Value, RpcError> {
    response
        .get("result")
        .ok_or_else(|| RpcError::MalformedResponse("missing result".into()))
}

/// A scripted transport for tests and offline use: replays queued responses
/// in order and records every request it receives.
#[derive(Debug, Default)]
pub struct ScriptedTransport {
    pub responses: std::sync::Mutex<Vec<Value>>,
    pub requests: std::sync::Mutex<Vec<(String, Value)>>,
}

impl ScriptedTransport {
    pub fn new(responses: Vec<Value>) -> Self {
        ScriptedTransport {
            responses: std::sync::Mutex::new(responses),
            requests: std::sync::Mutex::new(Vec::new()),
        }
    }
}

impl RpcTransport for ScriptedTransport {
    fn post_json(&self, url: &str, body: &Value) -> Result<Value, RpcError> {
        self.requests
            .lock()
            .unwrap()
            .push((url.to_string(), body.clone()));
        let mut queue = self.responses.lock().unwrap();
        if queue.is_empty() {
            // Julia's wait_for_receipt treats a null result as "not yet mined".
            Ok(serde_json::json!({"jsonrpc": "2.0", "id": 1, "result": null}))
        } else {
            Ok(queue.remove(0))
        }
    }
}
