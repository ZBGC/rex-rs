//! Async client for Superlogical Rex's self-documenting Server API and event stream.

use crate::error::{Result, RexApiError};
use crate::methods::Methods;
use crate::types::{
    BlockMethodRequest, BlockSummary, FocusBlockRequest, MethodDescriptor, NewSplitRequest,
    PaneAttention, RevisionResponse, RexEvent, ServerVersion, SetBlockLabelRequest,
};
use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::{json, Value};
use std::env;
use std::path::PathBuf;
use std::process::Stdio;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::process::Command;
use tokio::sync::mpsc;

/// Configuration for connecting to a local or remote Rex server.
#[derive(Debug, Clone)]
pub struct RexClientConfig {
    /// Path or executable name of the `rex` CLI binary (defaults to `"rex"`).
    pub binary: PathBuf,
    /// Optional explicit `--server` / `REX_SERVER` address.
    pub server: Option<String>,
    /// Optional default session ID (or `REX_BLOCK` when running inside a Rex pane).
    pub session: Option<String>,
}

impl Default for RexClientConfig {
    fn default() -> Self {
        Self::from_env()
    }
}

impl RexClientConfig {
    /// Builds configuration from standard Rex environment variables (`REX_BIN`,
    /// `REX_SERVER`, `REX_BLOCK`).
    pub fn from_env() -> Self {
        let binary = env::var_os("REX_BIN").map_or_else(|| PathBuf::from("rex"), PathBuf::from);
        let server = env::var("REX_SERVER").ok().filter(|v| !v.is_empty());
        let session = env::var("REX_BLOCK").ok().filter(|v| !v.is_empty());
        Self {
            binary,
            server,
            session,
        }
    }
}

/// Async client wrapping Rex's Server API (`rex api call`, `rex events`, and block helpers).
#[derive(Debug, Clone)]
pub struct RexClient {
    config: RexClientConfig,
}

impl RexClient {
    /// Creates a client using [`RexClientConfig::from_env`].
    pub fn from_env() -> Self {
        Self::new(RexClientConfig::from_env())
    }

    /// Creates a client with explicit configuration.
    pub const fn new(config: RexClientConfig) -> Self {
        Self { config }
    }

    /// Returns the active client configuration.
    pub const fn config(&self) -> &RexClientConfig {
        &self.config
    }

    fn base_command(&self) -> Command {
        let mut cmd = Command::new(&self.config.binary);
        if let Some(server) = &self.config.server {
            cmd.arg("--server").arg(server);
        }
        cmd
    }

    /// Calls any Rex Server API method with a typed request and response.
    pub async fn call<Req, Resp>(&self, method: &str, request: &Req) -> Result<Resp>
    where
        Req: Serialize + Sync,
        Resp: DeserializeOwned,
    {
        let payload = serde_json::to_value(request)?;
        let raw = self.call_raw(method, Some(&payload)).await?;
        Ok(serde_json::from_value(raw)?)
    }

