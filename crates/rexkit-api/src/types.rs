//! Strongly-typed request, response, and event models for the Rex Server API.

use rexkit_osc::StatusState;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

/// Response from `server.version`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ServerVersion {
    /// Semantic version string reported by the Rex server.
    pub rex_version: String,
    /// Platform identifier (e.g. `darwin_arm64`, `windows_amd64`, `linux_amd64`).
    #[serde(default)]
    pub platform: Option<String>,
    /// Server API revision number when reported.
    #[serde(default)]
    pub api_revision: Option<u64>,
}

/// Direction for splitting a pane in Rex.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SplitDirection {
    /// Place the new pane beside the anchor pane.
    Horizontal,
    /// Place the new pane above or below the anchor pane.
    Vertical,
}

/// Side relative to an anchor pane when creating a split.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SplitSide {
    /// Insert before the anchor pane.
    Before,
    /// Insert after the anchor pane.
    After,
}

/// Layout specification for spawning a block inside a window or split.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BlockLayout {
    /// Block configuration payload.
    pub block: BlockSpawnSpec,
}

/// Specification for a single block to create.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BlockSpawnSpec {
    /// Registered block flavor (e.g. `com.superlogical.terminal`, `dev.rexkit.wpm`).
    pub flavor: String,
    /// Optional display label for the pane.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// Optional flavor-specific initial settings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub args: Option<Value>,
}

/// Request payload for `session.new_split`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NewSplitRequest {
    /// Target session identifier.
    pub session_id: String,
    /// Anchor block ID to split next to.
    pub anchor_id: String,
    /// Split axis.
    pub direction: SplitDirection,
    /// Insertion side relative to the anchor.
    pub side: SplitSide,
    /// Fraction of space assigned to the new split (`0.0..1.0`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ratio: Option<f64>,
    /// Layout describing the new block.
    pub layout: BlockLayout,
    /// Optional idempotency key (`1.0.0-preview.26+`) preventing duplicate creation on retry.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub idempotency_key: Option<String>,
}

/// Request payload for `session.set_block_label`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SetBlockLabelRequest {
    /// Target session ID.
    pub session_id: String,
    /// Target block ID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub block_id: Option<String>,
    /// New human-readable display label.
    pub label: String,
}

/// Request payload for `block.method` (`rex block call`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BlockMethodRequest {
    /// Target session ID.
    pub session_id: String,
    /// Target block ID.
    pub block_id: String,
    /// Method name registered by the block.
    pub method: String,
    /// Optional JSON arguments passed to the block method.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub args: Option<Value>,
}

/// Request payload for focusing a block.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FocusBlockRequest {
    /// Target session ID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session_id: Option<String>,
    /// Block ID, label, or suffix to focus.
    pub block_id: String,
}

/// Generic revision response returned by mutating session calls.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RevisionResponse {
    /// Monotonic session revision number.
    pub revision: u64,
}

/// Summary of an active block reported by `rex block list --json` or session view.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BlockSummary {
    /// Unique block identifier (e.g. `block:<uuid>`).
    pub id: String,
    /// Session identifier owning the block.
    #[serde(default)]
    pub session_id: Option<String>,
    /// Block flavor (e.g. `com.superlogical.terminal`).
    #[serde(default)]
    pub flavor: Option<String>,
    /// Human-readable label if set.
    #[serde(default)]
    pub label: Option<String>,
    /// Host running this block, if remote.
    #[serde(default)]
    pub host: Option<String>,
}

/// Summary of an available Server API method from `rex api list`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApiMethodSummary {
    /// Dot-delimited method name (e.g. `session.set_block_label`).
    pub name: String,
    /// Short one-line description from the server.
    pub description: String,
}

/// Full JSON Schema descriptor for one Server API method (from `rex api describe`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MethodDescriptor {
    /// Dot-delimited method name.
    pub name: String,
    /// Human-readable description.
    #[serde(default)]
    pub description: String,
    /// Input JSON Schema object, if present.
    #[serde(default)]
    pub input_schema: Option<Value>,
    /// Output JSON Schema object, if present.
    #[serde(default)]
    pub output_schema: Option<Value>,
}

/// Live attention snapshot for a single pane/agent tracked via Rex events.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PaneAttention {
    /// Block ID reporting status.
    pub block_id: String,
    /// Session ID containing the block, if known.
    #[serde(default)]
    pub session_id: Option<String>,
    /// Pane label or app name.
    #[serde(default)]
    pub label: Option<String>,
    /// App identifier from OSC 7501 (e.g. `claude`, `agy`, `codex`).
    #[serde(default)]
    pub app: Option<String>,
    /// Current state string (`working`, `blocked`, `done`, `error`, `idle`).
    pub state: String,
    /// Optional human-readable status message.
    #[serde(default)]
    pub message: Option<String>,
}

impl PaneAttention {
    /// Parses the string state into a typed [`StatusState`].
    pub fn status_state(&self) -> Option<StatusState> {
        StatusState::parse(&self.state)
    }

    /// Returns `true` when this pane requires user attention.
    pub fn needs_attention(&self) -> bool {
        self.status_state()
            .is_some_and(StatusState::needs_attention)
    }
}

/// Event emitted on Rex's event stream (`rex events`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RexEvent {
    /// Event type name (e.g. `program_status`, `block_event`, `block_closed`).
    #[serde(rename = "type", alias = "event")]
    pub kind: String,
    /// Session ID associated with the event, if any.
    #[serde(default)]
    pub session_id: Option<String>,
    /// Block ID associated with the event, if any.
    #[serde(default)]
    pub block_id: Option<String>,
    /// Additional event-specific payload fields.
    #[serde(flatten)]
    pub data: BTreeMap<String, Value>,
}

impl RexEvent {
    /// Extracts a [`PaneAttention`] record if this event carries program status information.
    pub fn as_pane_attention(&self) -> Option<PaneAttention> {
        let state = self
            .data
            .get("state")
            .and_then(Value::as_str)
            .or_else(|| {
                self.data
                    .get("status")
                    .and_then(|s| s.get("state"))
                    .and_then(Value::as_str)
            })?
            .to_owned();

        let block_id = self
            .block_id
            .clone()
            .unwrap_or_else(|| "unknown".to_owned());
        let app = self
            .data
            .get("app")
            .and_then(Value::as_str)
            .or_else(|| {
                self.data
                    .get("status")
                    .and_then(|s| s.get("app"))
                    .and_then(Value::as_str)
            })
            .map(ToOwned::to_owned);
        let message = self
            .data
            .get("msg")
            .or_else(|| self.data.get("message"))
            .and_then(Value::as_str)
            .or_else(|| {
                self.data
                    .get("status")
                    .and_then(|s| s.get("message").or_else(|| s.get("msg")))
                    .and_then(Value::as_str)
            })
            .map(ToOwned::to_owned);
        let label = self
            .data
            .get("label")
            .and_then(Value::as_str)
            .map(ToOwned::to_owned);

        Some(PaneAttention {
            block_id,
            session_id: self.session_id.clone(),
            label,
            app,
            state,
            message,
        })
    }
}
