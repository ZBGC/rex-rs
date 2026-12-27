//! Async client for Superlogical Rex's self-documenting Server API and event stream.

use crate::error::{Result, RexApiError};
use crate::types::{
    ApiMethodSummary, BlockMethodRequest, BlockSummary, FocusBlockRequest, MethodDescriptor,
    NewSplitRequest, PaneAttention, RevisionResponse, RexEvent, ServerVersion,
    SetBlockLabelRequest,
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
        if let Some(session) = &self.config.session {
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

    /// Lists every Server API method exposed by the connected Rex server.
    pub async fn list_methods(&self) -> Result<Vec<ApiMethodSummary>> {
        let output = self
            .base_command()
            .args(["api", "list"])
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

        Ok(parse_api_list_table(&String::from_utf8_lossy(
            &output.stdout,
        )))
    }

    /// Fetches and parses the JSON Schema description for `method` via `rex api describe`.
    pub async fn describe_method(&self, method: &str) -> Result<MethodDescriptor> {
        let output = self
            .base_command()
            .args(["api", "describe", method])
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

        Ok(parse_api_describe(
            method,
            &String::from_utf8_lossy(&output.stdout),
        ))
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
            // `rex` rejects a call for one session while it is set to use another.
            let client = Self::new(RexClientConfig {
                session: Some(session_id.to_owned()),
                ..self.config.clone()
            });
            let args = json!({ "session_id": session_id });
            // A session or terminal can close before its turn, so skip those that fail.
            let Ok(blocks) = client.call_raw("session.list_blocks", Some(&args)).await else {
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
                let Ok(status) = client.block_method(&request).await else {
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

/// Parses the plain-text table printed by `rex api list`.
pub fn parse_api_list_table(output: &str) -> Vec<ApiMethodSummary> {
    let mut methods = Vec::new();
    for line in output.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with("METHOD") {
            continue;
        }
        let mut parts = trimmed.splitn(2, char::is_whitespace);
        let Some(name) = parts.next() else {
            continue;
        };
        if !name.contains('.') {
            continue;
        }
        let description = parts
            .next()
            .map_or_else(String::new, |s| s.trim().to_owned());
        methods.push(ApiMethodSummary {
            name: name.to_owned(),
            description,
        });
    }
    methods
}

/// Parses the structured output printed by `rex api describe <method>`.
pub fn parse_api_describe(method: &str, output: &str) -> MethodDescriptor {
    let description = output
        .lines()
        .take_while(|line| !line.starts_with("Method:"))
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>()
        .join(" ");

    let input_schema = extract_json_section(output, "Input schema:");
    let output_schema = extract_json_section(output, "Output schema:");

    MethodDescriptor {
        name: method.to_owned(),
        description,
        input_schema,
        output_schema,
    }
}

fn extract_json_section(text: &str, header: &str) -> Option<Value> {
    let start_idx = text.find(header)? + header.len();
    let after = &text[start_idx..];
    let brace_start = after.find('{')?;
    let json_slice = &after[brace_start..];

    let mut depth = 0usize;
    let mut in_string = false;
    let mut escaped = false;
    for (idx, ch) in json_slice.char_indices() {
        if in_string {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                in_string = false;
            }
            continue;
        }
        match ch {
            '"' => in_string = true,
            '{' => depth += 1,
            '}' => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    let candidate = &json_slice[..=idx];
                    return serde_json::from_str(candidate).ok();
                }
            }
            _ => {}
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_api_list_output() {
        let sample = "\
METHOD              DESCRIPTION
block.close         Close a block within a session.
session.new_split   Split a pane horizontally or vertically.
";
        let list = parse_api_list_table(sample);
        assert_eq!(list.len(), 2);
        assert_eq!(list[0].name, "block.close");
        assert_eq!(list[1].name, "session.new_split");
    }

    #[test]
    fn parses_api_describe_schemas() {
        let sample = r#"
Update a block's human-readable display label.

Method: session.set_block_label

Input schema:
{
  "type": "object",
  "properties": {
    "block_id": { "type": ["string", "null"] },
    "label": { "type": "string" },
    "session_id": { "type": "string" }
  },
  "required": ["session_id"],
  "additionalProperties": false
}

Output schema:
{
  "type": "object",
  "properties": {
    "revision": { "type": "integer", "minimum": 0 }
  },
  "required": ["revision"],
  "additionalProperties": false
}
"#;
        let desc = parse_api_describe("session.set_block_label", sample);
        assert_eq!(desc.name, "session.set_block_label");
        assert!(desc.description.contains("display label"));
        assert!(desc.input_schema.is_some());
        assert!(desc.output_schema.is_some());
    }
}