    /// Calls any Rex Server API method with an optional raw JSON payload.
    pub async fn call_raw(&self, method: &str, payload: Option<&Value>) -> Result<Value> {
        let mut cmd = self.base_command();
        cmd.args(["api", "call"]);
        // `rex` rejects a request for one session while it's set to use another.
        let requested = payload.and_then(|payload| payload["session_id"].as_str());
        if let Some(session) = requested.or(self.config.session.as_deref()) {
            cmd.args(["-s", session]);
        }
        cmd.arg(method);

        let body = payload.map(serde_json::to_string).transpose()?;
        if body.is_some() {
            cmd.arg("-");
            cmd.stdin(Stdio::piped());
        } else {
            cmd.stdin(Stdio::null());
        }
        cmd.stdout(Stdio::piped());
        cmd.stderr(Stdio::piped());

        let mut child = cmd.spawn()?;
        if let Some(json_body) = body {
            if let Some(mut stdin) = child.stdin.take() {
                stdin.write_all(json_body.as_bytes()).await?;
                stdin.shutdown().await?;
            }
        }

        let output = child.wait_with_output().await?;
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr).trim().to_owned();
            if let Some(err) = parse_server_error(&stderr) {
                return Err(err);
            }
            return Err(RexApiError::CommandFailed {
                exit_code: output.status.code(),
                stderr,
            });
        }

        let stdout = String::from_utf8_lossy(&output.stdout);
        let trimmed = stdout.trim();
        if trimmed.is_empty() {
            return Ok(Value::Null);
        }
        Ok(serde_json::from_str(trimmed)?)
    }

    /// Queries `server.version`.
    pub async fn server_version(&self) -> Result<ServerVersion> {
        let value = self.call_raw("server.version", None).await?;
        Ok(serde_json::from_value(value)?)
    }

    /// Every API method, each with a typed request and response.
    ///
    /// ```no_run
    /// # async fn example() -> rexkit_api::Result<()> {
    /// use rexkit_api::{methods::SessionCreateRequest, RexClient};
    ///
    /// let rex = RexClient::from_env();
    /// let created = rex
    ///     .methods()
    ///     .session_create(&SessionCreateRequest {
    ///         label: Some("work".to_owned()),
    ///         ..Default::default()
    ///     })
    ///     .await?;
    /// println!("{}", created.session_id);
    /// # Ok(())
    /// # }
    /// ```
    pub const fn methods(&self) -> Methods<'_> {
        Methods(self)
    }

    /// Lists the server's API methods, with their JSON Schemas.
    pub async fn list_methods(&self) -> Result<Vec<MethodDescriptor>> {
        let output = self
            .base_command()
            .args(["api", "list", "--json"])
            .stdin(Stdio::null())
            .output()
            .await?;
        if !output.status.success() {
            return Err(RexApiError::CommandFailed {
                exit_code: output.status.code(),
                stderr: String::from_utf8_lossy(&output.stderr).trim().to_owned(),
            });
        }
        let mut listed: Value = serde_json::from_slice(&output.stdout)?;
        Ok(serde_json::from_value(listed["methods"].take())?)
    }

    /// Gets one of the server's API methods, or `None` if it has no such method.
    pub async fn describe_method(&self, method: &str) -> Result<Option<MethodDescriptor>> {
        let methods = self.list_methods().await?;
        Ok(methods.into_iter().find(|listed| listed.name == method))
    }

    /// Lists the blocks in the current session (`rex block list --json`).
    pub async fn list_blocks(&self) -> Result<Vec<BlockSummary>> {
        let mut cmd = self.base_command();
        cmd.args(["block", "list", "--json"]);
        if let Some(session) = &self.config.session {
            cmd.args(["-s", session]);
        }
        let output = cmd
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .output()
            .await?;

        if !output.status.success() {
            return Err(RexApiError::CommandFailed {
                exit_code: output.status.code(),
                stderr: String::from_utf8_lossy(&output.stderr).trim().to_owned(),
            });
        }

        let mut listed: Value = serde_json::from_slice(&output.stdout)?;
        Ok(serde_json::from_value(listed["blocks"].take())?)
    }

    /// Gets the status that each program in a terminal last reported with OSC 7501, in every
    /// session. Coding agents such as Claude Code report theirs.
    ///
    /// To follow changes, use [`subscribe_events`](Self::subscribe_events) with
    /// [`RexEvent::as_pane_attention`].
    pub async fn program_statuses(&self) -> Result<Vec<PaneAttention>> {
        const TERMINAL: &str = "com.superlogical.terminal";
        let mut statuses = Vec::new();
        let sessions = self.call_raw("session.list", Some(&json!({}))).await?;
        for session in list(&sessions["sessions"]) {
            let Some(session_id) = session["session_id"].as_str() else {
                continue;
            };
            let args = json!({ "session_id": session_id });
            // A session or terminal can close before its turn, so skip those that fail.
            let Ok(blocks) = self.call_raw("session.list_blocks", Some(&args)).await else {
                continue;
            };
            for block in list(&blocks["blocks"]) {
                let Some(block_id) = block["block_id"].as_str() else {
                    continue;
                };
                if block["creator_name"] != TERMINAL {
                    continue;
                }
                let request = BlockMethodRequest {
                    session_id: session_id.to_owned(),
                    block_id: block_id.to_owned(),
                    method: "program_status".to_owned(),
                    args: Some(json!({})),
                };
                let Ok(status) = self.block_method(&request).await else {
                    continue;
                };
                for record in list(&status["records"]) {
                    statuses.push(PaneAttention::from_record(session_id, block_id, record));
                }
            }
        }
        Ok(statuses)
    }

    /// Creates a new split containing a block (`session.new_split`).
    pub async fn new_split(&self, request: &NewSplitRequest) -> Result<Value> {
        self.call("session.new_split", request).await
    }

    /// Updates a block's display label (`session.set_block_label`).
    pub async fn set_block_label(
        &self,
        request: &SetBlockLabelRequest,
    ) -> Result<RevisionResponse> {
        self.call("session.set_block_label", request).await
    }

    /// Invokes a typed method on a custom or built-in block (`block.method`).
    pub async fn block_method(&self, request: &BlockMethodRequest) -> Result<Value> {
        self.call("block.method", request).await
    }

    /// Focuses a specific block (`rex block focus`).
    pub async fn focus_block(&self, request: &FocusBlockRequest) -> Result<()> {
        let mut cmd = self.base_command();
        cmd.args(["block", "focus"]);
        if let Some(session) = &request.session_id {
            cmd.args(["-s", session]);
        }
        cmd.arg(&request.block_id);
        let output = cmd.output().await?;
        if !output.status.success() {
            return Err(RexApiError::CommandFailed {
                exit_code: output.status.code(),
                stderr: String::from_utf8_lossy(&output.stderr).trim().to_owned(),
            });
        }
        Ok(())
    }

    /// Subscribes to live events from every session (`rex events --all --json`), returning a channel receiver.
    ///
    /// Dropping the returned receiver terminates the background `rex events` process.
    pub fn subscribe_events(&self) -> Result<mpsc::Receiver<RexEvent>> {
        let mut cmd = self.base_command();
        cmd.args(["events", "--all", "--json"]);
        cmd.stdin(Stdio::null());
        cmd.stdout(Stdio::piped());
        cmd.stderr(Stdio::null());
        cmd.kill_on_drop(true);

        let mut child = cmd.spawn()?;
        let stdout = child.stdout.take().ok_or_else(|| {
            RexApiError::Io(std::io::Error::new(
                std::io::ErrorKind::BrokenPipe,
                "failed to capture rex events stdout",
            ))
        })?;

        let (tx, rx) = mpsc::channel(128);
        tokio::spawn(async move {
            let mut lines = BufReader::new(stdout).lines();
            while let Ok(Some(line)) = lines.next_line().await {
                let trimmed = line.trim();
                if trimmed.is_empty() {
                    continue;
                }
                if let Ok(event) = serde_json::from_str::<RexEvent>(trimmed) {
                    if tx.send(event).await.is_err() {
                        break;
                    }
                }
            }
            let _ = child.kill().await;
        });

        Ok(rx)
    }
}

fn list(value: &Value) -> &[Value] {
    value.as_array().map_or(&[], Vec::as_slice)
}

fn parse_server_error(stderr: &str) -> Option<RexApiError> {
    let code_start = stderr.find("code=")?;
    let rest = &stderr[code_start + 5..];
    let code = rest
        .split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
        .next()
        .filter(|s| !s.is_empty())?
        .to_owned();
    Some(RexApiError::Server {
        code,
        message: stderr.to_owned(),
    })
}
